# Changelog

## 1.0.0-rc.2 - Startup, cache and CPU performance improvements

- Added startup milestone, memory, shader-cache and DirectStorage asset-cache diagnostics.
- Added Smart shader prewarming, opt-in idle pipeline compilation and slow idle compile cutoffs.
- Improved shader, pipeline and DirectStorage asset-cache persistence and invalidation.
- Reduced startup CPU synchronization overhead and added 60 FPS loading-screen pacing.
- Added `.part` staging for interrupted DirectStorage store header updates.

## 1.0.0-rc1 - Lemon-VI rebrand and Windows release packaging

Lemon-VI is a rebranded Windows build of the VODKA compatibility layer for the Xbox Series title, based on VODKA 0.9.2.

⚠️ AMD Radeon support is experimental (RDNA 2 or newer). Even high-end GPUs may crash, show missing textures or fail to start. Start with FSR and frame generation off.

### Lemon-VI branding

- Added Lemon-VI branding to the launcher, application title, setup installer and Windows package.
- Kept `vodka.exe` and `vodka-launcher.exe` as compatibility executable names.
- Kept `LARP_*` environment variables and existing VODKA configuration formats unchanged.
- Added Lemon-VI release assets for portable and per-user Windows installations.

### Installer

- Added `Lemon-VI-Setup.exe`, a per-user NSIS installer that does not require administrator access.
- Added `installer/install.ps1`, which downloads the latest Lemon-VI GitHub release.
- The installer prefers `lemon-vi-win64.zip`, verifies `SHA256SUMS.txt` when available, and safely extracts the selected archive.
- Existing settings, bindings, mod profiles and launcher configuration are backed up and preserved by default.
- Use `-OverwriteConfig` with `installer/install.ps1` only to replace existing Lemon-VI configuration files.

### Packaging

- Added the portable Windows package `lemon-vi-win64.zip`.
- Included `vodka.exe`, `vodka-launcher.exe`, replacement shaders, documentation, licenses and Linux helper files in the Windows package.
- Updated release and mirror packaging scripts to use Lemon-VI asset names.
- Added SHA-256 checksum entries for `lemon-vi-win64.zip` and `Lemon-VI-Setup.exe`.

### Installation

Verify and run the per-user installer:

```powershell
Get-FileHash -Algorithm SHA256 .\Lemon-VI-Setup.exe
```

Verify and extract the portable package:

```powershell
Get-FileHash -Algorithm SHA256 .\lemon-vi-win64.zip
```

### Checksums

```text
86dc60a9630703c79a3e23478ff408ce8c68deefb1b7625941ac4bfd314f165f  lemon-vi-win64.zip
7562748c555fd862333425ac0b0e8e7fafe2af5a6f2b2136aa03fb4583fc52e1  Lemon-VI-Setup.exe
```

### Known release-candidate limitation

The package was assembled from the existing successful runtime and launcher builds. A full release rebuild stopped at the stale embedded shader-translation manifest gate. Regenerate the shader manifest and run a final clean build before promoting this candidate to a stable release.
