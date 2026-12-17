//! Waking the window when its frames stop (BUG-0029).
//!
//! Everything the app does happens in a frame: draining the tray's clicks,
//! turning a fire into a toast, driving an animation. While Settings is
//! closed, the frames keep coming because each one asks eframe for the next
//! (`TRAY_POLL`). That chain has one weak link: when eframe drops the request
//! — it has several early returns, and it discards a repaint it thinks is
//! outdated — no frame runs to ask again, and the app sits idle for good. A
//! dump of the owner's copy showed exactly that: the UI thread waiting with no
//! deadline, the tray's Open Settings unread in its channel, and one paint
//! asked for from outside the process bringing it all back.
//!
//! So a small thread watches the time of the last frame and, when none has
//! run for [`STALL`], asks for one from outside the chain: through egui, and
//! through Windows, which is the request that was proven to work. It logs
//! each stall once, so the log names the moments it had to step in.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// How often the watch looks.
const CHECK: Duration = Duration::from_millis(500);

/// How long without a frame counts as stopped. Frames come every 120 ms at the
/// slowest, so a second is many missed frames and no busy one.
const STALL: Duration = Duration::from_secs(1);

/// The watch over the window's frames. Dropping it stops the thread.
pub struct FrameWatch {
    started: Instant,
    /// Milliseconds after `started` at which the last frame ran.
    last: Arc<AtomicU64>,
    _stop: Sender<()>,
}

impl FrameWatch {
    /// Start watching; `wake` is called from the watch's thread whenever the
    /// frames have stopped. `None` when the thread could not be started,
    /// which is logged: the app runs as it did before the watch.
    pub fn start(wake: impl Fn() + Send + 'static) -> Option<Self> {
        Self::start_with(CHECK, STALL, wake)
    }

    fn start_with(
        check: Duration,
        stall: Duration,
        wake: impl Fn() + Send + 'static,
    ) -> Option<Self> {
        let started = Instant::now();
        let last = Arc::new(AtomicU64::new(0));
        let (stop, stopped) = mpsc::channel::<()>();
        let seen = Arc::clone(&last);
        let spawned = std::thread::Builder::new()
            .name("frame-watch".into())
            .spawn(move || {
                // Whether the current stall has been logged; a frame ends it.
                let mut reported = false;
                // Ends when the watch is dropped: the sender goes and the
                // channel disconnects.
                while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(check) {
                    let since = elapsed_ms(started).saturating_sub(seen.load(Ordering::Relaxed));
                    if since < millis(stall) {
                        reported = false;
                        continue;
                    }
                    if !reported {
                        tracing::warn!(
                            since_ms = since,
                            "the window had stopped running frames; it was asked to paint"
                        );
                        reported = true;
                    }
                    wake();
                }
            });
        match spawned {
            Ok(_) => Some(Self {
                started,
                last,
                _stop: stop,
            }),
            Err(error) => {
                tracing::error!(%error, "the frame watch could not be started");
                None
            }
        }
    }

    /// Note that a frame ran. Called at the start of every frame.
    pub fn frame(&self) {
        self.last.store(elapsed_ms(self.started), Ordering::Relaxed);
    }
}

fn elapsed_ms(since: Instant) -> u64 {
    millis(since.elapsed())
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    const CHECK: Duration = Duration::from_millis(10);
    const STALL: Duration = Duration::from_millis(250);

    fn counter() -> (Arc<AtomicUsize>, impl Fn() + Send + 'static) {
        let count = Arc::new(AtomicUsize::new(0));
        let woken = Arc::clone(&count);
        (count, move || {
            woken.fetch_add(1, Ordering::Relaxed);
        })
    }

    #[test]
    fn frames_that_stop_are_woken() {
        let (count, wake) = counter();
        let watch = FrameWatch::start_with(CHECK, STALL, wake).expect("the thread starts");
        watch.frame();
        std::thread::sleep(Duration::from_millis(1000));
        assert!(
            count.load(Ordering::Relaxed) > 0,
            "no frame for a second and the window was never asked to paint"
        );
    }

    #[test]
    fn frames_that_keep_coming_are_left_alone() {
        let (count, wake) = counter();
        let watch = FrameWatch::start_with(CHECK, STALL, wake).expect("the thread starts");
        for _ in 0..40 {
            watch.frame();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            count.load(Ordering::Relaxed),
            0,
            "the window was asked to paint while its frames were running"
        );
    }

    #[test]
    fn dropping_the_watch_stops_it() {
        let (count, wake) = counter();
        let watch = FrameWatch::start_with(CHECK, STALL, wake).expect("the thread starts");
        drop(watch);
        // Let a thread that ignored the drop reach its stall threshold.
        std::thread::sleep(Duration::from_millis(750));
        assert_eq!(
            count.load(Ordering::Relaxed),
            0,
            "a dropped watch still woke the window"
        );
    }
}
