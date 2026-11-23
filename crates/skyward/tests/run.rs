//! What the recovery service keeps for itself stays in its own folder,
//! where install scripts that empty /tmp leave it, and where the recovery's
//! own domain may write at all: the root of a recovery is the ramdisk, on
//! which it has only `search`.

use std::path::Path;

#[test]
fn the_logs_the_recovery_saves_are_in_its_own_folder() {
    for log in [skyward_sys::LOG, skyward_install::ENGINE_LOG, skyward_install::SCRIPT_LOG] {
        assert!(Path::new(log).starts_with(skyward_sys::RUN), "{log}");
    }
    // Install scripts empty /tmp, so nothing the recovery keeps for itself
    // may live there.
    assert!(!Path::new(skyward_sys::RUN).starts_with("/tmp"));
    // The ramdisk's root is labelled `rootfs`, which the recovery's domain
    // may only search: a folder there cannot be made at all.
    assert!(!Path::new(skyward_sys::RUN).starts_with("/skyward"));
    // /metadata/ota is the one directory the recovery may create in.
    assert!(Path::new(skyward_sys::RUN).starts_with("/metadata/ota"));
}
