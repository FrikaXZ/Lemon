//! Dedicated startup milestone and process-memory diagnostics.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::{Config, ensure_outside_repo};

static LOG: std::sync::OnceLock<Mutex<Writer>> = std::sync::OnceLock::new();

struct Writer {
    file: BufWriter<File>,
    started: Instant,
}

/// Opens the startup log, replacing any previous run's contents.
pub fn init() {
    let path = match startup_path() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("startup log: could not determine file: {error:#}");
            return;
        }
    };
    if let Err(error) = ensure_outside_repo(&path) {
        eprintln!(
            "startup log: refusing unsafe path {}: {error}",
            path.display()
        );
        return;
    }
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!(
            "startup log: could not create {}: {error}",
            parent.display()
        );
        return;
    }
    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
    {
        Ok(file) => {
            let _ = LOG.set(Mutex::new(Writer {
                file: BufWriter::new(file),
                started: Instant::now(),
            }));
            milestone("process", "startup logging initialized");
        }
        Err(error) => eprintln!("startup log: could not open {}: {error}", path.display()),
    }
}

fn startup_path() -> anyhow::Result<PathBuf> {
    if let Some(path) = std::env::var_os("LARP_STARTUP_LOG_FILE").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(path);
        anyhow::ensure!(
            path.is_absolute(),
            "LARP_STARTUP_LOG_FILE must be an absolute path"
        );
        return Ok(path);
    }
    Ok(Config::load()?.cache_dir.join("lemon-startup.log"))
}

fn wall_time_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[cfg(windows)]
fn memory_mb() -> (Option<u64>, Option<u64>) {
    use std::mem::size_of;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut process = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: current process handle and matching writable structure.
    if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut process, process.cb) } == 0 {
        return (None, None);
    }
    (
        Some(process.WorkingSetSize as u64 >> 20),
        Some(process.PagefileUsage as u64 >> 20),
    )
}

#[cfg(not(windows))]
fn memory_mb() -> (Option<u64>, Option<u64>) {
    (None, None)
}

fn append(line: &str) {
    let Some(log) = LOG.get() else {
        return;
    };
    if let Ok(mut writer) = log.lock() {
        let (working, private) = memory_mb();
        let working = working.map_or("n/a".into(), |v| v.to_string());
        let private = private.map_or("n/a".into(), |v| v.to_string());
        let elapsed = writer.started.elapsed().as_millis();
        let _ = writeln!(
            writer.file,
            "timestamp_unix_ms={} elapsed_ms={} working_set_mb={} private_usage_mb={} {line}",
            wall_time_ms(),
            elapsed,
            working,
            private
        );
        let _ = writer.file.flush();
    }
}

pub fn milestone(phase: &str, detail: &str) {
    append(&format!("phase={phase} status=ok detail={detail}"));
}

pub fn milestone_error(phase: &str, error: &impl std::fmt::Display) {
    append(&format!("phase={phase} status=error detail={error}"));
}

pub fn complete(success: bool) {
    append(&format!(
        "phase=process status={} detail=startup session complete",
        if success { "ok" } else { "error" }
    ));
}

pub fn phase_ms(start: Instant) -> u128 {
    start.elapsed().as_millis()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_path_defaults_to_cache() {
        let result = startup_path();
        assert!(result.is_ok());
    }

    #[test]
    fn wall_time_is_not_zero_after_epoch() {
        assert!(wall_time_ms() > 1_000_000_000_000);
    }
}
