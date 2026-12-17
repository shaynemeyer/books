//! Section 24.2: Event loops and the reactor pattern.

use crossbeam_channel::{Receiver, RecvTimeoutError};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

/// Commands sent into the single-threaded reactor loop.
pub enum ReactorCommand {
    Schedule { delay: Duration, label: String },
    Shutdown,
}

/// Runs a single-threaded event loop that multiplexes incoming commands and
/// deadline timers using `BinaryHeap` + `recv_timeout` without busy-spinning.
pub fn run_timer_reactor(rx: Receiver<ReactorCommand>) -> Vec<String> {
    let mut timers: BinaryHeap<Reverse<(Instant, u64, String)>> = BinaryHeap::new();
    let mut next_seq = 0_u64;
    let mut fired = Vec::new();

    loop {
        // 1. Fire all timers whose deadline has arrived.
        let now = Instant::now();
        while let Some(Reverse((deadline, _, _))) = timers.peek() {
            if *deadline <= now {
                let Reverse((_, _, label)) = timers.pop().expect("peeked above");
                fired.push(label);
            } else {
                break;
            }
        }

        // 2. Sleep until the next timer deadline (or indefinitely if none are scheduled).
        let msg = match timers.peek() {
            Some(Reverse((next_deadline, _, _))) => {
                let wait = next_deadline.saturating_duration_since(Instant::now());
                match rx.recv_timeout(wait) {
                    Ok(cmd) => Some(cmd),
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            None => rx.recv().ok(),
        };

        match msg {
            Some(ReactorCommand::Schedule { delay, label }) => {
                next_seq += 1;
                timers.push(Reverse((Instant::now() + delay, next_seq, label)));
            }
            Some(ReactorCommand::Shutdown) | None => break,
        }
    }

    fired
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::bounded;
    use std::thread;

    #[test]
    fn reactor_fires_timers_in_deadline_order_without_busy_waiting() {
        let (tx, rx) = bounded(8);
        let handle = thread::spawn(move || run_timer_reactor(rx));

        tx.send(ReactorCommand::Schedule {
            delay: Duration::from_millis(200),
            label: "second".into(),
        })
        .unwrap();
        tx.send(ReactorCommand::Schedule {
            delay: Duration::from_millis(10),
            label: "first".into(),
        })
        .unwrap();

        // Shutdown drops pending timers, so leave a busy computer plenty of time.
        thread::sleep(Duration::from_secs(1));
        tx.send(ReactorCommand::Shutdown).unwrap();

        let fired = handle.join().unwrap();
        assert_eq!(fired, vec!["first", "second"]);
    }
}
