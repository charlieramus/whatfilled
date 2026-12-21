//! Measures the questions `lists`, `age` and `downloaded`, as the page asks them, and reading again, for a made-up drive with
//! 2 million files and folders. From the folder `ui`:
//!
//!     cargo run --release -p whatfilled-bridge --example speed

#[path = "../../../crates/view/examples/drive/mod.rs"]
mod drive;

use std::time::Instant;

use drive::{DAY, DAYS, drive};
use whatfilled_bridge::{Session, from_milliseconds};
use whatfilled_ntfs::AlternateStream;

fn main() {
    // From 1601 to 1970 in days, because the page counts from 1970.
    let to_1970 = from_milliseconds(0) / DAY;
    let mut listing = drive();
    // One file in 10 is marked as downloaded.
    for entry in listing.entries.iter_mut().step_by(10) {
        let (name, size) = ("Zone.Identifier".into(), 26);
        entry.alternate_streams = [AlternateStream {
            name,
            size,
            on_disk: 0,
        }]
        .into();
    }
    let mut session = Session::new(listing, 'C', DAYS * DAY, None, None);
    for days in [1, 7, 30, 90, DAYS] {
        let from = (DAYS - days) as i64 - to_1970 as i64;
        let question = format!(r#"{{"ask":"lists","from":{}}}"#, from * 86_400_000);
        let mut times: Vec<f64> = Vec::new();
        let mut length = 0;
        for _ in 0..9 {
            let start = Instant::now();
            length = session.ask(&question).len();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        let (median, longest) = (times[4], times[8]);
        println!("{days} days: median {median:.0} ms, longest {longest:.0} ms, {length} bytes");
    }

    // How old everything is, with a map in the size of the window.
    let map = r#"{"ask":"map","folder":"drive","width":1200,"height":456,"title":20,"edge":3}"#;
    let blocks = session.ask(map).matches(r#""rect""#).count();
    for ask in ["age", "downloaded"] {
        let question = format!(r#"{{"ask":"{ask}","map":1}}"#);
        let mut times: Vec<f64> = Vec::new();
        let mut length = 0;
        for _ in 0..9 {
            let start = Instant::now();
            length = session.ask(&question).len();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        let (median, longest) = (times[4], times[8]);
        println!(
            "{ask}, {blocks} blocks: median {median:.1} ms, longest {longest:.1} ms, {length} bytes"
        );
    }

    // Reading again: the first reading is kept small, and compared with a second one in which some
    // files grew, and some records were used again.
    let start = Instant::now();
    let earlier = session.keep();
    let keep = start.elapsed().as_secs_f64() * 1000.0;
    let memory = earlier.memory();
    drop(session);
    let mut second = drive();
    for (at, entry) in second.entries.iter_mut().enumerate() {
        if entry.is_directory {
            continue;
        }
        if at % 1000 == 1 {
            entry.on_disk += 1 << 20;
        }
        if at % 997 == 1 {
            entry.reference.sequence += 1;
        }
    }
    let without = drive();
    let start = Instant::now();
    drop(Session::new(without, 'C', DAYS * DAY, None, None));
    let first = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut session = Session::new(second, 'C', DAYS * DAY, None, Some(earlier));
    let again = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let length = session.ask(r#"{"ask":"compare"}"#).len();
    let answer = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "kept in {keep:.0} ms, {:.1} MB; a session in {first:.0} ms, with the comparison in \
         {again:.0} ms; the answer in {answer:.0} ms, {length} bytes",
        memory as f64 / 1e6
    );
}
