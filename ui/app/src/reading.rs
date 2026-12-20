//! Reads one drive at a time in the background, and keeps the result for the page's questions. A
//! drive can be read again, to compare the two readings. Both are only ever in memory.

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use whatfilled_bridge::{Earlier, Session, from_milliseconds};
use whatfilled_helper::{HelperError, Progress, Step, read_drive};
use whatfilled_ntfs::Listing;

use crate::{serial, space};

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum State {
    /// Nothing was read yet.
    Idle,
    Busy {
        letter: char,
        /// Whether this reading is to be compared with the last one.
        again: bool,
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

pub struct Reading(Arc<Shared>);

struct Shared {
    state: Mutex<State>,
    session: Mutex<Option<Last>>,
    cancelled: AtomicBool,
    /// Whether the reading that goes on is to be compared with the last one.
    again: AtomicBool,
    /// Asks Windows for the serial number of a drive.
    serial: fn(char) -> Option<u32>,
}

/// The last reading, and the serial number of its drive, if Windows knew it.
struct Last {
    session: Session,
    serial: Option<u32>,
}

impl Default for Reading {
    fn default() -> Self {
        Reading::with_serial(serial)
    }
}

/// Goes on after another thread has panicked. Everything in here is valid at any time.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Reading {
    fn with_serial(serial: fn(char) -> Option<u32>) -> Reading {
        Reading(Arc::new(Shared {
            state: Mutex::new(State::Idle),
            session: Mutex::new(None),
            cancelled: AtomicBool::new(false),
            again: AtomicBool::new(false),
            serial,
        }))
    }

    /// Starts to read a drive, unless that is going on already. The last result is gone first, so
    /// that there is never memory for two lists. This is a first reading: there is nothing to
    /// compare it with.
    pub fn start(&self, letter: char) {
        self.start_with(letter, Next::First, read_drive);
    }

    /// Reads the drive of the last reading again, to compare the two. Does nothing if there is none.
    pub fn again(&self) {
        let letter = lock(&self.0.session)
            .as_ref()
            .map(|last| last.session.letter());
        if let Some(letter) = letter {
            self.start_with(letter, Next::Again, read_drive);
        }
    }

    fn start_with<R>(&self, letter: char, next: Next, read: R)
    where
        R: FnOnce(char, Announce, Watch) -> Result<Listing, HelperError> + Send + 'static,
    {
        let shared = Arc::clone(&self.0);
        {
            let mut state = lock(&shared.state);
            if matches!(*state, State::Busy { .. }) {
                return;
            }
            *state = busy_as(letter, next == Next::Again, "starting", 0, 0);
        }
        shared.cancelled.store(false, Ordering::Release);
        shared.again.store(next == Next::Again, Ordering::Release);
        thread::spawn(move || {
            // Whatever happens, the page must not wait forever.
            let end = End(Arc::clone(&shared));
            // There is never memory for two lists, only for one list and one small first reading.
            // That is kept only to read the same drive again, and is gone when this thread ends, also
            // if the reading fails or is cancelled. Then the next reading is a first one again.
            let last = lock(&shared.session).take();
            let earlier = last
                .filter(|last| next == Next::Again && last.session.letter() == letter)
                .map(|last| (last.session.keep(), last.serial));
            let state = shared.read(letter, read, earlier);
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
        lock(&self.0.session)
            .as_mut()
            .map(|last| ask(&mut last.session))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    First,
    /// The same drive again, to compare.
    Again,
}

type Announce = Box<dyn FnOnce()>;
type Watch = Box<dyn FnMut(Progress) -> ControlFlow<()>>;

impl Shared {
    /// `earlier` is the last reading of this drive, kept small, and the serial number of its drive.
    fn read<R>(
        self: &Arc<Self>,
        letter: char,
        read: R,
        earlier: Option<(Earlier, Option<u32>)>,
    ) -> State
    where
        R: FnOnce(char, Announce, Watch) -> Result<Listing, HelperError>,
    {
        let before = Arc::clone(self);
        let announce = move || *lock(&before.state) = before.busy(letter, "prompt", 0, 0);
        let during = Arc::clone(self);
        let watch = move |Progress { step, done, total }| {
            let step = match step {
                Step::Reading => "reading",
                Step::Receiving => "receiving",
            };
            *lock(&during.state) = during.busy(letter, step, done, total);
            if during.cancelled.load(Ordering::Acquire) {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        // The first reading is gone with this thread. Whoever reads again must know that.
        let gone = if earlier.is_some() {
            " Nothing was kept of the first reading, so the next one is a first reading again."
        } else {
            ""
        };
        let listing = match read(letter, Box::new(announce), Box::new(watch)) {
            Ok(listing) => listing,
            Err(HelperError::Cancelled) if earlier.is_none() => return State::Idle,
            Err(HelperError::Cancelled) => {
                let why = format!("The second reading was cancelled.{gone}");
                return State::Failed { why };
            }
            Err(error) => {
                return State::Failed {
                    why: format!("{}{gone}", error.explain(letter)),
                };
            }
        };
        *lock(&self.state) = self.busy(letter, "preparing", 0, 0);
        // Asked here, so that they belong to the same moment as the list.
        let serial = (self.serial)(letter);
        let space = space(letter);
        // The same letter is not enough: a USB stick can be swapped for another one. If Windows doesn't
        // know the serial number, it can't be the same drive.
        let earlier = earlier.filter(|(_, before)| serial.is_some() && *before == serial);
        let earlier = earlier.map(|(earlier, _)| earlier);
        let session = Session::new(listing, letter, now(), space, earlier);
        if self.cancelled.load(Ordering::Acquire) {
            return State::Idle;
        }
        *lock(&self.session) = Some(Last { session, serial });
        State::Ready
    }
}

impl Shared {
    fn busy(&self, letter: char, step: &'static str, done: u64, total: u64) -> State {
        let again = self.again.load(Ordering::Acquire);
        busy_as(letter, again, step, done, total)
    }
}

fn busy_as(letter: char, again: bool, step: &'static str, done: u64, total: u64) -> State {
    State::Busy {
        again,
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

    /// For a first reading.
    fn busy(letter: char, step: &'static str, done: u64, total: u64) -> State {
        busy_as(letter, false, step, done, total)
    }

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
        reading.start_with('C', Next::First, move |_, announce, mut watch| {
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
        reading.start_with('D', Next::First, |_, _, _| panic!("a second one"));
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
        reading.start_with('C', Next::First, |_, _, _| Err(HelperError::Declined));
        let State::Failed { why } = wait_until(&reading, is_over) else {
            panic!("it did not fail");
        };
        assert!(why.contains("choose Yes"), "{why}");

        reading.start_with('C', Next::First, |_, _, _| panic!("on purpose"));
        let failed = wait_until(&reading, is_over);
        assert!(matches!(failed, State::Failed { .. }), "{failed:?}");

        // The old result is gone while the next drive is read, also if that fails.
        reading.start_with('C', Next::First, |_, _, _| Ok(empty()));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        reading.start_with('C', Next::First, |_, _, _| Err(HelperError::Stopped));
        wait_until(&reading, |state| matches!(state, State::Failed { .. }));
        assert!(reading.with_session(|_| ()).is_none());
    }

    #[test]
    fn cancelling_goes_back_to_the_start() {
        let reading = Reading::default();
        reading.start_with('C', Next::First, |_, _, mut watch| {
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
        reading.start_with('C', Next::First, |_, _, _| Ok(empty()));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
    }

    // ---- Reading again ----------------------------------------------------------------------

    use std::sync::atomic::AtomicU32;
    use whatfilled_ntfs::{Entry, FileReference, Name};

    /// A drive with its top folder and these files, each as its record and its bytes.
    fn drive(files: &[(u64, u64)]) -> Listing {
        let entry = |record, is_directory, parent, on_disk| Entry {
            reference: FileReference {
                record,
                sequence: 1,
            },
            is_directory,
            created: 1,
            modified: 1,
            names: [Name {
                text: format!("{record}").into(),
                created: 1,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk,
            alternate_streams: Box::default(),
        };
        let mut entries = vec![entry(5, true, None, 0)];
        entries.extend(
            files
                .iter()
                .map(|&(record, bytes)| entry(record, false, Some(0), bytes)),
        );
        Listing {
            entries,
            unreadable: Vec::new(),
        }
    }

    fn same_drive(_: char) -> Option<u32> {
        Some(7)
    }

    /// Reads `first`, then reads `second` in the way that `next` says, and gives the answer to
    /// `compare`.
    fn read_twice(reading: &Reading, first: Listing, next: Next, second: Listing) -> String {
        reading.start_with('C', Next::First, move |_, _, _| Ok(first));
        assert_eq!(wait_until(reading, is_over), State::Ready);
        reading.start_with('C', next, move |_, _, _| Ok(second));
        assert_eq!(wait_until(reading, is_over), State::Ready);
        reading
            .with_session(|session| session.ask(r#"{"ask":"compare"}"#))
            .unwrap()
    }

    const NOTHING_TO_COMPARE: &str = r#"{"error":"There is no first reading to compare with."}"#;

    #[test]
    fn the_page_knows_that_it_reads_again() {
        let reading = Reading::with_serial(same_drive);
        reading.start_with('C', Next::First, |_, _, _| Ok(drive(&[])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let (next, step) = mpsc::channel::<()>();
        reading.start_with('C', Next::Again, move |_, announce, _| {
            announce();
            step.recv().unwrap();
            Ok(drive(&[]))
        });
        let prompt = busy_as('C', true, "prompt", 0, 0);
        wait_until(&reading, |state| *state == prompt);
        next.send(()).unwrap();
        assert_eq!(wait_until(&reading, is_over), State::Ready);
    }

    #[test]
    fn read_again_and_compare() {
        let reading = Reading::with_serial(same_drive);
        let answer = read_twice(
            &reading,
            drive(&[(40, 10)]),
            Next::Again,
            drive(&[(40, 25), (41, 3)]),
        );
        assert!(
            answer.contains(r#""new":{"total":{"files":1,"bytes":3}"#),
            "{answer}"
        );
        assert!(
            answer.contains(r#""grew":{"total":{"files":1,"bytes":15}"#),
            "{answer}"
        );
        let about = reading.with_session(|session| session.ask(r#"{"ask":"drive"}"#));
        assert!(!about.unwrap().contains(r#""since":null"#));

        // A third time: compared with the second one.
        reading.start_with('C', Next::Again, |_, _, _| Ok(drive(&[(40, 25), (41, 3)])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let answer = reading.with_session(|session| session.ask(r#"{"ask":"compare"}"#));
        assert!(
            answer
                .unwrap()
                .contains(r#""new":{"total":{"files":0,"bytes":0}"#)
        );
    }

    #[test]
    fn reading_another_drive_forgets_the_first_reading() {
        let reading = Reading::with_serial(same_drive);
        let answer = read_twice(&reading, drive(&[(40, 10)]), Next::First, drive(&[(41, 3)]));
        assert_eq!(answer, NOTHING_TO_COMPARE);

        // Another letter: a first reading too, even if it is asked to read again.
        reading.start_with('D', Next::Again, |_, _, _| Ok(drive(&[(41, 3)])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let answer = reading.with_session(|session| session.ask(r#"{"ask":"compare"}"#));
        assert_eq!(answer.unwrap(), NOTHING_TO_COMPARE);

        // Back to the start forgets it too.
        reading.forget();
        reading.start_with('D', Next::Again, |_, _, _| Ok(drive(&[(41, 3)])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let answer = reading.with_session(|session| session.ask(r#"{"ask":"compare"}"#));
        assert_eq!(answer.unwrap(), NOTHING_TO_COMPARE);
    }

    #[test]
    fn a_cancelled_or_failed_second_reading_forgets_the_first() {
        let reading = Reading::with_serial(same_drive);
        for end in [HelperError::Cancelled, HelperError::Stopped] {
            reading.start_with('C', Next::First, |_, _, _| Ok(drive(&[(40, 10)])));
            assert_eq!(wait_until(&reading, is_over), State::Ready);
            reading.start_with('C', Next::Again, move |_, _, _| Err(end));
            // The page says so, also after a cancel, because the first reading is gone too.
            let State::Failed { why } = wait_until(&reading, is_over) else {
                panic!("it did not say so");
            };
            assert!(
                why.ends_with("so the next one is a first reading again."),
                "{why}"
            );
            assert!(reading.with_session(|_| ()).is_none());
            // The page can't ask to read again now, and the next reading is a first one.
            reading.start_with('C', Next::Again, |_, _, _| Ok(drive(&[(40, 10)])));
            assert_eq!(wait_until(&reading, is_over), State::Ready);
            let answer = reading.with_session(|session| session.ask(r#"{"ask":"compare"}"#));
            assert_eq!(answer.unwrap(), NOTHING_TO_COMPARE);
        }
    }

    static SERIAL: AtomicU32 = AtomicU32::new(1);

    fn swapped_drive(_: char) -> Option<u32> {
        Some(SERIAL.load(Ordering::Acquire))
    }

    fn unknown_drive(_: char) -> Option<u32> {
        None
    }

    #[test]
    fn another_drive_behind_the_same_letter_is_a_first_reading() {
        let reading = Reading::with_serial(swapped_drive);
        reading.start_with('E', Next::First, |_, _, _| Ok(drive(&[(40, 10)])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        SERIAL.store(2, Ordering::Release); // Another USB stick.
        reading.start_with('E', Next::Again, |_, _, _| Ok(drive(&[(40, 10)])));
        assert_eq!(wait_until(&reading, is_over), State::Ready);
        let answer = reading.with_session(|session| session.ask(r#"{"ask":"compare"}"#));
        assert_eq!(answer.unwrap(), NOTHING_TO_COMPARE);
        let about = reading.with_session(|session| session.ask(r#"{"ask":"drive"}"#));
        assert!(about.unwrap().contains(r#""since":null"#));

        // If Windows doesn't know the serial number, it can't be the same drive.
        let reading = Reading::with_serial(unknown_drive);
        let answer = read_twice(
            &reading,
            drive(&[(40, 10)]),
            Next::Again,
            drive(&[(40, 10)]),
        );
        assert_eq!(answer, NOTHING_TO_COMPARE);
    }
}
