//! Section 5.6: a download that is always in exactly one state.
//!
//! A state can't be made without its data:
//!
//! ```compile_fail,E0063
//! use book_examples::ch05::states::Download;
//! let download = Download::Running { received: 400 };
//! ```
//!
//! A state can't have data that belongs to another one:
//!
//! ```compile_fail,E0559
//! use book_examples::ch05::states::Download;
//! let download = Download::Done { size: 1000, reason: String::from("connection lost") };
//! ```
//!
//! After a change of state, the old value can't be used:
//!
//! ```compile_fail,E0382
//! use book_examples::ch05::states::Download;
//! let waiting = Download::Waiting;
//! let running = waiting.start(1000);
//! waiting.describe();
//! ```
//!
//! With a type for each state, a method that makes no sense doesn't exist:
//!
//! ```compile_fail,E0599
//! use book_examples::ch05::states::WaitingDownload;
//! WaitingDownload.receive(400);
//! ```

/// A download, in one of its four states.
pub enum Download {
    Waiting,
    Running { received: u64, total: u64 },
    Done { size: u64 },
    Failed { reason: String },
}

impl Download {
    /// Starts a waiting download.
    pub fn start(self, total: u64) -> Self {
        match self {
            Self::Waiting => Self::Running { received: 0, total },
            other => other,
        }
    }

    /// Adds bytes to a running download, and finishes it when they have all arrived.
    pub fn receive(self, bytes: u64) -> Self {
        match self {
            Self::Running { received, total } if received + bytes < total => Self::Running {
                received: received + bytes,
                total,
            },
            Self::Running { total, .. } => Self::Done { size: total },
            other => other,
        }
    }

    /// Ends a download that hasn't finished.
    pub fn fail(self, reason: &str) -> Self {
        match self {
            Self::Waiting | Self::Running { .. } => Self::Failed {
                reason: String::from(reason),
            },
            other => other,
        }
    }

    /// Describes the state in a few words.
    pub fn describe(&self) -> String {
        match self {
            Self::Waiting => String::from("waiting"),
            Self::Running { received, total } => format!("{received} of {total} bytes"),
            Self::Done { size } => format!("done, {size} bytes"),
            Self::Failed { reason } => format!("failed: {reason}"),
        }
    }
}

/// A download that hasn't started, as a type of its own.
pub struct WaitingDownload;

/// A download in progress, as a type of its own.
pub struct RunningDownload {
    pub received: u64,
    pub total: u64,
}

impl WaitingDownload {
    /// Starts the download.
    pub fn start(self, total: u64) -> RunningDownload {
        RunningDownload { received: 0, total }
    }
}

impl RunningDownload {
    /// Adds bytes to the download.
    pub fn receive(self, bytes: u64) -> Self {
        Self {
            received: self.received + bytes,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_runs_to_the_end() {
        let mut download = Download::Waiting;
        assert_eq!(download.describe(), "waiting");
        download = download.start(1000);
        download = download.receive(400);
        assert_eq!(download.describe(), "400 of 1000 bytes");
        download = download.receive(600);
        assert_eq!(download.describe(), "done, 1000 bytes");
    }

    #[test]
    fn a_download_can_fail_before_it_is_done() {
        let download = Download::Waiting.start(1000).fail("connection lost");
        assert_eq!(download.describe(), "failed: connection lost");
    }

    #[test]
    fn actions_that_make_no_sense_change_nothing() {
        let done = Download::Waiting.start(5).receive(5);
        assert_eq!(done.fail("connection lost").describe(), "done, 5 bytes");
        assert_eq!(Download::Waiting.receive(5).describe(), "waiting");
    }

    #[test]
    fn each_state_can_be_a_type() {
        let running = WaitingDownload.start(1000).receive(400);
        assert_eq!((running.received, running.total), (400, 1000));
    }
}
