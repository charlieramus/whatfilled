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
    // `{"again": now}` reads the disk again, as the page would ask the demo.
    let answers: Vec<String> = questions
        .iter()
        .map(|question| match question["again"].as_f64() {
            Some(now) => format!("{:?}", demo.again(now).map_err(|_| ()).is_ok()),
            None => demo.ask(&question.to_string()),
        })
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

#[test]
fn reading_again_compares_with_the_first_reading() {
    let mut demo = Demo::new(NOW).unwrap();
    assert!(
        demo.ask(r#"{"ask":"compare"}"#)
            .contains("no first reading")
    );
    demo.again(NOW + 60_000.0).unwrap();
    let compared: Value = serde_json::from_str(&demo.ask(r#"{"ask":"compare"}"#)).unwrap();
    let compared = &compared["ok"];
    assert_eq!(compared["since"], NOW as i64);
    assert_eq!(compared["new"]["total"]["files"], 8);
    assert_eq!(compared["gone"]["total"]["files"], 26);
    // All but one take 1 MB or more, and have a name.
    assert_eq!(compared["gone"]["files"].as_array().unwrap().len(), 25);
    assert_eq!(compared["gone"]["other_files"]["files"], 1);
    assert_eq!(compared["shrank"]["total"]["files"], 1);
    // How full it is fits the files, before and after.
    let [before, now] = [&compared["space"][0]["free"], &compared["space"][1]["free"]];
    let [before, now] = [before, now].map(|free| free.as_i64().unwrap());
    let total = |part: &str| compared[part]["total"]["bytes"].as_i64().unwrap();
    let changed = total("new") + total("grew") - total("shrank") - total("gone");
    assert_eq!(before - now, changed);
}

#[test]
fn the_ages_of_every_block_are_all_of_it() {
    let mut demo = Demo::new(NOW).unwrap();
    let mut ask = |question: &str| -> Value {
        let answer: Value = serde_json::from_str(&demo.ask(question)).unwrap();
        answer["ok"].clone()
    };
    let map = r#"{"ask":"map","folder":"drive","width":1200,"height":456,"title":20,"edge":3}"#;
    let map = ask(map);
    let ages = ask(r#"{"ask":"age","map":1}"#);
    let sum = |steps: &Value| -> u64 {
        let steps = steps.as_array().unwrap().iter();
        steps.map(|bytes| bytes.as_u64().unwrap()).sum()
    };
    let blocks = map["blocks"].as_array().unwrap();
    assert!(blocks.len() > 500);
    assert_eq!(ages["blocks"].as_array().unwrap().len(), blocks.len());
    for (at, block) in blocks.iter().enumerate() {
        assert_eq!(sum(&ages["blocks"][at]), block["bytes"], "block {at}");
    }
    for (at, step) in ages["steps"].as_array().unwrap().iter().enumerate() {
        assert_eq!(step["bytes"], ages["blocks"][0][at]);
    }
}
