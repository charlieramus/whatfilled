//! Questions as the page asks them, and others.

use serde_json::{Value, json};
use whatfilled_arrivals::LARGE;
use whatfilled_bridge::{Session, from_milliseconds};
use whatfilled_ntfs::{Entry, Error, FileReference, Listing, Name};

/// 2026-12-19, noon, in milliseconds.
const NOW: i64 = 1_797_681_600_000;
const DAY: i64 = 86_400_000;

/// The top folder, a folder in it, and files in that: name, arrived, modified and size.
fn session(files: &[(&str, i64, i64, u64)]) -> Session {
    session_in(files, 1)
}

/// The same, with the files in the top folder (0) or in the other one (1).
fn session_in(files: &[(&str, i64, i64, u64)], folder: usize) -> Session {
    session_without(files, folder, Vec::new())
}

/// The same, with records that could not be read.
fn session_without(
    files: &[(&str, i64, i64, u64)],
    folder: usize,
    unreadable: Vec<(u64, Error)>,
) -> Session {
    let entry = |record, text: &str, parent, created, modified, on_disk| Entry {
        reference: FileReference {
            record,
            sequence: 1,
        },
        is_directory: record < 101,
        created: from_milliseconds(created),
        modified: from_milliseconds(modified),
        names: [Name {
            text: text.into(),
            created: from_milliseconds(created),
            parent,
        }]
        .into(),
        size: on_disk,
        on_disk,
        alternate_streams: Box::default(),
    };
    let mut entries = vec![
        entry(5, ".", None, 0, 0, 0),
        entry(100, "folder", Some(0), NOW - 9 * DAY, NOW, 0),
    ];
    for (at, &(name, created, modified, size)) in files.iter().enumerate() {
        entries.push(entry(
            101 + at as u64,
            name,
            Some(folder),
            created,
            modified,
            size,
        ));
    }
    let listing = Listing {
        entries,
        unreadable,
    };
    Session::new(listing, 'C', from_milliseconds(NOW))
}

fn ask(session: &mut Session, question: Value) -> Value {
    let answer = session.ask(&question.to_string());
    serde_json::from_str(&answer).expect("it is always JSON")
}

fn map(folder: Value) -> Value {
    json!({"ask": "map", "folder": folder, "width": 600, "height": 400, "title": 0, "edge": 0})
}

#[test]
fn a_whole_conversation() {
    let mut session = session(&[
        ("new", NOW - DAY, NOW - DAY, 3 * LARGE),
        ("grown", NOW - 20 * DAY, NOW - DAY, LARGE),
        ("tomorrow", NOW + DAY, NOW + DAY, 5),
    ]);
    let total = 4 * LARGE + 5;
    let drive = ask(&mut session, json!({"ask": "drive"}));
    let expected = json!({"letter": "C", "now": NOW, "total": {"files": 3, "bytes": total},
        "first": NOW - 20 * DAY, "unreadable": 0});
    assert_eq!(drive, json!({"ok": expected}));

    let answer = ask(&mut session, map(json!("drive")));
    let blocks = answer["ok"]["blocks"].as_array().unwrap();
    assert_eq!(blocks[0]["item"], "drive");
    assert_eq!(blocks[1]["name"], "folder");
    assert_eq!(blocks[1]["item"], 1);
    assert_eq!(blocks[2]["rect"], json!([0.0, 0.0, 450.0, 400.0]));
    assert_eq!(blocks[2]["is_folder"], false);
    assert_eq!(blocks.len(), 5);
    assert_eq!(blocks[4]["item"], 4); // Too small to see, but it is the only one.

    let week = json!({"ask": "light", "map": 1, "from": NOW - 7 * DAY});
    let light = &ask(&mut session, week)["ok"];
    assert_eq!(
        light["arrived"],
        json!([3 * LARGE, 3 * LARGE, 3 * LARGE, 0, 0])
    );
    assert_eq!(light["may_have_grown"], json!([0, 1, 3]));
    assert_eq!(light["total"], json!({"files": 1, "bytes": 3 * LARGE}));

    let lists = json!({"ask": "lists", "from": NOW - 7 * DAY});
    let lists = &ask(&mut session, lists)["ok"];
    assert_eq!(lists["arrived"]["places"][0]["path"], r"folder\new");
    assert_eq!(lists["arrived"]["in_future"]["files"], 1);
    assert_eq!(lists["may_have_grown"]["files"][0]["path"], r"folder\grown");
    assert_eq!(lists["may_have_grown"]["files"][0]["modified"], NOW - DAY);

    let details = &ask(&mut session, json!({"ask": "details", "item": 3}))["ok"];
    assert_eq!(details["paths"], json!([r"folder\grown"]));
    assert_eq!(details["arrived"], NOW - 20 * DAY);
}

#[test]
fn well_known_files_have_a_label() {
    // These are in the top folder, beside the one that all others are in.
    let files = [
        ("hiberfil.sys", NOW - DAY, NOW, 5 * LARGE),
        ("pagefile.sys", NOW - 20 * DAY, NOW, LARGE),
        ("other", NOW - DAY, NOW, LARGE),
        ("grown", NOW - 20 * DAY, NOW, LARGE),
    ];
    let mut session = session_in(&files, 0);
    let lists = json!({"ask": "lists", "from": NOW - 7 * DAY});
    let lists = &ask(&mut session, lists)["ok"];
    let places = &lists["arrived"]["places"];
    assert_eq!(places[0]["path"], "hiberfil.sys");
    assert_eq!(places[0]["label"], "Windows hibernation file");
    let files = &lists["may_have_grown"]["files"];
    assert_eq!(files[0]["path"], "pagefile.sys");
    let label = "Windows page file, used as extra memory";
    assert_eq!(files[0]["label"], label);
    let mut details = |item: usize| {
        let question = json!({"ask": "details", "item": item});
        ask(&mut session, question)["ok"].clone()
    };
    assert_eq!(details(3)["label"], label);
    // Left out where there is none.
    for without in [&places[1], &files[1], &details(4), &details(0)] {
        assert!(without.is_object() && without.get("label").is_none());
    }
}

/// The page makes its text from this answer, and the command makes the same text from the files.
#[test]
fn the_answer_that_the_text_is_made_from() {
    let shared = include_str!("../../../crates/cli/tests/report.txt").replace("\r\n", "\n");
    let (_, files) = shared.split_once("bytes]\n").unwrap();
    let (files, rest) = files.split_once("\n[answer]\n").unwrap();
    let (expected, _) = rest.split_once("\n[text]\n").unwrap();
    let day = |day: i64| NOW + (day - 19) * DAY;
    let files: Vec<_> = files
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(" | ").collect();
            let date = |at: usize| day(parts[at].parse().unwrap());
            (parts[0], date(1), date(2), parts[3].parse().unwrap())
        })
        .collect();
    let mut session = session_without(&files, 0, vec![(7, Error::BadRecord("damaged"))]);
    let mut answer = ask(&mut session, json!({"ask": "lists", "from": day(5)}))["ok"].take();

    // The file has days instead of dates, because the date of a local noon depends on the zone.
    let to_day = |date: &mut Value| *date = ((date.as_i64().unwrap() - NOW) / DAY + 19).into();
    for place in answer["arrived"]["places"].as_array_mut().unwrap() {
        let mostly = place["mostly"].as_array_mut().unwrap();
        mostly.iter_mut().for_each(to_day);
    }
    for file in answer["may_have_grown"]["files"].as_array_mut().unwrap() {
        to_day(&mut file["modified"]);
    }
    let expected: Value = serde_json::from_str(expected).unwrap();
    assert_eq!(answer, expected, "{answer:#}");
}

#[test]
fn the_end_of_a_period_is_not_in_it() {
    let mut session = session(&[("a", NOW - 2 * DAY, 0, 1), ("b", NOW - DAY, 0, 2)]);
    let mut bytes = |from: i64, until: Option<i64>| {
        let question = json!({"ask": "lists", "from": from, "until": until});
        ask(&mut session, question)["ok"]["arrived"]["total"]["bytes"].clone()
    };
    assert_eq!(bytes(NOW - 2 * DAY, Some(NOW - DAY)), 1);
    assert_eq!(bytes(NOW - DAY, Some(NOW)), 2);
    assert_eq!(bytes(NOW - 2 * DAY, None), 3);
    assert_eq!(bytes(NOW, Some(NOW - 5 * DAY)), 0);
    assert_eq!(bytes(i64::MIN, Some(i64::MAX)), 3);
    assert_eq!(bytes(i64::MAX, Some(i64::MIN)), 0);

    let days = json!({"ask": "timeline", "days": [NOW - 2 * DAY, NOW - DAY]});
    let days = &ask(&mut session, days)["ok"]["days"];
    assert_eq!(
        days,
        &json!([{"files": 1, "bytes": 1}, {"files": 1, "bytes": 2}])
    );
}

#[test]
fn only_the_last_map_has_light() {
    let mut session = session(&[("a", NOW, NOW, 1)]);
    let light = |map: u32| json!({"ask": "light", "map": map, "from": 0});
    assert!(ask(&mut session, light(0))["error"].is_string());
    assert_eq!(ask(&mut session, map(json!("drive")))["ok"]["map"], 1);
    assert_eq!(ask(&mut session, map(json!(1)))["ok"]["map"], 2);
    assert!(ask(&mut session, light(1))["error"].is_string());
    assert!(ask(&mut session, light(2))["ok"].is_object());
    // One that can't be made does not take away the last.
    assert!(ask(&mut session, map(json!(2)))["error"].is_string());
    assert!(ask(&mut session, light(2))["ok"].is_object());
}

#[test]
fn questions_that_make_no_sense_get_an_error() {
    let mut session = session(&[("a", NOW, NOW, 1)]);
    let long = format!(r#"{{"ask":"timeline","days":[{}0]}}"#, "0,".repeat(600_000));
    let many = format!(r#"{{"ask":"timeline","days":[{}0]}}"#, "0,".repeat(50_000));
    let deep = "[".repeat(100_000);
    for question in [
        "",
        "null",
        "{}",
        "[]",
        r#""drive""#,
        r#"{"ask":"delete","item":1}"#,
        r#"{"ask":"drive","more":1}"#,
        r#"{"ask":"details"}"#,
        r#"{"ask":"details","item":-1}"#,
        r#"{"ask":"details","item":1.5}"#,
        r#"{"ask":"details","item":99}"#,
        r#"{"ask":"details","item":18446744073709551615}"#,
        r#"{"ask":"details","item":"C:\\Windows"}"#,
        r#"{"ask":"lists","from":"yesterday"}"#,
        r#"{"ask":"lists","from":1e400}"#,
        r#"{"ask":"light","map":1,"from":0}"#,
        r#"{"ask":"map","folder":"drive","width":null,"height":1,"title":0,"edge":0}"#,
        &long,
        &many,
        &deep,
    ] {
        let answer: Value = serde_json::from_str(&session.ask(question)).unwrap();
        let short: String = question.chars().take(80).collect();
        assert!(answer["error"].is_string(), "{short}: {answer}");
    }
}

#[test]
fn names_stay_as_they_are() {
    let name = "<img src=x onerror=alert(1)>\"\n\u{202E}\u{0}\u{FFFF}";
    let mut session = session(&[(name, NOW, NOW, 1)]);
    let answer = ask(&mut session, map(json!(1)));
    assert_eq!(answer["ok"]["blocks"][1]["name"], name);
    let details = ask(&mut session, json!({"ask": "details", "item": 2}));
    assert_eq!(details["ok"]["paths"][0], format!("folder\\{name}"));
}

#[test]
fn explorer_only_gets_paths_that_windows_takes_as_they_are() {
    let path = |name| session(&[(name, NOW, NOW, 1)]).path_for_explorer(2);
    for name in [
        "a.txt",
        ".hidden",
        "two  spaces",
        "日本語 📁",
        "& calc",
        "%TEMP%",
        "-x,y",
    ] {
        assert_eq!(path(name), Some(format!(r"C:\folder\{name}")));
    }
    for name in [
        "",
        ".",
        "..",
        "a.",
        "a ",
        r"..\..\Windows",
        "a/b",
        "a:b",
        "::{20D04FE0}",
        "a*",
        "a?",
        "a\"b",
        "<a",
        "a|b",
        "a\0b",
        "a\nb",
    ] {
        assert_eq!(path(name), None, "{name}");
    }
    let one = session(&[("a", NOW, NOW, 1)]);
    assert_eq!(one.path_for_explorer(0).unwrap(), r"C:\");
    assert_eq!(one.path_for_explorer(1).unwrap(), r"C:\folder");
    assert_eq!(one.path_for_explorer(3), None);
    assert_eq!(one.path_for_explorer(usize::MAX), None);
}
