# Lemon-VI installer

This directory contains the Lemon-VI Windows installer tools.

- `lemon-vi-setup.nsi` builds the NSIS per-user installer. It is invoked by
  `scripts/build-release.ps1`.
- `install.ps1` downloads the latest Windows zip from the Lemon-VI GitHub
  Releases page and installs it without administrator access.

## Download and install

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\installer\install.ps1
```

The default target is `%LOCALAPPDATA%\Lemon-VI`. Choose another location with:

```powershell
.\installer\install.ps1 -InstallDir 'D:\Games\Lemon-VI'
```

Existing `settings.ini`, `bindings.ini`, `launcher-config.json`,
`mod-profiles.json`, `vodka.json`, and `vodka-portable.txt` files are backed up
and preserved. Use `-OverwriteConfig` only when release defaults should replace
the existing configuration.

The compatibility executables remain `vodka.exe` and `vodka-launcher.exe`.
