//! Measures the question `lists`, as the page asks it, for a made-up drive with 2 million files and
//! folders. From the folder `ui`:
//!
//!     cargo run --release -p whatfilled-bridge --example speed

#[path = "../../../crates/view/examples/drive/mod.rs"]
mod drive;

use std::time::Instant;

use drive::{DAY, DAYS, drive};
use whatfilled_bridge::{Session, from_milliseconds};

fn main() {
    // From 1601 to 1970 in days, because the page counts from 1970.
    let to_1970 = from_milliseconds(0) / DAY;
    let mut session = Session::new(drive(), 'C', DAYS * DAY, None);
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
}
