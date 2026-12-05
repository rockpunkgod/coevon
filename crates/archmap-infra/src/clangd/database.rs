use super::{canonical, fault, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Entry {
    directory: PathBuf,
    file: PathBuf,
    arguments: Option<Vec<String>>,
    command: Option<String>,
}
pub(super) struct Selection {
    pub cwd: PathBuf,
    pub args: Vec<String>,
    pub omitted: Vec<String>,
}

#[cfg(windows)]
pub(super) fn split(line: &str) -> Result<Vec<String>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::{Foundation::LocalFree, UI::Shell::CommandLineToArgvW};
    if line.contains('\0') {
        return Err(fault("INVALID_ARGUMENT", "Invalid command string"));
    }
    let wide: Vec<_> = line.encode_utf16().chain(Some(0)).collect();
    let mut len = 0;
    // CommandLineToArgvW returns a LocalAlloc block containing len valid UTF-16 string pointers.
    let argv = unsafe { CommandLineToArgvW(wide.as_ptr(), &mut len) };
    if argv.is_null() {
        return Err(fault("INVALID_ARGUMENT", "Invalid Windows command line"));
    }
    let items = unsafe { std::slice::from_raw_parts(argv, len as usize) }
        .iter()
        .map(|&s| {
            let mut n = 0;
            unsafe {
                while *s.add(n) != 0 {
                    n += 1;
                }
            }
            let os = OsString::from_wide(unsafe { std::slice::from_raw_parts(s, n) });
            os.into_string()
                .map_err(|_| fault("INVALID_ARGUMENT", "Unpaired surrogate in compile command"))
        })
        .collect();
    unsafe {
        LocalFree(argv.cast());
    }
    items
}
#[cfg(not(windows))]
pub(super) fn split(line: &str) -> Result<Vec<String>> {
    shlex::split(line).ok_or_else(|| fault("INVALID_ARGUMENT", "Invalid compile command"))
}
pub(super) fn tool(path: &Path, repo: &Path, driver: bool) -> Result<PathBuf> {
    if !path.is_absolute() || path.to_string_lossy().contains(['*', '?', '[', ']', ',']) {
        return Err(fault(
            "INVALID_ARGUMENT",
            "An explicit external tool path is required",
        ));
    }
    let result = canonical(path)?;
    if !result.is_file() || result.starts_with(repo) {
        return Err(fault(
            "INVALID_ARGUMENT",
            "Tool must be outside the project",
        ));
    }
    if driver
        && !matches!(
            result.file_name().and_then(|s| s.to_str()),
            Some(
                "arm-none-eabi-gcc.exe"
                    | "arm-none-eabi-g++.exe"
                    | "arm-none-eabi-gcc"
                    | "arm-none-eabi-g++"
            )
        )
    {
        return Err(fault("INVALID_ARGUMENT", "Unexpected embedded driver"));
    }
    Ok(result)
}
fn audit_include(repo: &Path, sdk: &Path, cwd: &Path, path: &str) -> Result<()> {
    let p = canonical(&cwd.join(path))?;
    if !p.starts_with(repo) && !p.starts_with(sdk) {
        return Err(fault(
            "WORKSPACE_MISMATCH",
            "Compile include is outside checkout and toolchain",
        ));
    }
    Ok(())
}
pub(super) fn select(repo: &Path, tu: &Path, db: &Path, driver: &Path) -> Result<Selection> {
    let bytes = super::read_bounded(db, 64 * 1024 * 1024)?;
    let entries: Vec<Entry> =
        serde_json::from_slice(&bytes).map_err(|e| fault("INVALID_ARGUMENT", e))?;
    let mut selected = None;
    for e in entries {
        if dunce::canonicalize(e.directory.join(&e.file))
            .ok()
            .as_deref()
            != Some(tu)
        {
            continue;
        }
        if selected.is_some() {
            return Err(fault("WORKSPACE_MISMATCH", "Ambiguous TU compile commands"));
        }
        selected = Some(e);
    }
    let entry = selected.ok_or_else(|| {
        fault(
            "WORKSPACE_MISMATCH",
            "Selected TU missing from compile database",
        )
    })?;
    let cwd = canonical(&entry.directory)?;
    if !cwd.starts_with(repo) {
        return Err(fault(
            "WORKSPACE_MISMATCH",
            "Compile directory is outside the checkout",
        ));
    }
    let raw = match entry.arguments {
        Some(v) if !v.is_empty() => v,
        _ => split(
            &entry
                .command
                .ok_or_else(|| fault("INVALID_ARGUMENT", "Missing compile argv"))?,
        )?,
    };
    let exe = raw
        .first()
        .ok_or_else(|| fault("INVALID_ARGUMENT", "Empty compile argv"))?;
    if !Path::new(exe).is_absolute() || canonical(Path::new(exe))? != driver {
        return Err(fault(
            "WORKSPACE_MISMATCH",
            "Compile driver differs from trusted driver",
        ));
    }
    let sdk = driver
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| fault("INVALID_ARGUMENT", "No toolchain root"))?;
    let mut args = vec![exe.clone()];
    let mut omitted = Vec::new();
    let mut inputs = Vec::new();
    let mut rest = raw[1..].iter();
    while let Some(flag) = rest.next() {
        let next = |r: &mut std::slice::Iter<'_, String>| {
            r.next()
                .cloned()
                .ok_or_else(|| fault("INVALID_ARGUMENT", "Missing compile option value"))
        };
        if flag == "-fcyclomatic-complexity" {
            omitted.push(flag.clone());
            continue;
        }
        // clangd reconstructs a syntax-only command. Discard GCC output/dependency options.
        if ["-o", "-MF", "-MT", "-MQ"].contains(&flag.as_str()) {
            next(&mut rest)?;
            continue;
        }
        if ["-MF", "-MT", "-MQ"].iter().any(|s| flag.starts_with(s))
            || matches!(flag.as_str(), "-MD" | "-MMD" | "-MP" | "-MG")
        {
            continue;
        }
        if let Some(opt) = [
            "-isystem",
            "-iquote",
            "-include",
            "-imacros",
            "--sysroot=",
            "-I",
        ]
        .into_iter()
        .find(|s| flag.starts_with(s))
        {
            let suffix = &flag[opt.len()..];
            if suffix.is_empty() {
                let value = next(&mut rest)?;
                audit_include(repo, sdk, &cwd, &value)?;
                args.extend([flag.clone(), value]);
            } else {
                audit_include(repo, sdk, &cwd, suffix)?;
                args.push(flag.clone());
            }
            continue;
        }
        if matches!(flag.as_str(), "-D" | "-U" | "-x") {
            args.extend([flag.clone(), next(&mut rest)?]);
            continue;
        }
        if !flag.starts_with('-') {
            inputs.push(canonical(&cwd.join(flag))?);
        } else if !(matches!(
            flag.as_str(),
            "-c" | "-S"
                | "-mthumb"
                | "-marm"
                | "-mlittle-endian"
                | "-mbig-endian"
                | "-nostdinc"
                | "-nostdinc++"
                | "-ffunction-sections"
                | "-fdata-sections"
                | "-fstack-usage"
                | "-fno-common"
                | "-fno-exceptions"
                | "-fno-rtti"
                | "-fshort-enums"
                | "-ffreestanding"
                | "-fno-builtin"
                | "--specs=nano.specs"
                | "-pipe"
                | "-pedantic"
                | "-pthread"
        ) || [
            "-D",
            "-U",
            "-std=",
            "-mcpu=",
            "-march=",
            "-mfpu=",
            "-mfloat-abi=",
            "--target=",
            "-O",
            "-g",
            "-W",
        ]
        .iter()
        .any(|prefix| flag.starts_with(prefix))
            && !flag.contains(','))
        {
            return Err(fault(
                "UNSUPPORTED",
                format!("Compile option requires audit: {flag}"),
            ));
        }
        args.push(flag.clone());
    }
    if inputs.as_slice() != [tu] {
        return Err(fault(
            "WORKSPACE_MISMATCH",
            "Compile input differs from selected TU",
        ));
    }
    Ok(Selection { cwd, args, omitted })
}
