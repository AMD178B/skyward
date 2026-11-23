//! The update engine logs to RAM while it owns the metadata mount.

use anyhow::{Context, Result};
use std::fs;
#[cfg(target_os = "android")]
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[cfg(target_os = "android")]
const LIVE_ENGINE_LOG: &str = "/dev/skyward-update-engine.log";

#[cfg(target_os = "android")]
pub(crate) fn new_engine_log() -> Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600)
        .open(LIVE_ENGINE_LOG).with_context(|| format!("open {LIVE_ENGINE_LOG}"))
}

/// Export new output even if the metadata mount could not be restored.
#[cfg(target_os = "android")]
pub fn engine_log() -> std::io::Result<Vec<u8>> {
    match fs::read(LIVE_ENGINE_LOG) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::read(crate::ENGINE_LOG),
        live => live,
    }
}

/// Store the current session when /metadata is available again. A log
/// failure never overrides the outcome of an installation.
#[cfg(target_os = "android")]
pub fn save_run_logs_best_effort() {
    if let Err(error) = save_run_logs() {
        let _ = skyward_sys::kmsg(&format!("could not save OTA/Recovery logs; retained in RAM: {error:#}"));
    }
}

#[cfg(target_os = "android")]
fn save_run_logs() -> Result<()> {
    use skyward_block::mount;
    let at = Path::new("/metadata");
    anyhow::ensure!(mount::is_mount_point(at)?, "/metadata is not mounted");
    let read_only = mount::is_read_only(at)?;
    // Wait for any in-flight diagnostic write and stop it from opening a
    // file until this short writable interval and its remount are finished.
    let _paused = skyward_sys::pause_disk_logs();
    if read_only {
        skyward_vab::metadata_writable(true)?;
    }
    let result = (|| -> Result<()> {
        let folder = Path::new(skyward_sys::RUN);
        fs::create_dir_all(folder)?;
        save_log(Path::new(skyward_sys::LOG), &skyward_sys::recovery_log()?)?;
        match fs::read(LIVE_ENGINE_LOG) {
            Ok(bytes) => save_log(Path::new(crate::ENGINE_LOG), &bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("read {LIVE_ENGINE_LOG}")),
        }
        File::open(folder)?.sync_all()?;
        Ok(())
    })();
    if read_only {
        let restore = skyward_vab::metadata_writable(false);
        if let (Err(error), Err(remount)) = (&result, &restore) {
            return Err(anyhow::anyhow!("{error:#}; restore /metadata read-only: {remount:#}"));
        }
        restore?;
    }
    result
}

fn save_log(path: &Path, bytes: &[u8]) -> Result<()> {
    let folder = path.parent().context("log path has no parent")?;
    let mut pending = tempfile::NamedTempFile::new_in(folder)?;
    pending.write_all(bytes)?;
    pending.as_file().sync_all()?;
    // Close the handle before returning, including on a rename failure.
    drop(pending.persist(path).with_context(|| format!("save {}", path.display()))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoints_replace_the_previous_copy_and_close_the_file() {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("recovery.log");
        save_log(&target, b"before OTA\n").unwrap();
        save_log(&target, b"before OTA\nduring OTA\n").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"before OTA\nduring OTA\n");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        fs::rename(&target, directory.path().join("saved.log")).unwrap();
    }
}
