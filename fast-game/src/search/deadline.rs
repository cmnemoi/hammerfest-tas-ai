//! When to stop a search. Only the time spent computing counts, so that the other programs of the
//! computer do not change what is found.

use std::fs;
use std::time::Duration;

/// Its first number is how many nanoseconds this thread has spent on a processor.
const TIME_OF_THIS_THREAD: &str = "/proc/thread-self/schedstat";

#[derive(Clone, Copy, Debug)]
pub struct Deadline {
    at: Option<Duration>,
}

impl Deadline {
    pub const NEVER: Deadline = Deadline { at: None };

    /// To be used in the same thread only.
    pub fn after(duration: Duration) -> Deadline {
        Deadline { at: Some(time_computing() + duration) }
    }

    pub fn has_passed(self) -> bool {
        self.at.is_some_and(|at| time_computing() >= at)
    }
}

fn time_computing() -> Duration {
    let numbers =
        fs::read_to_string(TIME_OF_THIS_THREAD).expect("the time of a thread is only known on Linux");
    let nanoseconds = numbers.split(' ').next().and_then(|number| number.parse().ok());
    Duration::from_nanos(nanoseconds.expect("the time of a thread is a number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_does_not_count() {
        let deadline = Deadline::after(Duration::from_millis(30));

        std::thread::sleep(Duration::from_millis(60));
        assert!(!deadline.has_passed());

        while !deadline.has_passed() {
            std::hint::black_box(0);
        }
    }
}
