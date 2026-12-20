mod package;
use clap::{CommandFactory, Parser, Subcommand};
use package::{hash, load, valid_digest, verify, Manifest, R};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const MARKER: &str = "ARCHMAP-RUST-INSTALL/1\n";
const CBM: &str = "tools/cbm-0.9.0/codebase-memory-mcp.exe";
/// The `coevon` command on PATH: a copy of this manager in its own folder, so that folder exposes nothing else. It
/// runs the selected release's CLI, so agent settings that name it keep working after upgrades and rollbacks.
const ENTRY_DIR: &str = "bin";
const ENTRY_NAME: &str = "coevon.exe";
/// Tells the CLI which stable path started it, for `mcp-config` to print instead of a release folder.
const ENTRY_VAR: &str = "COEVON_ENTRY";
/// Where shortcuts take their icon from: the selected release's own icon, kept beside the launcher, so a shortcut always
/// shows the icon of what it opens. The window keeps it too when it starts (`win/Model/InstallIcon.cs`).
const ICON: &str = "Coevon.ico";
const RELEASE_ICON: &str = "Assets/archmap.ico";
#[derive(Parser)]
#[command(name = "coevon-install", version = option_env!("COEVON_RELEASE").unwrap_or(env!("CARGO_PKG_VERSION")), about = "Coevon offline per-user installation manager")]
struct Args {
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    /// Verify and install the package beside this executable, or specify another package.
    Install {
        #[arg(long)]
        package: Option<PathBuf>,
        #[arg(long)]
        expected_manifest_sha256: Option<String>,
    },
    Status,
    Verify,
    Rollback,
    /// Forward all arguments after -- to the selected release.
    Launch {
        #[arg(long)]
        cli: bool,
        #[arg(last = true)]
        args: Vec<OsString>,
    },
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Active {
    current: String,
    previous: Option<String>,
}
struct Install {
    root: PathBuf,
}

fn atomic(path: &Path, data: &[u8]) -> R<()> {
    let mut temp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing destination directory")?)?;
    temp.write_all(data)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}
/// Puts a copy of this manager at `path`; fails rather than replace anything already there.
fn copy_self(path: &Path) -> R<()> {
    let mut tmp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing destination directory")?)?;
    std::io::copy(&mut File::open(std::env::current_exe()?)?, &mut tmp)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(path)?;
    Ok(())
}
/// The installation this program belongs to when it runs as `<root>\bin\coevon.exe`, the `coevon` command.
fn entry_root(exe: &Path) -> Option<PathBuf> {
    let bin = exe.parent()?;
    let root = bin.parent()?;
    (exe.file_name()?.to_str()?.eq_ignore_ascii_case(ENTRY_NAME)
        && bin.file_name()?.to_str()?.eq_ignore_ascii_case(ENTRY_DIR)
        && root.join("archmap-rust.root").is_file())
    .then(|| root.to_owned())
}
/// While the `coevon` command waits for the CLI, Ctrl+C is the CLI's to handle: the console sends it to both, and the
/// command must not return to the prompt while the CLI is still writing. A handler (unlike ignoring the signal) is not
/// inherited by the CLI.
fn leave_ctrl_c_to_the_cli() {
    #[cfg(windows)]
    {
        unsafe extern "system" fn handled(_event: u32) -> i32 {
            1
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn SetConsoleCtrlHandler(
                handler: Option<unsafe extern "system" fn(u32) -> i32>,
                add: i32,
            ) -> i32;
        }
        // SAFETY: registers a handler that only returns TRUE; it lives for the whole process.
        unsafe { SetConsoleCtrlHandler(Some(handled), 1) };
    }
}
/// Copies a release's icon to where shortcuts take theirs from, when it is not there already, and tells Windows to show
/// icons again. A release without an icon leaves it as it was. Whether anything was written.
fn keep_icon(root: &Path, release: &Path, m: &Manifest) -> R<bool> {
    let Some(expected) = m.files.get(RELEASE_ICON) else {
        return Ok(false);
    };
    let source = package::checked_file(release, RELEASE_ICON)?;
    if &hash(&source)? != expected {
        return Err("Release icon checksum mismatch".into());
    }
    let bytes = fs::read(&source)?;
    let target = root.join(ICON);
    if fs::read(&target).ok().as_deref() == Some(bytes.as_slice()) {
        return Ok(false);
    }
    atomic(&target, &bytes)?;
    icons_changed();
    Ok(true)
}

/// Tells Windows Explorer that icons changed, so shortcuts show the new one at once.
fn icons_changed() {
    #[cfg(windows)]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn SHChangeNotify(
                event: i32,
                flags: u32,
                item1: *const std::ffi::c_void,
                item2: *const std::ffi::c_void,
            );
        }
        const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
        const SHCNF_IDLIST: u32 = 0;
        // SAFETY: a documented broadcast that takes no items.
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
    }
}

impl Install {
    /// Shortcuts show the icon of the release now selected. Nothing here stops an install or a rollback.
    fn keep_icon(&self) {
        let kept = self
            .active()
            .and_then(|a| self.release(&a.current))
            .and_then(|(path, m)| keep_icon(&self.root, &path, &m));
        if let Err(e) = kept {
            eprintln!("Shortcut icon not updated: {e}");
        }
    }
    fn open(root: &Path, create: bool) -> R<Self> {
        if !root.exists() && create {
            fs::create_dir_all(root)?
        }
        let root = dunce::canonicalize(root)?;
        let marker = root.join("archmap-rust.root");
        if !marker.exists() && create {
            if fs::read_dir(&root)?.next().is_some() {
                return Err(
                    "Install root contains other files. Select a dedicated empty directory.".into(),
                );
            }
            let mut temp = tempfile::NamedTempFile::new_in(&root)?;
            temp.write_all(MARKER.as_bytes())?;
            temp.as_file().sync_all()?;
            temp.persist_noclobber(&marker)?;
        }
        if fs::read_to_string(package::checked_file(&root, "archmap-rust.root")?)? != MARKER {
            return Err("Directory is not a Coevon installation".into());
        }
        Ok(Self { root })
    }
    fn lock(&self) -> R<File> {
        let lock = self.root.join("maintenance.lock");
        if lock.exists() {
            package::checked_file(&self.root, "maintenance.lock")?;
        }
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock)?;
        f.try_lock()?;
        Ok(f)
    }
    fn active(&self) -> R<Active> {
        let a: Active = serde_json::from_slice(&fs::read(package::checked_file(
            &self.root,
            "active.json",
        )?)?)?;
        if !valid_digest(&a.current) || a.previous.as_ref().is_some_and(|h| !valid_digest(h)) {
            return Err("Invalid release pointer".into());
        }
        Ok(a)
    }
    fn release(&self, id: &str) -> R<(PathBuf, Manifest)> {
        if !valid_digest(id) {
            return Err("Invalid release identifier".into());
        }
        let path = self.root.join("releases").join(id);
        if dunce::canonicalize(&path)? != path {
            return Err("Redirected release directory".into());
        }
        let (actual, m) = load(&path)?;
        if actual != id {
            return Err("Installed release manifest changed".into());
        }
        Ok((path, m))
    }
    fn save(&self, a: &Active) -> R<()> {
        atomic(
            &self.root.join("active.json"),
            &serde_json::to_vec_pretty(a)?,
        )?;
        Ok(())
    }
    fn install(&self, source: &Path, id: &str, manifest: &Manifest) -> R<()> {
        let _lease = self.lock()?;
        let prev = if self.root.join("active.json").exists() {
            Some(self.active()?)
        } else {
            None
        };
        let releases = self.root.join("releases");
        fs::create_dir_all(&releases)?;
        if dunce::canonicalize(&releases)? != releases {
            return Err("Redirected releases directory".into());
        }
        let dest = releases.join(id);
        if dest.exists() {
            let (p, m) = self.release(id)?;
            verify(&p, None, &m)?;
        } else {
            let stage = tempfile::Builder::new()
                .prefix(".staging-")
                .tempdir_in(&releases)?;
            verify(source, Some(stage.path()), manifest)?;
            fs::copy(
                package::checked_file(source, "manifest.json")?,
                stage.path().join("manifest.json"),
            )?;
            if load(stage.path())?.0 != id {
                return Err("Package changed during staging".into());
            }
            fs::rename(stage.path(), &dest)?;
        }
        // The small first-install launcher remains the compatible entry point for
        // format 1. Both product binaries and all app assets are release-local.
        let launcher = self.root.join("Coevon.exe");
        if !launcher.exists() {
            copy_self(&launcher)?;
        }
        self.place_entry()?;
        if prev.as_ref().is_none_or(|a| a.current != id) {
            self.save(&Active {
                current: id.into(),
                previous: prev.map(|a| a.current),
            })?;
        }
        Ok(())
    }
    /// `<root>\bin\coevon.exe`, created once like the launcher. Windows ignores case, so the command cannot sit beside
    /// `Coevon.exe` in the root, and a folder of its own is what an installer adds to PATH.
    fn place_entry(&self) -> R<()> {
        let folder = self.root.join(ENTRY_DIR);
        fs::create_dir_all(&folder)?;
        if dunce::canonicalize(&folder)? != folder {
            return Err("Redirected command directory".into());
        }
        let entry = folder.join(ENTRY_NAME);
        if !entry.exists() {
            copy_self(&entry)?;
        }
        Ok(())
    }
    fn entry(&self) -> PathBuf {
        self.root.join(ENTRY_DIR).join(ENTRY_NAME)
    }
    fn rollback(&self) -> R<()> {
        let _lease = self.lock()?;
        let a = self.active()?;
        let prior = a.previous.ok_or("No previous release")?;
        let (path, m) = self.release(&prior)?;
        verify(&path, None, &m)?;
        self.save(&Active {
            current: prior,
            previous: Some(a.current),
        })
    }
    fn launch(&self, cli: bool, args: &[OsString]) -> R<ExitCode> {
        let mut cmd = self.command(cli, args)?;
        if cli {
            let exit = cmd.status()?.code().unwrap_or(1);
            return Ok(ExitCode::from(u8::try_from(exit).unwrap_or(1)));
        }
        cmd.spawn()?;
        Ok(ExitCode::SUCCESS)
    }
    /// The selected release's CLI or window, checked against its manifest, with the arguments and environment it gets.
    fn command(&self, cli: bool, args: &[OsString]) -> R<Command> {
        let (p, m) = self.release(&self.active()?.current)?;
        let modern = m.files.contains_key("coevon.exe");
        let parts: &[&str] = match (modern, cli) {
            (true, true) => &["coevon.exe"],
            (true, false) => &[
                "coevon-desktop.exe",
                "coevon-desktop.dll",
                "coevon-host.exe",
                "coevon.exe",
            ],
            (false, true) => &["archmap.exe"],
            (false, false) => &[
                "archmap-desktop.exe",
                "archmap-desktop.dll",
                "archmap-host.exe",
                "archmap.exe",
            ],
        };
        let path = package::checked_file(&p, parts[0])?;
        // Some early releases list only the launcher and CLI.
        for part in parts {
            let Some(expected) = m.files.get(*part) else {
                continue;
            };
            if &hash(&package::checked_file(&p, part)?)? != expected {
                return Err(format!("Executable checksum mismatch: {part}").into());
            }
        }
        let mut cmd = Command::new(path);
        cmd.args(args);
        if m.files.contains_key(CBM) {
            cmd.env("ARCHMAP_CBM", package::checked_file(&p, CBM)?);
        }
        let entry = self.entry();
        if cli && entry.is_file() {
            cmd.env(ENTRY_VAR, entry);
        }
        Ok(cmd)
    }
}
fn run() -> R<ExitCode> {
    let exe = std::env::current_exe()?;
    // As the `coevon` command every argument belongs to the CLI, so none is parsed here.
    if let Some(root) = entry_root(&exe) {
        let install = Install::open(&root, false)?;
        let args: Vec<OsString> = std::env::args_os().skip(1).collect();
        leave_ctrl_c_to_the_cli();
        return install.launch(true, &args);
    }
    let args = Args::parse();
    let home = exe.parent().ok_or("Invalid manager location")?;
    let installed = home.join("archmap-rust.root").is_file();
    let root = match args.root {
        Some(p) => p,
        None if installed => home.to_owned(),
        None => {
            let base = PathBuf::from(
                std::env::var_os("LOCALAPPDATA").ok_or("Pass --root or set LOCALAPPDATA")?,
            );
            let old = base.join("Programs/ArchMap-Rust");
            let new = base.join("Programs/Coevon");
            if !new.exists() && old.join("archmap-rust.root").is_file() {
                old
            } else {
                new
            }
        }
    };
    match args.command {
        Some(Action::Install {
            package,
            expected_manifest_sha256,
        }) => {
            let folder = dunce::canonicalize(package.unwrap_or_else(|| home.join("payload")))?;
            let (id, m) = load(&folder)?;
            if expected_manifest_sha256.as_ref().is_some_and(|e| *e != id) {
                return Err("Unexpected package manifest checksum".into());
            }
            let i = Install::open(&root, true)?;
            i.install(&folder, &id, &m)?;
            i.keep_icon();
            println!("Installed {} ({id}) at {}", m.release, i.root.display());
        }
        Some(Action::Rollback) => {
            let i = Install::open(&root, false)?;
            i.rollback()?;
            i.keep_icon();
            println!("Active {}", i.active()?.current);
        }
        Some(Action::Verify) => {
            let i = Install::open(&root, false)?;
            let (p, m) = i.release(&i.active()?.current)?;
            verify(&p, None, &m)?;
            println!("Verified {} ({} files)", m.release, m.files.len());
        }
        Some(Action::Status) => {
            let i = Install::open(&root, false)?;
            let a = i.active()?;
            let (_, m) = i.release(&a.current)?;
            println!(
                "{}",
                serde_json::json!({"release":m.release,"current":a.current,"previous":a.previous,"root":i.root})
            );
        }
        Some(Action::Launch { cli, args }) => {
            return Install::open(&root, false)?.launch(cli, &args)
        }
        None if installed => return Install::open(&root, false)?.launch(false, &[]),
        None => {
            Args::command().print_help()?;
            println!();
        }
    }
    Ok(ExitCode::SUCCESS)
}
fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("Coevon installer: {e}");
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A release folder with the files `load` requires, each holding its own name.
    fn release_package(dir: &Path) -> (String, Manifest) {
        let mut m = Manifest {
            format: 1,
            release: "test".into(),
            files: BTreeMap::new(),
        };
        for name in [
            "coevon.exe",
            "coevon-desktop.exe",
            "coevon-desktop.dll",
            "coevon-host.exe",
            "third-party/dependencies.json",
        ] {
            let file = dir.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, name).unwrap();
            m.files.insert(name.into(), hash(&file).unwrap());
        }
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&m).unwrap(),
        )
        .unwrap();
        load(dir).unwrap()
    }

    #[test]
    fn only_bin_coevon_in_an_installation_is_the_coevon_command() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("archmap-rust.root"), MARKER).unwrap();
        let r = root.path();
        assert_eq!(
            entry_root(&r.join("bin").join("coevon.exe")).as_deref(),
            Some(r)
        );
        assert_eq!(
            entry_root(&r.join("Bin").join("Coevon.EXE")).as_deref(),
            Some(r),
            "Windows names ignore case"
        );
        assert_eq!(entry_root(&r.join("Coevon.exe")), None, "the launcher");
        assert_eq!(entry_root(&r.join("bin").join("coevon-install.exe")), None);
        assert_eq!(
            entry_root(&r.join("releases").join("abc").join("coevon.exe")),
            None,
            "the release's own CLI"
        );
        let elsewhere = tempfile::tempdir().unwrap();
        assert_eq!(
            entry_root(&elsewhere.path().join("bin").join("coevon.exe")),
            None,
            "not an installation"
        );
    }

    #[test]
    fn install_places_the_coevon_command_which_runs_the_selected_cli() {
        let package = tempfile::tempdir().unwrap();
        let (id, m) = release_package(package.path());
        let root = tempfile::tempdir().unwrap();
        let install = Install::open(root.path(), true).unwrap();
        install.install(package.path(), &id, &m).unwrap();
        let entry = install.root.join("bin").join("coevon.exe");
        let own = fs::read(std::env::current_exe().unwrap()).unwrap();
        assert_eq!(fs::read(&entry).unwrap(), own);
        assert_eq!(fs::read(install.root.join("Coevon.exe")).unwrap(), own);
        assert_eq!(entry_root(&entry).as_ref(), Some(&install.root));

        let cmd = install.command(true, &["map".into(), ".".into()]).unwrap();
        assert_eq!(
            Path::new(cmd.get_program()),
            install.root.join("releases").join(&id).join("coevon.exe")
        );
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["map", "."]);
        let entry_var = cmd
            .get_envs()
            .find(|(k, _)| *k == ENTRY_VAR)
            .and_then(|(_, v)| v);
        assert_eq!(entry_var.map(Path::new), Some(entry.as_path()));
        let window = install.command(false, &[]).unwrap();
        assert!(
            window.get_envs().all(|(k, _)| k != ENTRY_VAR),
            "the window starts as before"
        );

        // Installing again keeps an existing command, as it keeps the launcher.
        fs::write(&entry, b"kept").unwrap();
        install.install(package.path(), &id, &m).unwrap();
        assert_eq!(fs::read(&entry).unwrap(), b"kept");
        fs::remove_file(&entry).unwrap();
        assert!(
            install
                .command(true, &[])
                .unwrap()
                .get_envs()
                .all(|(k, _)| k != ENTRY_VAR),
            "no command, no entry path"
        );
    }

    #[test]
    fn the_shortcut_icon_follows_the_selected_release() {
        let root = tempfile::tempdir().unwrap();
        let release = tempfile::tempdir().unwrap();
        fs::create_dir_all(release.path().join("Assets")).unwrap();
        let ico = release.path().join(RELEASE_ICON);
        fs::write(&ico, b"icon one").unwrap();
        let mut m = Manifest {
            format: 1,
            release: "test".into(),
            files: BTreeMap::new(),
        };
        m.files.insert(RELEASE_ICON.into(), hash(&ico).unwrap());
        let shared = root.path().join(ICON);
        assert!(keep_icon(root.path(), release.path(), &m).unwrap());
        assert_eq!(fs::read(&shared).unwrap(), b"icon one");
        assert!(
            !keep_icon(root.path(), release.path(), &m).unwrap(),
            "already there"
        );
        fs::write(&ico, b"icon two").unwrap();
        assert!(
            keep_icon(root.path(), release.path(), &m).is_err(),
            "a file that isn't the release's own is not copied"
        );
        assert_eq!(fs::read(&shared).unwrap(), b"icon one");
        m.files.insert(RELEASE_ICON.into(), hash(&ico).unwrap());
        assert!(keep_icon(root.path(), release.path(), &m).unwrap());
        assert_eq!(fs::read(&shared).unwrap(), b"icon two");
        m.files.clear();
        assert!(
            !keep_icon(root.path(), release.path(), &m).unwrap(),
            "no icon, no change"
        );
        assert_eq!(fs::read(&shared).unwrap(), b"icon two");
    }
}
