# Changelog

## 1.0.0-rc.2 - Startup, cache and CPU performance improvements

### Added

- Dedicated startup milestones and process-memory logging for configuration, executable/DLL loading, shader/asset caches, graphics initialization and title entry.
- Startup reporting for shader-cache hits, misses and invalidations.
- NVIDIA shader-cache provisioning that targets a 3072 MiB driver cache limit.
- Smart shader prewarming as the default offline preparation mode.
- Opt-in idle pipeline compilation for background warmup.
- `.part` staging and in-memory BLAKE3 receipts for DirectStorage asset-store writes.
- Fluxer and GitHub community links in the launcher.

### Changed

- Warmed critical drawn, compute and preload pipelines ahead of use while remaining shaders compile on demand.
- Keyed shader and pipeline caches by active startup settings and translator data tables.
- Increased cache-format and pipeline invalidation coverage for outdated or changed cache contents.
- Reused first-use pipeline compilation serially before binding; settled pipeline lookups remain lock-free.
- Capped startup and loading-screen pacing at 60 FPS without busy-waiting.
- Skipped redundant close-time state settlement for command lists that received no real work.
- Capped slow idle pipeline compilations at 100 ms and stopped the idle pass after a slow driver call.

### Fixed

- Cleaned up stale shader and DirectStorage cache entries instead of repeatedly reusing invalid data.
- Reduced startup and warmup lock contention around published pipeline, view and descriptor state.
- Added resumable staged publication for interrupted DirectStorage header updates.

### Release notes

- Portable package: `lemon-vi-win64.zip`
- SHA-256: `1a62041636e652c64389def9f36c6de95d9d764854ec4fd28ecac2aa977f3a2a3`
- The embedded shader-translation manifest could not be regenerated locally because the title executable and shader corpus were unavailable. Keep a separate clean rebuild and hardware warm restart pending before promoting this release candidate to stable.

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
