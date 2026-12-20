//! Reads one drive at a time in the background, and keeps the result for the page's questions.

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use whatfilled_bridge::{Session, from_milliseconds};
use whatfilled_helper::{HelperError, Progress, Step, read_drive};
use whatfilled_ntfs::Listing;

use crate::space;

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    /// Nothing was read yet.
    Idle,
    Busy {
        letter: char,
        step: &'static str,
        done: u64,
        total: u64,
    },
    /// The page can ask its questions.
    Ready,
    Failed {
        why: String,
    },
}

#[derive(Default)]
pub struct Reading(Arc<Shared>);

struct Shared {
    state: Mutex<State>,
    session: Mutex<Option<Session>>,
    cancelled: AtomicBool,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            state: Mutex::new(State::Idle),
            session: Mutex::new(None),
            cancelled: AtomicBool::new(false),
        }
    }
}

/// Goes on after another thread has panicked. Everything in here is valid at any time.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Reading {
    /// Starts to read a drive, unless that is going on already. The last result is gone first, so
    /// that there is never memory for two.
    pub fn start(&self, letter: char) {
        self.start_with(letter, read_drive);
    }

    fn start_with<R>(&self, letter: char, read: R)
    where
        R: FnOnce(char, Announce, Watch) -> Result<Listing, HelperError> + Send + 'static,
    {
        let shared = Arc::clone(&self.0);
        {
            let mut state = lock(&shared.state);
            if matches!(*state, State::Busy { .. }) {
                return;
            }
            *state = busy(letter, "starting", 0, 0);
        }
        shared.cancelled.store(false, Ordering::Release);
        thread::spawn(move || {
            // Whatever happens, the page must not wait forever.
            let end = End(Arc::clone(&shared));
            drop(lock(&shared.session).take());
            let state = shared.read(letter, read);
            end.with(state);
        });
    }

    pub fn state(&self) -> State {
        lock(&self.0.state).clone()
    }

    /// The helper notices it at its next message. During the admin prompt, there is none.
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Release);
    }

    /// Back to the start, and frees the memory. Does nothing while a drive is being read.
    pub fn forget(&self) {
        let mut state = lock(&self.0.state);
        if !matches!(*state, State::Busy { .. }) {
            *state = State::Idle;
            drop(lock(&self.0.session).take());
        }
    }

    /// `None` if there is nothing to ask about.
    pub fn with_session<T>(&self, ask: impl FnOnce(&mut Session) -> T) -> Option<T> {
        lock(&self.0.session).as_mut().map(ask)
    }
}

type Announce = Box<dyn FnOnce()>;
type Watch = Box<dyn FnMut(Progress) -> ControlFlow<()>>;

impl Shared {
    fn read<R>(self: &Arc<Self>, letter: char, read: R) -> State
    where
        R: FnOnce(char, Announce, Watch) -> Result<Listing, HelperError>,
    {
        let before = Arc::clone(self);
        let announce = move || *lock(&before.state) = busy(letter, "prompt", 0, 0);
        let during = Arc::clone(self);
        let watch = move |Progress { step, done, total }| {
            let step = match step {
                Step::Reading => "reading",
                Step::Receiving => "receiving",
            };
            *lock(&during.state) = busy(letter, step, done, total);
            if during.cancelled.load(Ordering::Acquire) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let listing = match read(letter, Box::new(announce), Box::new(watch)) {
            Ok(listing) => listing,
            Err(HelperError::Cancelled) => return State::Idle,
            Err(error) => {
                return State::Failed {
                    why: error.explain(letter),
                };
            }
        };
        *lock(&self.state) = busy(letter, "preparing", 0, 0);
        // Asked here, so that it belongs to the same moment as the list.
        let session = Session::new(listing, letter, now(), space(letter));
        if self.cancelled.load(Ordering::Acquire) {
            return State::Idle;
        }
        *lock(&self.session) = Some(session);
        State::Ready
    }
}

fn busy(letter: char, step: &'static str, done: u64, total: u64) -> State {
    State::Busy {
        letter,
        step,
        done,
        total,
    }
}

/// Sets the last state, also if the thread panics before it has one.
struct End(Arc<Shared>);

impl End {
    fn with(self, state: State) {
        *lock(&self.0.state) = state;
    }
}

impl Drop for End {
    fn drop(&mut self) {
        let mut state = lock(&self.0.state);
        if matches!(*state, State::Busy { .. }) {
            *state = State::Failed {
                why: "It stopped unexpectedly. Try again.".into(),
            };
        }
    }
}

/// The current date as NTFS stores it.
fn now() -> u64 {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    let milliseconds = since_1970.unwrap_or_default().as_millis();
    from_milliseconds(i64::try_from(milliseconds).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    fn empty() -> Listing {
        Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        }
    }

    fn wait_until(reading: &Reading, wanted: impl Fn(&State) -> bool) -> State {
        let start = Instant::now();
        loop {
            let state = reading.state();
            if wanted(&state) {
                return state;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "{state:?}");
            thread::sleep(Duration::from_millis(1));
        }
    }

    fn is_over(state: &State) -> bool {
        !matches!(state, State::Busy { .. })
    }

    #[test]
    fn from_the_prompt_to_the_answer_and_back() {
        let reading = Reading::default();
        assert_eq!(reading.state(), State::Idle);
        assert!(reading.with_session(|_| ()).is_none());

        let (next, step) = mpsc::channel::<()>();
        reading.start_with('C', move |_, announce, mut watch| {
            announce();
            step.recv().unwrap();
            let progress = Progress {
                step: Step::Reading,
                done: 1,
                total: 2,
            };
            assert!(watch(progress).is_continue());
            step.recv().unwrap();
            Ok(empty())
        });
        wait_until(&reading, |state| *state == busy('C', "prompt", 0, 0));
        // Only one at a time.
        reading.start_with('D', |_, _, _| panic!("a second one"));
        reading.forget();
        next.send(()).unwrap();
        wait_until(&reading, |state| *state == busy('C', "reading", 1, 2));
        next.send(()).unwrap();
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let answer = reading.with_session(|session| session.ask(r#"{"ask":"drive"}"#));
        let answer = answer.unwrap();
        assert!(answer.contains(r#""letter":"C""#), "{answer}");
        assert!(answer.contains(r#""space":{"free":"#), "{answer}");

        reading.forget();
        assert_eq!(reading.state(), State::Idle);
        assert!(reading.with_session(|_| ()).is_none());
    }

    #[test]
    fn every_end_is_one_that_the_page_can_show() {
        let reading = Reading::default();
        reading.start_with('C', |_, _, _| Err(HelperError::Declined));
        let State::Failed { why } = wait_until(&reading, is_over) else {
            panic!("it did not fail");
        };
        assert!(why.contains("choose Yes"), "{why}");

        reading.start_with('C', |_, _, _| panic!("on purpose"));
        let failed = wait_until(&reading, is_over);
        assert!(matches!(failed, State::Failed { .. }), "{failed:?}");

        // The old result is gone while the next drive is read, also if that fails.
        reading.start_with('C', |_, _, _| Ok(empty()));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        reading.start_with('C', |_, _, _| Err(HelperError::Stopped));
        wait_until(&reading, |state| matches!(state, State::Failed { .. }));
        assert!(reading.with_session(|_| ()).is_none());
    }

    #[test]
    fn cancelling_goes_back_to_the_start() {
        let reading = Reading::default();
        reading.start_with('C', |_, _, mut watch| {
            loop {
                let progress = Progress {
                    step: Step::Receiving,
                    done: 1,
                    total: 2,
                };
                if watch(progress).is_break() {
                    return Err(HelperError::Cancelled);
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        wait_until(&reading, |state| *state == busy('C', "receiving", 1, 2));
        reading.cancel();
        assert_eq!(wait_until(&reading, is_over), State::Idle);
        // The next one starts afresh.
        reading.start_with('C', |_, _, _| Ok(empty()));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
    }
}
