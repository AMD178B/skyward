//! Merging an update into the slot the phone runs from, as libsnapshot
//! follows a merge: started where it has not begun, then looked at every
//! two seconds until it ends, the bootloader told where it stands through
//! the phone's own boot control. On a thread of its own for the screen.

use anyhow::{Context, Result};
use skyward_vab::Merge;
use std::time::{Duration, Instant};

#[cfg(target_os = "android")]
use {
    skyward_binder::driver::Binder, skyward_sys::worker::Worker, skyward_vab::Slot, skyward_vab::boot::BootControl, std::os::fd::RawFd,
    std::thread,
};

/// How often a merge under way is looked at, as libsnapshot looks.
#[cfg(target_os = "android")]
const LOOK_EVERY: Duration = Duration::from_secs(2);

/// A quiet progress counter does not imply the kernel has stopped merging.
/// Only warn, at most once per interval, and keep following the merge.
const WARN_EVERY: Duration = Duration::from_secs(120);

struct ProgressWatch {
    best: f64,
    advanced: Instant,
    reported: Instant,
}

impl ProgressWatch {
    fn new(now: Instant) -> Self {
        Self { best: 0.0, advanced: now, reported: now }
    }

    fn observe(&mut self, done: f64, now: Instant) -> Option<Duration> {
        if done > self.best {
            self.best = done;
            self.advanced = now;
            self.reported = now;
        }
        if now.duration_since(self.reported) < WARN_EVERY {
            return None;
        }
        self.reported = now;
        Some(now.duration_since(self.advanced))
    }
}

/// Restore the recovery's read-only mount even if starting or polling failed.
/// Keep both causes when a failed merge also leaves /metadata writable.
fn with_metadata(mut writable: impl FnMut(bool) -> Result<()>, work: impl FnOnce() -> Result<Merge>) -> Result<Merge> {
    writable(true).context("make /metadata writable to merge the update")?;
    let merged = work();
    match (merged, writable(false).context("make /metadata read-only again")) {
        (result, Ok(())) => result,
        (Err(e), Err(back)) => Err(e.context(format!("restoring /metadata failed too: {back:#}"))),
        (Ok(state), Err(back)) => Err(back.context(format!("merge status {state:?}"))),
    }
}

/// Merge the update into `slot`, starting the merge first where `start`,
/// and follow it to its end, `each` told how every look at it went.
/// /metadata is writable while it runs, and read-only again after.
#[cfg(target_os = "android")]
pub fn run(slot: Slot, start: bool, each: &mut dyn FnMut(&Merge)) -> Result<Merge> {
    let (binder, hardware) = (Binder::open()?, Binder::hardware()?);
    let control = BootControl::open(&binder, &hardware)?;
    let tell = |status| control.set_merge_status(status);
    with_metadata(skyward_vab::metadata_writable, || {
        if start {
            skyward_vab::start_merge(slot, &tell)?;
        }
        let mut watch = ProgressWatch::new(Instant::now());
        loop {
            let merge = skyward_vab::check_merge(slot, &tell)?;
            each(&merge);
            let Merge::Going(done) = merge else {
                return Ok(merge);
            };
            if let Some(elapsed) = watch.observe(done, Instant::now()) {
                let _ = skyward_sys::kmsg(&format!(
                    "merge {}: no measured progress for {}s (now {:.2}%, best {:.2}%), still monitoring",
                    slot.suffix(),
                    elapsed.as_secs(),
                    done * 100.0,
                    watch.best * 100.0
                ));
            }
            thread::sleep(LOOK_EVERY);
        }
    })
}

#[cfg(target_os = "android")]
pub enum Event {
    /// How a look at the merge went.
    Looked(Merge),
    /// The merge could not be started or followed, and why.
    Failed(String),
}

/// A merge followed on a thread of its own.
#[cfg(target_os = "android")]
pub struct Merger {
    /// The screen lets it go once the merge has ended.
    worker: Worker<Event>,
}

#[cfg(target_os = "android")]
impl Merger {
    /// Follow the merge into `slot` as [`run`] does, starting it first where
    /// `start`.
    pub fn start(slot: Slot, start: bool) -> Result<Merger> {
        let worker = Worker::start("merge", move |tell| {
            if let Err(e) = run(slot, start, &mut |merge| {
                tell.tell(Event::Looked(*merge));
            }) {
                tell.tell(Event::Failed(format!("{e:#}")));
            }
        })?;
        Ok(Merger { worker })
    }

    /// Readable while events wait.
    pub fn fd(&self) -> RawFd {
        self.worker.fd()
    }

    /// The events since the last call.
    pub fn events(&self) -> Vec<Event> {
        self.worker.events()
    }

    /// Whether the merge is no longer followed: it ended, or failed.
    pub fn ended(&self) -> bool {
        self.worker.ended()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_progress_warnings_are_spaced_and_reset_on_progress() {
        let t = Instant::now();
        let mut watch = ProgressWatch::new(t);
        assert_eq!(watch.observe(0.0, t), None);
        assert_eq!(watch.observe(0.0, t + WARN_EVERY), Some(WARN_EVERY));
        assert_eq!(watch.observe(0.0, t + WARN_EVERY + Duration::from_secs(2)), None);
        assert_eq!(watch.observe(0.0, t + WARN_EVERY * 2), Some(WARN_EVERY * 2));
        let next = t + WARN_EVERY * 3;
        assert_eq!(watch.observe(0.5, next), None);
        assert_eq!(watch.observe(0.49, next + Duration::from_secs(2)), None);
        assert_eq!(watch.observe(0.5, next + WARN_EVERY), Some(WARN_EVERY));
    }

    #[test]
    fn metadata_is_restored_once_on_success_and_failure() {
        for outcome in [Ok(Merge::Done), Err(anyhow::anyhow!("poll failed"))] {
            let success = outcome.is_ok();
            let mut calls = Vec::new();
            let result = with_metadata(
                |rw| {
                    calls.push(rw);
                    Ok(())
                },
                || outcome,
            );
            assert_eq!(calls, [true, false]);
            assert_eq!(result.is_ok(), success);
        }
        assert!(with_metadata(|_| anyhow::bail!("mount failed"), || panic!("must not start")).is_err());
    }

    #[test]
    fn remount_failure_preserves_the_original_error_or_failure_code() {
        let remount = |rw: bool| {
            anyhow::ensure!(rw, "busy");
            Ok(())
        };
        let error = with_metadata(remount, || anyhow::bail!("poll failed")).unwrap_err();
        let why = format!("{error:#}");
        assert!(why.contains("busy") && why.contains("poll failed"));
        let error = with_metadata(remount, || Ok(Merge::Failed(skyward_vab::FailureCode::ReadStatus))).unwrap_err();
        let why = format!("{error:#}");
        assert!(why.contains("busy") && why.contains("ReadStatus"));
    }
}
