//! The watchdog supervisor (docs/specs/supervisor.md).
//!
//! Started with no flag, it spawns the same executable with --worker and waits.
//! A clean exit is the user's Quit, and the supervisor follows it out; a
//! non-zero or signalled exit is a crash, which is recorded as a crash report
//! and restarted with 1, 2, 4, 8, 16 s of backoff. After five crashes inside
//! ten minutes it stops restarting and says so, because thrashing hides the
//! cause and is worse than being down. The worker holds the app's own instance
//! guard and the supervisor holds the supervisor's, so the two never collide.

use std::path::Path;
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

use ot_core::DataRoot;
use ot_core::logging::{self, HostInfo, RecentLines};

/// Five crashes inside this window stop the supervisor (spec §4).
pub const CRASH_WINDOW: Duration = Duration::from_secs(10 * 60);
/// How many crashes inside the window stop it.
pub const MAX_CRASHES: usize = 5;
/// The restart delays, in order: 1, 2, 4, 8, 16 s (spec §4).
pub const BACKOFF: [Duration; 5] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
];

/// A sliding ten-minute window of crash times (spec §4: an app that crashes
/// once a day runs forever, and one that cannot start gives up quickly).
#[derive(Debug, Default)]
pub struct CrashTracker {
    times: Vec<Instant>,
}

impl CrashTracker {
    /// Note a crash at `now` and return how many are inside the window.
    pub fn record(&mut self, now: Instant) -> usize {
        self.prune(now);
        self.times.push(now);
        self.times.len()
    }

    /// How many crashes are inside the window at `now`.
    #[cfg(test)]
    pub fn crashes_at(&mut self, now: Instant) -> usize {
        self.prune(now);
        self.times.len()
    }

    /// Whether the supervisor should stop restarting.
    pub fn tripped(&self) -> bool {
        self.times.len() >= MAX_CRASHES
    }

    fn prune(&mut self, now: Instant) {
        self.times
            .retain(|time| now.duration_since(*time) < CRASH_WINDOW);
    }
}

/// The pause before the next restart, given how many crashes have happened.
pub fn backoff(crashes: usize) -> Duration {
    BACKOFF[crashes.saturating_sub(1).min(BACKOFF.len() - 1)]
}

/// Whether an exit status means the worker crashed.
pub fn is_crash(status: &ExitStatus) -> bool {
    !status.success()
}

/// What the exit status says, for the log and the crash report.
pub fn describe(status: &ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit code {code}"),
        None => "a signalled exit".to_string(),
    }
}

/// Run the supervisor until the worker exits cleanly or the crash loop trips.
pub fn run(
    args: &[String],
    root: &DataRoot,
    recent: &RecentLines,
    host: HostInfo,
) -> std::process::ExitCode {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            tracing::error!(%error, "the worker's executable cannot be found");
            return std::process::ExitCode::FAILURE;
        }
    };
    println!("Supervisor:  watching the worker");
    // The file's name only: its folder is the user's, and the log and every
    // crash report built from it are to hold no path outside the data folder
    // (BUG-0028).
    let name = exe.file_name().map(|name| name.to_string_lossy());
    tracing::info!(
        exe = name.as_deref().unwrap_or("?"),
        "the supervisor started"
    );

    let mut crashes = CrashTracker::default();
    loop {
        // Everything the user asked for goes to the worker, except the role:
        // the debug flags and --data-dir must reach it across every restart.
        let mut command = Command::new(&exe);
        command.args(args.iter().filter(|arg| arg.as_str() != "--worker"));
        command.arg("--worker");
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                tracing::error!(%error, "the worker could not be started");
                ot_platform::console::report(
                    ot_platform::console::Kind::Error,
                    &ot_i18n::text("error-worker-cannot-start"),
                );
                return std::process::ExitCode::FAILURE;
            }
        };
        tracing::info!(pid = child.id(), "the worker started");

        let status = match child.wait() {
            Ok(status) => status,
            Err(error) => {
                tracing::error!(%error, "the worker could not be waited for");
                return std::process::ExitCode::FAILURE;
            }
        };
        if !is_crash(&status) {
            tracing::info!("the worker exited cleanly; the supervisor follows");
            return std::process::ExitCode::SUCCESS;
        }

        let count = crashes.record(Instant::now());
        let exit = describe(&status);
        match logging::record_worker_crash(root, &host, &exit, recent) {
            Some(path) => {
                tracing::warn!(%exit, crashes = count, report = %path.display(), "the worker crashed");
            }
            None => {
                tracing::warn!(%exit, crashes = count, "the worker crashed");
            }
        }

        if crashes.tripped() {
            tracing::error!(
                crashes = count,
                "the worker crashed too often; the supervisor stops"
            );
            let crash_dir = root.path().join("logs").join("crash");
            ot_platform::console::report(
                ot_platform::console::Kind::Error,
                &ot_i18n::text_with(
                    "error-crash-loop",
                    &[("path", Path::new(&crash_dir).display().to_string().into())],
                ),
            );
            return std::process::ExitCode::FAILURE;
        }

        let delay = backoff(count);
        tracing::info!(
            seconds = delay.as_secs(),
            "the supervisor will restart the worker"
        );
        std::thread::sleep(delay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backoff_is_one_two_four_eight_sixteen_and_then_sixteen() {
        let waits: Vec<u64> = (1..=7).map(|crashes| backoff(crashes).as_secs()).collect();
        assert_eq!(waits, [1, 2, 4, 8, 16, 16, 16]);
        assert_eq!(
            backoff(0),
            Duration::from_secs(1),
            "a first crash waits a second"
        );
    }

    #[test]
    fn five_crashes_inside_ten_minutes_trip_and_five_over_hours_do_not() {
        let base = Instant::now();
        let mut quick = CrashTracker::default();
        for step in 0..5 {
            quick.record(base + Duration::from_secs(step * 60));
        }
        assert!(quick.tripped(), "five inside the window is a loop");
        assert_eq!(quick.crashes_at(base + Duration::from_secs(5 * 60)), 5);

        let mut slow = CrashTracker::default();
        for step in 0..5 {
            slow.record(base + Duration::from_secs(step * 3600));
            assert!(!slow.tripped(), "one an hour is not a loop");
        }
        // The first has aged out of the ten-minute window by the last one.
        assert_eq!(slow.crashes_at(base + Duration::from_secs(4 * 3600)), 1);
    }

    #[test]
    fn a_zero_code_is_clean_and_anything_else_is_a_crash() {
        let clean = std::process::Command::new("cmd")
            .args(["/C", "exit 0"])
            .status()
            .expect("a shell");
        assert!(!is_crash(&clean));
        let failed = std::process::Command::new("cmd")
            .args(["/C", "exit 3"])
            .status()
            .expect("a shell");
        assert!(is_crash(&failed));
        assert_eq!(describe(&failed), "exit code 3");
    }
}
