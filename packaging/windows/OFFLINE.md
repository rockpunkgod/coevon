# Coevon for Windows x64

Verify the downloaded ZIP against its release SHA-256 checksum. Extract the complete archive into a staging directory. In PowerShell, run the following from that directory.

```powershell
Get-FileHash ..\Coevon-<release>-windows-x86_64.zip -Algorithm SHA256
.\coevon-install.exe install
```

An existing installation in `%LOCALAPPDATA%\Programs\ArchMap-Rust` is upgraded in place when the new folder is absent. The default installation is per-user at `%LOCALAPPDATA%\Programs\Coevon`. You may supply a dedicated empty directory with `--root` when installing. Each release has its own directory. Installation and update verify every payload file before changing the active pointer. No elevation, network, Python, .NET, model login or registry edits are needed for installation. SHA-256 authenticates content only when the expected checksum comes from a trusted publisher.

To install and add a Start menu entry, use the native CLI in the extracted folder. Both the CLI and installer accept paths with spaces.

```powershell
.\payload\coevon.exe install-app
.\payload\coevon.exe shortcut
```

The CLI creates `Coevon.lnk` in the current user's Programs folder. Use `--install-root` for a custom Rust install location and `--programs-dir` for a custom shortcut directory. Existing shortcuts to unrelated applications are preserved.

Launch the desktop using `Coevon.exe` inside the install directory. The examples below use a custom installation root.

```powershell
.\coevon-install.exe --root D:\Applications\Coevon install
$manager='D:\Applications\Coevon\Coevon.exe'
& $manager status
& $manager verify
& $manager launch --cli -- --help
& $manager launch --cli -- --map D:\project\docs\arch-map.json criteria A1
& $manager launch
```

To update, extract the new ZIP into a fresh staging directory and invoke its installer with the same root. `rollback` verifies and reactivates the previous installed release. Running sessions keep using the executables they opened; restart to see the selected release.

```powershell
.\coevon-install.exe --root D:\Applications\Coevon install --expected-manifest-sha256 <release-manifest-digest>
& $manager rollback
& $manager status
```

The payload contains the pinned CBM 0.9.0 plus its license and third-party notices. The window is a native WinUI 3 program. Its folder includes the .NET and Windows App SDK files it needs, so nothing has to be installed first. `coevon-host.exe` beside it owns tasks, dispatch and conversations, and starts and stops with the window. Rust dependency metadata and license texts are under `third-party`. `third-party/native.json` lists the .NET, Windows App SDK and Win2D parts. Where a package ships only a license address, that address is listed instead of a text. Reading a standalone source directory works without Git. Reading a Git checkout requires Git so that repository boundaries and ignore rules are respected. Install clangd and provider CLIs separately for actions that use them. Claude Code requires the independently installed Claude Proxy Guard. The Antigravity client uses the network route selected by the user; its file-access capabilities are checked independently. For a preview, use a dedicated empty install directory and disposable project and task copies. Older format-1 launchers can still use the compatibility executables in the payload.

