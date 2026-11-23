//! Exercise the production logger through an OTA mount hand-off.

use std::fs;
use std::path::Path;
use std::process::Command;

fn record(text: &str) {
    // kmsg appends to the recovery log before opening the kernel log.
    let _ = skyward_sys::kmsg(text);
}

fn holds_mount(path: &Path) -> bool {
    fs::read_dir("/proc/self/fd").unwrap().flatten().any(|fd| {
        fs::read_link(fd.path()).is_ok_and(|target| target.starts_with(path))
    })
}

#[test]
fn logs_survive_metadata_unmount_and_remount() {
    let ram = tempfile::tempdir_in("/dev/shm").unwrap();
    let fake = tempfile::tempdir().unwrap();
    let mount_test = std::env::var_os("SKYWARD_R19_MOUNT_FIXTURE");
    let root = mount_test.as_deref().map(Path::new).unwrap_or(fake.path());
    let metadata = root.join("metadata");
    let backing = root.join("backing");
    if mount_test.is_none() {
        fs::create_dir(&metadata).unwrap();
    }
    let path = ram.path().join("recovery.log");
    let diagnostic = metadata.join("diagnostic.log");
    skyward_sys::keep_log(&path).unwrap();
    skyward_sys::keep_log_also(&diagnostic).unwrap();
    record("before OTA");
    assert!(!holds_mount(&metadata));
    if mount_test.is_some() {
        // A continuously open disk-backed log reproduces r18's EBUSY.
        let old_log = fs::File::open(&diagnostic).unwrap();
        let busy = Command::new("umount").arg(&metadata).output().unwrap();
        assert!(!busy.status.success() && String::from_utf8_lossy(&busy.stderr).contains("busy"));
        drop(old_log);
    }

    let paused = skyward_sys::pause_disk_logs();
    if mount_test.is_some() {
        assert!(Command::new("umount").arg(&metadata).status().unwrap().success());
    } else {
        fs::rename(&metadata, &backing).unwrap();
    }
    record("during OTA, while metadata is gone");
    assert!(!diagnostic.exists());
    assert!(!holds_mount(&metadata));
    if mount_test.is_some() {
        assert!(Command::new("mount").arg("--bind").arg(&backing).arg(&metadata).status().unwrap().success());
    } else {
        fs::rename(&backing, &metadata).unwrap();
    }
    drop(paused);
    record("after OTA");

    // A legacy install script may remove the name in /tmp. The open RAM
    // file still supplies the complete snapshot to the export/checkpoint.
    fs::remove_file(path).unwrap();
    let live = String::from_utf8(skyward_sys::recovery_log().unwrap()).unwrap();
    assert!(live.contains("before OTA") && live.contains("during OTA") && live.contains("after OTA"), "{live}");
    let disk = fs::read_to_string(diagnostic).unwrap();
    assert!(disk.contains("before OTA") && disk.contains("after OTA") && !disk.contains("during OTA"), "{disk}");
    assert!(!holds_mount(&metadata));
}
