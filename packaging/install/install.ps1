# Coevon installer for Windows x64.
#
#   irm https://rockpunkgod.github.io/coevon/install.ps1 | iex
#
# Settings come from environment variables, or from parameters with the longer form below:
#   COEVON_VERSION       -Version 1.2.0        a given release instead of the latest
#   COEVON_INSTALL_ROOT  -InstallRoot DIR      a dedicated folder instead of %LOCALAPPDATA%\Programs\Coevon
#   COEVON_ARCHIVE       -Archive FILE         a downloaded Coevon-<version>-windows-x86_64.zip; FILE.sha256 must be
#                                              next to it
#   COEVON_NO_MODIFY_PATH=1  -NoModifyPath     leave the user PATH alone
#   COEVON_NO_SHORTCUT=1     -NoShortcut       no Start menu entry
#   COEVON_DOWNLOAD_BASE                       a mirror of the GitHub release downloads (files under <base>/v<version>/)
#                            -Force            reinstall even if this version is installed
#                            -Uninstall [-Yes] remove Coevon
#
#   & ([scriptblock]::Create((irm https://rockpunkgod.github.io/coevon/install.ps1))) -Version 1.2.0
#
# It downloads the release ZIP and its SHA-256 file, checks them, and runs the coevon-install.exe inside, which checks
# every file again before it switches releases. Then it puts <root>\bin on the user PATH, where coevon.exe runs the
# selected release. Works in Windows PowerShell 5.1 and PowerShell 7. Everything happens inside Install-Coevon, which
# never calls exit: under iex that would close the window.

function Install-Coevon {
    [CmdletBinding()]
    param(
        [string]$Version = $env:COEVON_VERSION,
        [string]$InstallRoot = $env:COEVON_INSTALL_ROOT,
        [string]$Archive = $env:COEVON_ARCHIVE,
        [switch]$NoModifyPath,
        [switch]$NoShortcut,
        [switch]$Force,
        [switch]$Uninstall,
        [switch]$Yes
    )
    Set-StrictMode -Version 2
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $repo = 'rockpunkgod/coevon'
    $site = 'https://rockpunkgod.github.io/coevon'
    $marker = "ARCHMAP-RUST-INSTALL/1`n"
    $versionPattern = '\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?'

    function Test-Setting([string]$Value) {
        return -not [string]::IsNullOrEmpty($Value) -and $Value -notin @('0', 'false', 'no')
    }
    if (Test-Setting $env:COEVON_NO_MODIFY_PATH) { $NoModifyPath = $true }
    if (Test-Setting $env:COEVON_NO_SHORTCUT) { $NoShortcut = $true }

    # Runs a program and returns its exit code and output. Windows PowerShell would otherwise turn any line on stderr
    # into a stopping error.
    function Invoke-Native([string]$Program, [string[]]$Arguments) {
        $saved = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try {
            $lines = @(& $Program @Arguments 2>&1 | ForEach-Object { "$_" })
            $code = $LASTEXITCODE
        } finally {
            $ErrorActionPreference = $saved
        }
        return [pscustomobject]@{ Code = $code; Output = ($lines -join [Environment]::NewLine) }
    }

    function Get-Download([string]$Url, [string]$Path) {
        if (-not $Url.StartsWith('https://')) { throw "Refusing to download over anything but https: $Url" }
        Write-Verbose "GET $Url"
        for ($attempt = 1; ; $attempt++) {
            try {
                Invoke-WebRequest -Uri $Url -OutFile $Path -UseBasicParsing
                return
            } catch {
                if ($attempt -ge 3) { throw }
                Start-Sleep -Seconds (2 * $attempt)
            }
        }
    }

    # The latest release comes from GitHub's releases/latest redirect, which has no API rate limit.
    function Get-LatestVersion {
        $url = "https://github.com/$repo/releases/latest"
        Write-Verbose "HEAD $url"
        $response = Invoke-WebRequest -Uri $url -Method Head -UseBasicParsing
        $final = $null
        $base = $response.BaseResponse
        if ($base.PSObject.Properties['ResponseUri']) {
            $final = $base.ResponseUri
        } elseif ($base.PSObject.Properties['RequestMessage']) {
            $final = $base.RequestMessage.RequestUri
        }
        if ($null -eq $final -or $final.AbsolutePath -notmatch "/releases/tag/v($versionPattern)$") {
            throw "Could not find the latest Coevon release. Choose one with -Version (https://github.com/$repo/releases)."
        }
        return $Matches[1]
    }

    function Get-DefaultRoot {
        $programs = Join-Path $env:LOCALAPPDATA 'Programs'
        $old = Join-Path $programs 'ArchMap-Rust'
        $new = Join-Path $programs 'Coevon'
        if (-not (Test-Path -LiteralPath $new) -and (Test-Path -LiteralPath (Join-Path $old 'archmap-rust.root'))) {
            return $old
        }
        return $new
    }

    function Test-SameFolder([string]$A, [string]$B) {
        if ([string]::IsNullOrWhiteSpace($A) -or [string]::IsNullOrWhiteSpace($B)) { return $false }
        $left = [Environment]::ExpandEnvironmentVariables($A.Trim()).TrimEnd('\')
        $right = [Environment]::ExpandEnvironmentVariables($B.Trim()).TrimEnd('\')
        return [string]::Equals($left, $right, [StringComparison]::OrdinalIgnoreCase)
    }

    # Programs started from Explorer pick up a changed user PATH only after this broadcast; setting a variable through
    # .NET sends it.
    function Send-EnvironmentChange {
        $name = 'COEVON_INSTALL_' + [guid]::NewGuid().ToString('N')
        [Environment]::SetEnvironmentVariable($name, '1', 'User')
        [Environment]::SetEnvironmentVariable($name, $null, 'User')
    }

    function Test-UserPath([string]$Folder) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
        if ($null -eq $key) { return $false }
        try {
            $raw = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        } finally {
            $key.Dispose()
        }
        return @($raw -split ';' | Where-Object { Test-SameFolder $_ $Folder }).Count -gt 0
    }

    # Reads and writes the raw registry value, so entries like %USERPROFILE%\bin stay unexpanded.
    function Edit-UserPath([string]$Folder, [bool]$Add) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        try {
            $raw = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
            if ($null -ne $key.GetValue('Path')) { $kind = $key.GetValueKind('Path') }
            $parts = @($raw -split ';' | Where-Object { $_ -ne '' })
            $present = @($parts | Where-Object { Test-SameFolder $_ $Folder })
            if ($Add) {
                if ($present.Count -gt 0) { return $false }
                $parts += $Folder
            } else {
                if ($present.Count -eq 0) { return $false }
                $parts = @($parts | Where-Object { -not (Test-SameFolder $_ $Folder) })
            }
            $key.SetValue('Path', ($parts -join ';'), $kind)
        } finally {
            $key.Dispose()
        }
        Send-EnvironmentChange
        return $true
    }

    function Get-StartMenuShortcut([string]$Root) {
        $link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Coevon.lnk'
        if (-not (Test-Path -LiteralPath $link)) { return $null }
        try {
            $target = (New-Object -ComObject WScript.Shell).CreateShortcut($link).TargetPath
        } catch {
            return $null
        }
        if (Test-SameFolder $target (Join-Path $Root 'Coevon.exe')) { return $link }
        return $null
    }

    function Get-InstalledRelease([string]$Root) {
        $launcher = Join-Path $Root 'Coevon.exe'
        if (-not (Test-Path -LiteralPath (Join-Path $Root 'archmap-rust.root')) -or
            -not (Test-Path -LiteralPath $launcher)) {
            return $null
        }
        $status = Invoke-Native $launcher @('--root', $Root, 'status')
        if ($status.Code -ne 0) { return $null }
        try { return ($status.Output | ConvertFrom-Json).release } catch { return $null }
    }

    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
        throw "This installer is for Windows. On macOS and Linux run: curl -fsSL $site/install.sh | sh"
    }
    $machine = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    if ($machine -notin @('AMD64', 'ARM64')) {
        throw "Coevon for Windows needs a 64-bit Windows (this one reports $machine)."
    }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor
        [Net.SecurityProtocolType]::Tls12

    # A relative -InstallRoot follows the PowerShell location (as -Archive does), not the process folder, which
    # stays where PowerShell started after a cd.
    $root = if ($InstallRoot) {
        [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($InstallRoot))
    } else { Get-DefaultRoot }
    $root = $root.TrimEnd('\')
    $bin = Join-Path $root 'bin'
    $entry = Join-Path $bin 'coevon.exe'

    if ($Uninstall) {
        $markerFile = Join-Path $root 'archmap-rust.root'
        if (-not (Test-Path -LiteralPath $markerFile -PathType Leaf)) {
            Write-Host "Coevon is not installed in $root."
            return
        }
        if ([IO.File]::ReadAllText($markerFile) -cne $marker) { throw "$root is not a Coevon installation." }
        $protected = @([IO.Path]::GetPathRoot($root), $env:USERPROFILE, $env:LOCALAPPDATA, $env:APPDATA,
            (Join-Path $env:LOCALAPPDATA 'Programs'))
        foreach ($folder in $protected) {
            if (Test-SameFolder $root $folder) { throw "Refusing to remove $root." }
        }
        $running = @(Get-Process | ForEach-Object {
                try { $path = $_.Path } catch { $path = $null }
                if ($path -and $path.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)) { $_.ProcessName }
            } | Sort-Object -Unique)
        if ($running.Count -gt 0) {
            throw "Close Coevon first; still running: $($running -join ', ')."
        }
        $shortcut = Get-StartMenuShortcut $root
        Write-Host "This removes Coevon from $root"
        if (Test-UserPath $bin) { Write-Host "  and $bin from your user PATH" }
        if ($shortcut) { Write-Host "  and the Start menu entry $shortcut" }
        if (-not $Yes) {
            if ([Console]::IsInputRedirected -or -not [Environment]::UserInteractive) {
                throw 'Nobody can answer here; run again with -Yes.'
            }
            $answer = Read-Host 'Remove Coevon? [y/N]'
            if ($answer -notmatch '^(y|yes)$') {
                Write-Host 'Nothing was removed.'
                return
            }
        }
        if (Test-Path -LiteralPath $entry) {
            # Agents would otherwise keep starting a program that is gone.
            $removed = Invoke-Native $entry @('mcp-config', '--remove', '--client', 'all', '--yes')
            if ($removed.Code -eq 0) {
                if ($removed.Output) { Write-Host $removed.Output }
            } else {
                Write-Warning "Could not remove Coevon from your coding agents' settings; look for a 'coevon' entry there."
            }
        }
        if (Edit-UserPath $bin $false) { Write-Host "Removed $bin from your user PATH." }
        $env:Path = (@($env:Path -split ';' | Where-Object { $_ -and -not (Test-SameFolder $_ $bin) })) -join ';'
        if ($shortcut) { Remove-Item -LiteralPath $shortcut -Force }
        Remove-Item -LiteralPath $root -Recurse -Force
        Write-Host 'Coevon was removed. Your saved maps and settings were kept.'
        return
    }

    $work = Join-Path ([IO.Path]::GetTempPath()) ('coevon-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        if ($Archive) {
            $zip = (Resolve-Path -LiteralPath $Archive).ProviderPath
            $zipName = Split-Path -Leaf $zip
            if ($zipName -notmatch "^Coevon-($versionPattern)-windows-x86_64\.zip$") {
                throw '-Archive expects a file named Coevon-<version>-windows-x86_64.zip.'
            }
            $release = $Matches[1]
            $sumFile = "$zip.sha256"
            if (-not (Test-Path -LiteralPath $sumFile)) { throw "$sumFile is missing; download it from the same release." }
        } else {
            if ($Version -and $Version -ne 'latest') {
                $release = $Version.TrimStart('v')
                if ($release -notmatch "^$versionPattern$") { throw "-Version expects a version such as 1.2.0, not $Version." }
            } else {
                $release = Get-LatestVersion
            }
        }

        if (-not $Force -and (Test-Path -LiteralPath $entry) -and (Get-InstalledRelease $root) -eq $release) {
            Write-Host "Coevon $release is already installed in $root."
            if (-not (@($env:Path -split ';') | Where-Object { Test-SameFolder $_ $bin })) {
                Write-Host "Add $bin to your PATH to use the coevon command."
            }
            return
        }

        if (-not $Archive) {
            $downloads = if ($env:COEVON_DOWNLOAD_BASE) { $env:COEVON_DOWNLOAD_BASE.TrimEnd('/') } else {
                "https://github.com/$repo/releases/download"
            }
            $zipName = "Coevon-$release-windows-x86_64.zip"
            $zip = Join-Path $work $zipName
            $sumFile = "$zip.sha256"
            Write-Host "Downloading Coevon $release for Windows x64"
            try {
                Get-Download "$downloads/v$release/$zipName.sha256" $sumFile
            } catch {
                throw "Coevon $release has no Windows download, or the download site could not be reached. Releases: https://github.com/$repo/releases"
            }
            Get-Download "$downloads/v$release/$zipName" $zip
        }

        # The .sha256 line must name this ZIP, and the ZIP must match it.
        $line = (@(Get-Content -LiteralPath $sumFile -TotalCount 1) -join '').Trim()
        if ($line -notmatch '^([0-9A-Fa-f]{64}) [ *](.+)$' -or $Matches[2] -cne $zipName) {
            throw "$sumFile is not the checksum file of $zipName."
        }
        $expected = $Matches[1].ToLowerInvariant()
        $actual = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Verbose "SHA-256 $actual"
        if ($actual -ne $expected) { throw "$zipName does not match its published SHA-256 checksum. Nothing was changed." }
        Write-Host 'Verified download'

        # Refuse entries that would land outside the folder before anything is unpacked.
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $reader = [IO.Compression.ZipFile]::OpenRead($zip)
        try {
            foreach ($item in $reader.Entries) {
                $name = $item.FullName.Replace('\', '/')
                if ($name.StartsWith('/') -or $name.Contains(':') -or ($name.Split('/') -contains '..')) {
                    throw "Unsafe path in the archive: $($item.FullName)"
                }
            }
        } finally {
            $reader.Dispose()
        }
        $unpacked = Join-Path $work 'x'
        Expand-Archive -LiteralPath $zip -DestinationPath $unpacked
        $manager = Join-Path $unpacked 'coevon-install.exe'
        if (-not (Test-Path -LiteralPath $manager -PathType Leaf)) { throw 'The archive has no coevon-install.exe.' }

        $result = Invoke-Native $manager @('--root', $root, 'install')
        if ($result.Code -ne 0) { throw "Installation failed: $($result.Output)" }
        if ($result.Output) { Write-Verbose $result.Output }
        if (-not (Test-Path -LiteralPath $entry -PathType Leaf)) {
            throw "Coevon $release was installed in $root but has no coevon command; install version 1.2.0 or later."
        }
        $check = Invoke-Native $entry @('--version')
        if ($check.Code -ne 0 -or $check.Output.Trim() -cne "coevon $release") {
            throw "The installed coevon does not start: $($check.Output)"
        }

        if (-not $NoShortcut) {
            $link = Invoke-Native $entry @('shortcut')
            if ($link.Code -ne 0) { Write-Warning "No Start menu entry was made: $($link.Output)" }
        }

        $onPath = @($env:Path -split ';' | Where-Object { Test-SameFolder $_ $bin }).Count -gt 0
        if (-not $NoModifyPath) {
            if (Edit-UserPath $bin $true) {
                Write-Host "Added $bin to your user PATH."
            }
            if (-not $onPath) { $env:Path = "$env:Path;$bin" }
            $onPath = $true
        }

        Write-Host ''
        Write-Host "Coevon $release is installed in $root"
        if (-not $onPath) { Write-Host "Add $bin to your PATH to use the coevon command." }
        Write-Host ''
        Write-Host '  coevon map .        draw this folder''s code and open the map in your browser'
        Write-Host '  coevon mcp-config   connect Claude Code, Codex and Cursor'
        Write-Host ''
        Write-Host "To uninstall:  & ([scriptblock]::Create((irm $site/install.ps1))) -Uninstall"
    } finally {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}

if (Test-Path variable:args) { Install-Coevon @args } else { Install-Coevon }
