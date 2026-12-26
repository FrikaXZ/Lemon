# Changelog

## 1.0.0-rc2 - Startup, cache and CPU performance improvements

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
