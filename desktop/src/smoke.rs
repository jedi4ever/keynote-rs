//! Launch tests (`KEYNOTE_VIEWER_SMOKE=1 keynote-viewer [DECK]`): the app quits by itself
//! once the player is ready (and showed DECK), so CI and `scripts/desktop-docker.sh` can
//! check a real start under Xvfb. Exit 0 = ready (and opened), 1 = the page reported an
//! error, 2 = nothing reported within the timeout. `KEYNOTE_VIEWER_SMOKE_LINGER_MS` keeps
//! the window up that long after the last report (for a screenshot).

use std::time::Duration;

/// Whether this run is a launch test, and how long to linger before quitting.
#[derive(Debug, Default, Clone, Copy)]
pub struct Smoke {
    enabled: bool,
    linger: Duration,
}

impl Smoke {
    /// From the environment: `KEYNOTE_VIEWER_SMOKE` set to anything but empty or `0`.
    #[must_use]
    pub fn from_env() -> Self {
        let value = std::env::var("KEYNOTE_VIEWER_SMOKE").unwrap_or_default();
        let linger = std::env::var("KEYNOTE_VIEWER_SMOKE_LINGER_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(Duration::ZERO, |ms| Duration::from_millis(ms.min(60_000)));
        Smoke {
            enabled: !value.is_empty() && value != "0",
            linger,
        }
    }

    /// How long the window stays up after the deciding report.
    #[must_use]
    pub fn linger(self) -> Duration {
        self.linger
    }

    /// Exits with 2 after `timeout` unless the page reported before.
    pub fn arm(self, timeout: Duration) {
        if self.enabled {
            std::thread::spawn(move || {
                std::thread::sleep(timeout + self.linger);
                eprintln!("keynote-viewer: smoke run timed out after {timeout:?}");
                std::process::exit(2);
            });
        }
    }

    /// The exit code a page report ends the run with: `ready` ends it when no granted deck
    /// waits to be opened, `opened` ends it, `error` fails it.
    #[must_use]
    pub fn exit_code(self, kind: &str, decks_waiting: bool) -> Option<i32> {
        if !self.enabled {
            return None;
        }
        match kind {
            "ready" if !decks_waiting => Some(0),
            "opened" => Some(0),
            "error" => Some(1),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_smoke_runs_exit() {
        assert_eq!(Smoke::default().exit_code("opened", false), None);
        let smoke = Smoke {
            enabled: true,
            linger: Duration::ZERO,
        };
        assert_eq!(smoke.exit_code("ready", false), Some(0));
        assert_eq!(smoke.exit_code("ready", true), None);
        assert_eq!(smoke.exit_code("opened", false), Some(0));
        assert_eq!(smoke.exit_code("error", true), Some(1));
        assert_eq!(smoke.exit_code("other", false), None);
    }
}
