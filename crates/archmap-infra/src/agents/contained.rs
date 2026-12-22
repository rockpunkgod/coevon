//! One program together with everything it starts. The run is over only when all of it has ended, and stopping it stops
//! all of it, including helpers that detached themselves.
//!
//! Windows has job objects for this. Elsewhere a small watcher process stands between Coevon and the program:
//! - It ends only after the program and everything the program started have ended.
//! - It keeps the read end of a pipe whose write end only Coevon holds. When that closes, because the run is stopped or
//!   because Coevon itself is gone, the watcher kills everything that is left.
//!
//! The watcher recognizes the program's processes by something they cannot shake off. On Linux, orphans are handed to the
//! nearest "child subreaper", which is the watcher. On macOS every process keeps the "responsible process" it was started
//! under, and the program is started as its own.
use std::{
    io,
    process::{ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus},
};

#[cfg(windows)]
pub(super) struct Contained(Box<dyn process_wrap::std::ChildWrapper>);

#[cfg(windows)]
impl Contained {
    pub(super) fn spawn(command: Command) -> io::Result<Self> {
        use process_wrap::std::{CommandWrap, CreationFlags, JobObject, KillOnDrop};
        CommandWrap::from(command)
            .wrap(CreationFlags(0x08000000))
            .wrap(JobObject)
            .wrap(KillOnDrop)
            .spawn()
            .map(Self)
    }
    pub(super) fn stdin(&mut self) -> Option<ChildStdin> {
        self.0.stdin().take()
    }
    pub(super) fn stdout(&mut self) -> Option<ChildStdout> {
        self.0.stdout().take()
    }
    pub(super) fn stderr(&mut self) -> Option<ChildStderr> {
        self.0.stderr().take()
    }
    /// The program itself, below the wrappers that stand for its whole group. The innermost child returns itself.
    pub(super) fn program_ended(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.inner_mut().inner_mut().inner_mut().try_wait()
    }
    pub(super) fn all_ended(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.try_wait()
    }
    pub(super) fn stop(&mut self) -> io::Result<()> {
        // The job may already be empty.
        let _ = self.0.start_kill();
        let _ = self.0.wait();
        Ok(())
    }
}

#[cfg(unix)]
pub(super) use unix::Contained;

#[cfg(unix)]
mod unix {
    use super::*;
    use nix::libc::{self, c_int, pid_t};
    use std::{
        io::{PipeReader, PipeWriter, Read},
        os::{
            fd::AsRawFd,
            unix::process::{CommandExt, ExitStatusExt},
        },
        process::Child,
    };

    /// How often the watcher looks, and how many looks in a row may find something alive after it was told to stop
    /// everything. SIGKILL cannot be refused; only a process of another user, or one stuck in the kernel, survives it.
    const TICK_MS: c_int = 20;
    const STOP_TICKS: u32 = 500;
    const LEFT_RUNNING: c_int = 3;

    pub(in crate::agents) struct Contained {
        watcher: Child,
        /// Dropping it tells the watcher to stop everything.
        lifeline: Option<PipeWriter>,
        report: PipeReader,
        status: Option<ExitStatus>,
    }

    impl Contained {
        pub(in crate::agents) fn spawn(mut command: Command) -> io::Result<Self> {
            let (life, lifeline) = io::pipe()?;
            let (report, tell) = io::pipe()?;
            // SAFETY: only changes this pipe's own flags. A read must not block the supervisor.
            unsafe {
                let flags = libc::fcntl(report.as_raw_fd(), libc::F_GETFL);
                if flags < 0
                    || libc::fcntl(report.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) < 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
            let (life_fd, tell_fd) = (life.as_raw_fd(), tell.as_raw_fd());
            let os = os::Launch::prepare(&command)?;
            // Ctrl+C in a terminal must not end the watcher before the rest.
            command.process_group(0);
            // SAFETY: the closure runs in a freshly forked, single-threaded process. It makes system calls on values
            // prepared above and does not allocate or take locks.
            unsafe {
                command.pre_exec(move || {
                    os.adopt()?;
                    match libc::fork() {
                        -1 => Err(io::Error::last_os_error()),
                        0 => {
                            if libc::setpgid(0, 0) != 0 {
                                return Err(io::Error::last_os_error());
                            }
                            os.enter()
                        }
                        program => watch(&os, program, life_fd, tell_fd),
                    }
                });
            }
            let watcher = command.spawn()?;
            drop((life, tell));
            Ok(Self {
                watcher,
                lifeline: Some(lifeline),
                report,
                status: None,
            })
        }
        pub(in crate::agents) fn stdin(&mut self) -> Option<ChildStdin> {
            self.watcher.stdin.take()
        }
        pub(in crate::agents) fn stdout(&mut self) -> Option<ChildStdout> {
            self.watcher.stdout.take()
        }
        pub(in crate::agents) fn stderr(&mut self) -> Option<ChildStderr> {
            self.watcher.stderr.take()
        }
        /// The program itself, whatever it left running.
        pub(in crate::agents) fn program_ended(&mut self) -> io::Result<Option<ExitStatus>> {
            if self.status.is_none() {
                let mut raw = [0; 4];
                match self.report.read(&mut raw) {
                    Ok(4) => self.status = Some(ExitStatus::from_raw(i32::from_ne_bytes(raw))),
                    Ok(_) => {
                        return Err(io::Error::other(
                            "the watcher ended without the program's result",
                        ))
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                    Err(e) => return Err(e),
                }
            }
            Ok(self.status)
        }
        pub(in crate::agents) fn all_ended(&mut self) -> io::Result<Option<ExitStatus>> {
            match self.watcher.try_wait()? {
                None => Ok(None),
                Some(end) if end.success() => self.program_ended(),
                Some(end) => Err(io::Error::other(format!("the watcher ended with {end}"))),
            }
        }
        pub(in crate::agents) fn stop(&mut self) -> io::Result<()> {
            drop(self.lifeline.take());
            let end = self.watcher.wait()?;
            if end.success() {
                Ok(())
            } else {
                Err(io::Error::other(
                    "some of the programs it started could not be stopped",
                ))
            }
        }
    }

    impl Drop for Contained {
        fn drop(&mut self) {
            let _ = self.stop();
        }
    }

    /// Runs in the watcher and never returns. No allocation: the process is a fork of a program with many threads.
    ///
    /// # Safety
    /// Only for a process that has just been forked.
    unsafe fn watch(os: &os::Launch, program: pid_t, life: c_int, tell: c_int) -> ! {
        // SAFETY: system calls on this process's own descriptors, signal mask and children.
        unsafe {
            let mut all = std::mem::zeroed();
            libc::sigfillset(&mut all);
            libc::sigprocmask(libc::SIG_SETMASK, &all, std::ptr::null_mut());
            // Holding the program's output open would hide its end.
            close_others(life, tell);
            let (mut program_ended, mut stopping, mut ticks) = (false, false, 0);
            loop {
                let mut fd = libc::pollfd {
                    // A closed lifeline stays readable, so it is no longer waited on.
                    fd: if stopping { -1 } else { life },
                    events: libc::POLLIN,
                    revents: 0,
                };
                if libc::poll(&mut fd, 1, TICK_MS) > 0 {
                    stopping = true;
                }
                let mut children = true;
                loop {
                    let mut status = 0;
                    match libc::waitpid(-1, &mut status, libc::WNOHANG) {
                        0 => break,
                        -1 => {
                            children = false;
                            break;
                        }
                        pid if pid == program => {
                            program_ended = true;
                            let raw = status.to_ne_bytes();
                            libc::write(tell, raw.as_ptr().cast(), raw.len());
                        }
                        _ => {}
                    }
                }
                if !children && program_ended && !os.left(program, stopping) {
                    libc::_exit(0);
                }
                if stopping {
                    ticks += 1;
                    if ticks > STOP_TICKS {
                        libc::_exit(LEFT_RUNNING);
                    }
                    if !program_ended {
                        libc::kill(program, libc::SIGKILL);
                    }
                    os.left(program, true);
                }
            }
        }
    }

    /// # Safety
    /// Only for the watcher, which uses no descriptor but these two.
    unsafe fn close_others(a: c_int, b: c_int) {
        // SAFETY: closing descriptors that nothing in this process uses.
        unsafe {
            let (low, high) = (a.min(b), a.max(b));
            #[cfg(target_os = "linux")]
            {
                let range = |from: c_int, to: libc::c_uint| {
                    from as libc::c_uint > to
                        || libc::syscall(libc::SYS_close_range, from as libc::c_uint, to, 0) == 0
                };
                if (low == 0 || range(0, low as libc::c_uint - 1))
                    && range(low + 1, high as libc::c_uint - 1)
                    && range(high + 1, libc::c_uint::MAX)
                {
                    return;
                }
            }
            // Descriptors are handed out from the lowest number, so a program with fewer than this many has none above.
            for fd in 0..libc::getdtablesize().min(65_536) {
                if fd != low && fd != high {
                    libc::close(fd);
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    mod os {
        use super::*;

        pub(super) struct Launch;
        impl Launch {
            pub(super) fn prepare(_: &Command) -> io::Result<Self> {
                Ok(Self)
            }
            /// In the watcher, before the program exists: every orphan among its descendants becomes its child.
            pub(super) fn adopt(&self) -> io::Result<()> {
                // SAFETY: sets a flag of this process.
                match unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) } {
                    0 => Ok(()),
                    _ => Err(io::Error::last_os_error()),
                }
            }
            /// In the program's process, just before it starts.
            pub(super) fn enter(&self) -> io::Result<()> {
                Ok(())
            }
            /// Orphans are the watcher's own children, which `waitpid` already counted. Killing the direct children hands
            /// theirs to the watcher, so repeating this reaches everything.
            pub(super) fn left(&self, _: pid_t, kill: bool) -> bool {
                if !kill {
                    return false;
                }
                // SAFETY: reads a list of this process's children into a local buffer and signals them. A listed child
                // cannot be replaced by another process, because only the watcher itself can reap it.
                unsafe {
                    let fd = libc::open(
                        c"/proc/thread-self/children".as_ptr(),
                        libc::O_RDONLY | libc::O_CLOEXEC,
                    );
                    if fd < 0 {
                        return false;
                    }
                    let mut buffer = [0u8; 4096];
                    let mut pid: pid_t = 0;
                    loop {
                        let n = libc::read(fd, buffer.as_mut_ptr().cast(), buffer.len());
                        if n <= 0 {
                            break;
                        }
                        for &byte in &buffer[..n as usize] {
                            if byte.is_ascii_digit() {
                                pid = pid.wrapping_mul(10).wrapping_add(pid_t::from(byte - b'0'));
                            } else {
                                if pid > 1 {
                                    libc::kill(pid, libc::SIGKILL);
                                }
                                pid = 0;
                            }
                        }
                    }
                    libc::close(fd);
                }
                false
            }
        }
    }

    #[cfg(target_os = "macos")]
    mod os {
        use super::*;
        use std::{
            cell::UnsafeCell,
            collections::BTreeMap,
            ffi::{c_char, c_void, CString, OsStr, OsString},
            os::unix::ffi::{OsStrExt, OsStringExt},
            ptr,
        };

        const MAX_PIDS: usize = 32_768;
        type Disclaim = unsafe extern "C" fn(*mut libc::posix_spawnattr_t, c_int) -> c_int;
        type Responsible = unsafe extern "C" fn(pid_t) -> pid_t;

        fn symbol(name: &std::ffi::CStr) -> io::Result<*mut c_void> {
            // SAFETY: looks up a name in the libraries that are already loaded.
            let found = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
            if found.is_null() {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "this macOS cannot tell which processes belong to a program",
                ));
            }
            Ok(found)
        }

        /// The program's arguments and environment, made before the fork, because nothing may be allocated after it.
        pub(super) struct Launch {
            program: CString,
            _words: Vec<CString>,
            argv: Vec<*mut c_char>,
            envp: Vec<*mut c_char>,
            pids: UnsafeCell<Vec<pid_t>>,
            disclaim: Disclaim,
            responsible: Responsible,
        }
        // SAFETY: the pointers lead to memory that this value owns and that nothing changes.
        unsafe impl Send for Launch {}
        // SAFETY: as above; only a forked process writes to `pids`, in its own copy.
        unsafe impl Sync for Launch {}

        fn pointers(words: &[CString]) -> Vec<*mut c_char> {
            words
                .iter()
                .map(|w| w.as_ptr().cast_mut())
                .chain([ptr::null_mut()])
                .collect()
        }

        impl Launch {
            /// `Command` does not tell whether `env_clear` was called, so the program also gets Coevon's own variables.
            pub(super) fn prepare(command: &Command) -> io::Result<Self> {
                let word = |s: &OsStr| CString::new(s.as_bytes()).map_err(io::Error::other);
                let program = word(command.get_program())?;
                let mut args = vec![program.clone()];
                for arg in command.get_args() {
                    args.push(word(arg)?);
                }
                let mut vars: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
                for (name, value) in command.get_envs() {
                    match value {
                        Some(value) => vars.insert(name.into(), value.into()),
                        None => vars.remove(name),
                    };
                }
                let mut env = Vec::new();
                for (name, value) in vars {
                    let mut pair = name.into_vec();
                    pair.push(b'=');
                    pair.extend(value.into_vec());
                    env.push(CString::new(pair).map_err(io::Error::other)?);
                }
                let (argv, envp) = (pointers(&args), pointers(&env));
                args.extend(env);
                // SAFETY: both functions have had these signatures since macOS 10.14; LLDB and Chromium use them too.
                let (disclaim, responsible) = unsafe {
                    (
                        std::mem::transmute::<*mut c_void, Disclaim>(symbol(
                            c"responsibility_spawnattrs_setdisclaim",
                        )?),
                        std::mem::transmute::<*mut c_void, Responsible>(symbol(
                            c"responsibility_get_pid_responsible_for_pid",
                        )?),
                    )
                };
                Ok(Self {
                    program,
                    _words: args,
                    argv,
                    envp,
                    pids: UnsafeCell::new(vec![0; MAX_PIDS]),
                    disclaim,
                    responsible,
                })
            }
            pub(super) fn adopt(&self) -> io::Result<()> {
                Ok(())
            }
            /// Becomes the program, as its own responsible process. Returns only when that fails.
            pub(super) fn enter(&self) -> io::Result<()> {
                // SAFETY: every pointer was prepared in `prepare` and outlives the call.
                unsafe {
                    let mut attr = std::mem::zeroed();
                    let mut failed = libc::posix_spawnattr_init(&mut attr);
                    if failed == 0 {
                        failed = libc::posix_spawnattr_setflags(
                            &mut attr,
                            libc::POSIX_SPAWN_SETEXEC as libc::c_short,
                        );
                    }
                    if failed == 0 {
                        failed = (self.disclaim)(&mut attr, 1);
                    }
                    if failed == 0 {
                        failed = libc::posix_spawnp(
                            ptr::null_mut(),
                            self.program.as_ptr(),
                            ptr::null(),
                            &attr,
                            self.argv.as_ptr(),
                            self.envp.as_ptr(),
                        );
                    }
                    Err(io::Error::from_raw_os_error(failed))
                }
            }
            /// Whether anything the program started is still running, and kills it if asked.
            pub(super) fn left(&self, program: pid_t, kill: bool) -> bool {
                // SAFETY: `pids` has room for MAX_PIDS numbers and only this process uses its copy.
                unsafe {
                    let size = (MAX_PIDS * size_of::<pid_t>()) as c_int;
                    let pids = (*self.pids.get()).as_mut_ptr();
                    let count = libc::proc_listallpids(pids.cast(), size);
                    if count <= 0 {
                        return true;
                    }
                    let mut left = false;
                    for i in 0..count as usize {
                        let pid = *pids.add(i);
                        if pid > 1 && (self.responsible)(pid) == program {
                            left = true;
                            if kill {
                                libc::kill(pid, libc::SIGKILL);
                            }
                        }
                    }
                    left
                }
            }
        }
    }
}
