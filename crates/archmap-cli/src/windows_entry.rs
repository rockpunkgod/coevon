//! Windows compatibility commands for the native offline distribution.
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct InstallApp {
    /// Extracted release folder (or the payload folder inside it).
    #[arg(long)]
    pub package: Option<PathBuf>,
    /// Dedicated per-user Rust installation directory.
    #[arg(long)]
    pub install_root: Option<PathBuf>,
    /// Override the per-user Start Menu Programs directory.
    #[arg(long)]
    pub programs_dir: Option<PathBuf>,
    #[arg(long)]
    pub expected_manifest_sha256: Option<String>,
}
#[derive(Args)]
pub struct Shortcut {
    #[arg(long)]
    pub install_root: Option<PathBuf>,
    #[arg(long)]
    pub programs_dir: Option<PathBuf>,
}
impl InstallApp {
    pub fn run(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            native::install(self)
        }
        #[cfg(not(windows))]
        {
            Err("Windows is required for install-app".into())
        }
    }
}
impl Shortcut {
    pub fn run(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            native::shortcut(self)
        }
        #[cfg(not(windows))]
        {
            Err("Windows is required for Start menu shortcuts".into())
        }
    }
}
#[cfg(windows)]
mod native {
    use super::*;
    use std::{ffi::OsString, fs, os::windows::ffi::OsStringExt, path::Path, process::Command};
    use windows::{
        core::{Interface, HSTRING},
        Win32::{
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
            },
            UI::Shell::{IShellLinkW, ShellLink},
        },
    };

    fn base() -> Result<PathBuf, String> {
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .map(Path::to_path_buf)
            .ok_or("Cannot resolve CLI location".into())
    }
    fn installed_root(dir: &Path) -> Option<PathBuf> {
        let releases = dir.parent()?;
        if releases.file_name()? != "releases" {
            return None;
        }
        let root = releases.parent()?;
        root.join("archmap-rust.root")
            .is_file()
            .then(|| root.to_owned())
    }
    fn root(dir: &Path, requested: Option<&Path>) -> Result<PathBuf, String> {
        if let Some(p) = requested {
            return std::path::absolute(p).map_err(|e| e.to_string());
        }
        installed_root(dir)
            .or_else(|| {
                known_folders::get_known_folder_path(known_folders::KnownFolder::LocalAppData).map(
                    |p| {
                        let old = p.join("Programs/ArchMap-Rust");
                        let new = p.join("Programs/Coevon");
                        if !new.exists() && old.join("archmap-rust.root").is_file() {
                            old
                        } else {
                            new
                        }
                    },
                )
            })
            .ok_or("No Windows per-user application directory".into())
    }
    fn menu(requested: Option<&Path>) -> Result<PathBuf, String> {
        let dir = requested
            .map(Path::to_owned)
            .or_else(|| known_folders::get_known_folder_path(known_folders::KnownFolder::Programs))
            .ok_or("No Windows Start menu Programs directory")?;
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        dunce::canonicalize(dir).map_err(|e| e.to_string())
    }
    fn launcher(root: &Path) -> Result<PathBuf, String> {
        if fs::read_to_string(root.join("archmap-rust.root"))
            .ok()
            .as_deref()
            != Some("ARCHMAP-RUST-INSTALL/1\n")
        {
            return Err(
                "Coevon installation missing; run install-app with the extracted release".into(),
            );
        }
        let preferred = root.join("Coevon.exe");
        let executable = if preferred.is_file() {
            preferred
        } else {
            root.join("ArchMap Rust.exe")
        };
        if !executable.is_file() {
            return Err("Installed Coevon launcher is missing".into());
        }
        dunce::canonicalize(executable).map_err(|e| e.to_string())
    }

    pub(super) fn install(input: &InstallApp) -> Result<(), String> {
        let dir = base()?;
        let root = root(&dir, input.install_root.as_deref())?;
        let package = input.package.clone().unwrap_or_else(|| {
            if dir.join("manifest.json").is_file() {
                dir.clone()
            } else {
                dir.join("payload")
            }
        });
        let payload = if package.join("manifest.json").is_file() {
            package
        } else {
            package.join("payload")
        };
        if !payload.join("manifest.json").is_file() {
            return Err("Provide an extracted Coevon release using --package".into());
        }
        // Only use the trusted manager next to this running CLI or its installed stable launcher.
        let mut managers = vec![dir.join("coevon-install.exe")];
        if dir.file_name().is_some_and(|p| p == "payload") {
            if let Some(parent) = dir.parent() {
                managers.push(parent.join("coevon-install.exe"));
            }
        }
        if let Some(own_root) = installed_root(&dir) {
            managers.push(launcher(&own_root)?);
        }
        let manager = managers
            .into_iter()
            .find(|p| p.is_file())
            .ok_or("The matching native installation manager is missing")?;
        let mut cmd = Command::new(&manager);
        cmd.arg("--root")
            .arg(&root)
            .arg("install")
            .arg("--package")
            .arg(&payload);
        if let Some(expected) = &input.expected_manifest_sha256 {
            cmd.arg("--expected-manifest-sha256").arg(expected);
        }
        let status = cmd.status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("Installation manager exited with {status}"));
        }
        create(&launcher(&root)?, &menu(input.programs_dir.as_deref())?).map_err(|e| {
            format!(
                "Coevon was installed at {}. Shortcut creation failed: {e}",
                root.display()
            )
        })
    }
    pub(super) fn shortcut(input: &Shortcut) -> Result<(), String> {
        let dir = base()?;
        let root = root(&dir, input.install_root.as_deref())?;
        let target = if root.join("archmap-rust.root").exists() || input.install_root.is_some() {
            launcher(&root)?
        } else {
            let app = dir.join("coevon-desktop.exe");
            if !app.is_file() {
                return Err(
                    "Coevon desktop is missing; select an installed root or run install-app".into(),
                );
            }
            dunce::canonicalize(app).map_err(|e| e.to_string())?
        };
        create(&target, &menu(input.programs_dir.as_deref())?)
    }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }
    fn com_link() -> windows::core::Result<IShellLinkW> {
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
    }
    fn is_selected(link: &Path, target: &Path) -> Result<bool, String> {
        let shell = com_link().map_err(|e| e.to_string())?;
        let pers: IPersistFile = shell.cast().map_err(|e| e.to_string())?;
        let mut path = vec![0u16; 32768];
        let mut args = vec![0u16; 32768];
        unsafe {
            pers.Load(&HSTRING::from(link.as_os_str()), STGM_READ)
                .map_err(|e| e.to_string())?;
            shell
                .GetPath(&mut path, std::ptr::null_mut(), 0)
                .map_err(|e| e.to_string())?;
            shell.GetArguments(&mut args).map_err(|e| e.to_string())?;
        }
        let n = path.iter().position(|c| *c == 0).unwrap_or(path.len());
        Ok(args[0] == 0
            && dunce::canonicalize(OsString::from_wide(&path[..n]))
                .ok()
                .as_deref()
                == Some(target))
    }
    /// The icon a shortcut shows: the one the installer keeps beside the launcher (the selected release's own), else
    /// the target's.
    fn icon_for(target: &Path) -> PathBuf {
        let shared = target.with_file_name("Coevon.ico");
        if shared.is_file() {
            shared
        } else {
            target.to_owned()
        }
    }
    /// Points an existing shortcut of ours at the icon it should show, leaving it as it is when it already does.
    fn keep_icon(link: &Path, icon: &Path) -> Result<(), String> {
        let shell = com_link().map_err(|e| e.to_string())?;
        let pers: IPersistFile = shell.cast().map_err(|e| e.to_string())?;
        let mut path = vec![0u16; 32768];
        let mut index = 0;
        unsafe {
            pers.Load(&HSTRING::from(link.as_os_str()), STGM_READ)
                .map_err(|e| e.to_string())?;
            shell
                .GetIconLocation(&mut path, &mut index)
                .map_err(|e| e.to_string())?;
        }
        let n = path.iter().position(|c| *c == 0).unwrap_or(path.len());
        if index == 0 && Path::new(&OsString::from_wide(&path[..n])) == icon {
            return Ok(());
        }
        unsafe {
            shell
                .SetIconLocation(&HSTRING::from(icon.as_os_str()), 0)
                .map_err(|e| e.to_string())?;
            pers.Save(&HSTRING::from(link.as_os_str()), true)
                .map_err(|e| e.to_string())
        }
    }
    fn create(target: &Path, menu: &Path) -> Result<(), String> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|e| e.to_string())?;
        let _apt = Apartment;
        let destination = menu.join("Coevon.lnk");
        let icon = icon_for(target);
        if destination.exists() {
            if is_selected(&destination, target).unwrap_or(false) {
                keep_icon(&destination, &icon)?;
                println!("{}", destination.display());
                return Ok(());
            }
            return Err(format!(
                "Existing shortcut preserved: {}",
                destination.display()
            ));
        }
        let temp = tempfile::Builder::new()
            .prefix(".archmap-")
            .suffix(".lnk")
            .tempfile_in(menu)
            .map_err(|e| e.to_string())?
            .into_temp_path();
        {
            let shell = com_link().map_err(|e| e.to_string())?;
            let target_w = HSTRING::from(target.as_os_str());
            let dir = target.parent().ok_or("Invalid launcher directory")?;
            unsafe {
                shell.SetPath(&target_w).map_err(|e| e.to_string())?;
                shell
                    .SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))
                    .map_err(|e| e.to_string())?;
                shell
                    .SetDescription(&HSTRING::from("Coevon"))
                    .map_err(|e| e.to_string())?;
                shell
                    .SetIconLocation(&HSTRING::from(icon.as_os_str()), 0)
                    .map_err(|e| e.to_string())?;
                let pers: IPersistFile = shell.cast().map_err(|e| e.to_string())?;
                pers.Save(&HSTRING::from(temp.as_os_str()), true)
                    .map_err(|e| e.to_string())?;
            }
        }
        if !is_selected(&temp, target)? {
            return Err("Windows did not persist the selected shortcut target".into());
        }
        match temp.persist_noclobber(&destination) {
            Ok(()) => {}
            Err(e)
                if e.error.kind() == std::io::ErrorKind::AlreadyExists
                    && is_selected(&destination, target).unwrap_or(false) => {}
            Err(e) => return Err(e.to_string()),
        }
        println!("{}", destination.display());
        Ok(())
    }
}
