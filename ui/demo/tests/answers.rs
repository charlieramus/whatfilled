//! The answers for the made-up disk. `demo.test.mjs` asks the WebAssembly the same questions, and
//! both must give what is in `answers.json`.
//!
//! After a change to the disk: `WRITE_ANSWERS=1 cargo test -p whatfilled-demo`, and look at what
//! changed.

use serde_json::Value;
use whatfilled_demo::Demo;

/// Also in `demo.test.mjs`.
const NOW: f64 = 1_781_600_000_000.0;

#[test]
fn the_same_answers_as_in_the_browser() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
    let read = |name| std::fs::read_to_string(format!("{folder}/{name}.json")).unwrap();
    let questions: Vec<Value> = serde_json::from_str(&read("questions")).unwrap();

    let mut demo = Demo::new(NOW).unwrap();
    let answers: Vec<String> = questions
        .iter()
        .map(|question| demo.ask(&question.to_string()))
        .collect();
    let answers = format!("[\n{}\n]\n", answers.join(",\n"));
    if std::env::var_os("WRITE_ANSWERS").is_some() {
        std::fs::write(format!("{folder}/answers.json"), &answers).unwrap();
    }
    assert_eq!(answers, read("answers").replace("\r\n", "\n"));
}

#[test]
fn any_time_gives_a_disk() {
    for now in [0.0, -1e300, 1e300, f64::NAN, f64::INFINITY, NOW] {
        let mut demo = Demo::new(now).unwrap();
        let answer = demo.ask(r#"{"ask":"drive"}"#);
        assert!(answer.contains(r#""unreadable":0"#), "{answer}");
    }
}
