//! Questions as the page asks them, and others.

use serde_json::{Value, json};
use whatfilled_arrivals::{LARGE, NAMED};
use whatfilled_bridge::{Session, Space, from_milliseconds};
use whatfilled_ntfs::{AlternateStream, Entry, Error, FileReference, Listing, Name};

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
    Session::new(listing, 'C', from_milliseconds(NOW), None, None)
}

/// A file or folder: records below 101 are folders.
fn entry(
    record: u64,
    text: &str,
    parent: Option<usize>,
    created: i64,
    modified: i64,
    on_disk: u64,
) -> Entry {
    Entry {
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
    }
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
    let expected = json!({"letter": "C", "now": NOW, "space": null,
        "total": {"files": 3, "bytes": total}, "first": NOW - 20 * DAY, "unreadable": 0,
        "since": null});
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
    assert_eq!(lists["arrived"]["places"][0]["item"], 2);
    assert_eq!(lists["arrived"]["in_future"]["files"], 1);
    assert_eq!(lists["may_have_grown"]["files"][0]["path"], r"folder\grown");
    assert_eq!(lists["may_have_grown"]["files"][0]["modified"], NOW - DAY);

    let details = &ask(&mut session, json!({"ask": "details", "item": 3}))["ok"];
    assert_eq!(details["paths"], json!([r"folder\grown"]));
    assert_eq!(details["arrived"], NOW - 20 * DAY);
    let folders = json!([{"item": "drive"}, {"item": 1, "name": "folder"}]);
    assert_eq!(details["folders"], folders);
}

#[test]
fn a_chain_has_all_its_names() {
    let folder = |record, name, parent| entry(record, name, Some(parent), NOW, NOW, 0);
    let entries = vec![
        entry(5, ".", None, 0, 0, 0),
        folder(50, "AppData", 0),
        folder(51, "Local", 1),
        folder(52, "<b>Google", 2),
        entry(200, "one", Some(3), NOW, NOW, 30),
        entry(201, "two", Some(3), NOW, NOW, 20),
        entry(202, "beside", Some(0), NOW, NOW, 10),
    ];
    let listing = Listing {
        entries,
        unreadable: Vec::new(),
    };
    let mut session = Session::new(listing, 'C', from_milliseconds(NOW), None, None);
    let mut question = map(json!("drive"));
    question["title"] = json!(20);
    question["edge"] = json!(3);
    let answer = ask(&mut session, question.clone());
    let blocks = answer["ok"]["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 5);
    let chain = &blocks[1];
    assert_eq!(chain["item"], 3);
    assert_eq!(chain["name"], "<b>Google");
    assert_eq!(chain["chain"], json!(["AppData", "Local"]));
    assert_eq!(
        (&chain["edge"], &chain["title"]),
        (&json!(3.0), &json!(20.0))
    );
    // Only a folder has a height for its name, and only a chain has more than one.
    for block in &blocks[2..] {
        assert!(block.get("chain").is_none() && block.get("title").is_none());
    }
    // Where there is no room for a name, there are none.
    question["width"] = json!(20);
    let answer = ask(&mut session, question);
    let chain = &answer["ok"]["blocks"][1];
    assert!(chain.get("chain").is_none() && chain.get("name").is_none());

    // The way there says which folders nobody has to stop at on the way back.
    let details = &ask(&mut session, json!({"ask": "details", "item": 4}))["ok"];
    let folders = json!([{"item": "drive"}, {"item": 1, "name": "AppData", "leads_on": true},
        {"item": 2, "name": "Local", "leads_on": true}, {"item": 3, "name": "<b>Google"}]);
    assert_eq!(details["folders"], folders);
}

#[test]
fn how_full_the_drive_is_comes_from_outside() {
    // A full drive, an empty one, and one whose files have nothing to do with it.
    for (free, total) in [(0, 500), (500, 500), (3, 4)] {
        let listing = Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        };
        let space = Some(Space { free, total });
        let mut session = Session::new(listing, 'C', from_milliseconds(NOW), space, None);
        let drive = ask(&mut session, json!({"ask": "drive"}));
        assert_eq!(drive["ok"]["space"], json!({"free": free, "total": total}));
        assert_eq!(drive["ok"]["total"], json!({"files": 0, "bytes": 0}));
    }
}

/// Every kind of place, and what a click on it shows.
#[test]
fn every_place_leads_somewhere() {
    let entry = |record, is_directory, text: &str, parent, on_disk| Entry {
        reference: FileReference {
            record,
            sequence: 1,
        },
        is_directory,
        created: from_milliseconds(NOW - DAY),
        modified: from_milliseconds(NOW - DAY),
        names: [Name {
            text: text.into(),
            created: from_milliseconds(NOW - DAY),
            parent,
        }]
        .into(),
        size: on_disk,
        on_disk,
        alternate_streams: Box::default(),
    };
    let mut entries = vec![
        entry(5, true, ".", None, 0),
        entry(6, false, "$Bitmap", Some(0), 3),
        entry(100, true, "folder", Some(0), 0),
        entry(101, true, "large", Some(2), 0),
        entry(102, false, "film", Some(3), 10 * LARGE),
        entry(103, false, "beside", Some(2), LARGE),
        entry(104, false, "on top", Some(0), 2 * LARGE),
        entry(105, false, "lost", None, 5),
        entry(106, true, "second", Some(0), 0),
    ];
    // In the second folder too, but the first name decides.
    let second = Name {
        text: "other name".into(),
        created: 0,
        parent: Some(8),
    };
    entries[4].names = [entries[4].names[0].clone(), second].into();
    let listing = Listing {
        entries,
        unreadable: Vec::new(),
    };
    let mut session = Session::new(listing, 'C', from_milliseconds(NOW), None, None);
    let lists = ask(&mut session, json!({"ask": "lists", "from": NOW - 2 * DAY}));
    let places = lists["ok"]["arrived"]["places"].as_array().unwrap();
    let found: Vec<_> = places
        .iter()
        .map(|place| json!([place["kind"], place["path"], place["item"]]))
        .collect();
    let expected = [
        json!(["in", r"folder\large\film", 4]),
        json!(["in", "on top", 6]),
        json!(["elsewhere", "folder", 2]),
        json!(["unknown", "", "unknown"]),
        json!(["ntfs", "", "ntfs"]),
    ];
    assert_eq!(found, expected);
    // The one with two names is there once, under the first.
    let files = lists["ok"]["arrived"]["files"].as_array().unwrap();
    let items: Vec<_> = files.iter().map(|file| file["item"].clone()).collect();
    assert_eq!(items, [4, 6, 5, 7, 1]);
    assert_eq!(files[0]["path"], r"folder\large\film");
    assert_eq!(lists["ok"]["arrived"]["total"]["files"], 5);

    let mut folders = |item: Value| {
        let details = ask(&mut session, json!({"ask": "details", "item": item}))["ok"].take();
        let folders = details["folders"].as_array().unwrap().iter();
        let last = folders.clone().next_back().unwrap()["item"].clone();
        let answer = ask(&mut session, map(last));
        let blocks = answer["ok"]["blocks"].as_array().unwrap();
        // Everything has a block of its own in the last folder here.
        let mut inside = blocks.iter().filter(|block| block["inside"] == 0);
        assert!(inside.any(|block| block["item"] == item), "{item}");
        folders.map(|step| step["item"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(folders(json!(4)), [json!("drive"), json!(2), json!(3)]);
    assert_eq!(folders(json!(6)), [json!("drive")]);
    assert_eq!(folders(json!(2)), [json!("drive")]);
    assert_eq!(folders(json!(7)), [json!("drive"), json!("unknown")]);
    assert_eq!(folders(json!(1)), [json!("drive"), json!("ntfs")]);
}

/// The folders and the files are two views of one total.
#[test]
fn the_largest_files_that_arrived() {
    // From small to large, and some that did not arrive in the period.
    let names: Vec<_> = (0..150).map(|at| format!("file {at}")).collect();
    let mut files: Vec<_> = (0..150)
        .map(|at| (&*names[at as usize], NOW - DAY, NOW - 9 * DAY, at * 10))
        .collect();
    files.push(("before", NOW - 20 * DAY, NOW, LARGE));
    files.push(("tomorrow", NOW + DAY, NOW, LARGE));
    let mut session = session(&files);
    let mut arrived = |from: i64, until: Option<i64>| {
        let question = json!({"ask": "lists", "from": from, "until": until});
        ask(&mut session, question)["ok"]["arrived"].take()
    };
    let sums = |answer: &Value, list: &str, others: &str| {
        let shown = answer[list].as_array().unwrap().iter();
        let shown: u64 = shown.map(|one| one["bytes"].as_u64().unwrap()).sum();
        shown + answer[others]["bytes"].as_u64().unwrap()
    };
    let week = arrived(NOW - 7 * DAY, None);
    let largest = week["files"].as_array().unwrap();
    assert_eq!(largest.len(), 100);
    let expected =
        json!({"item": 151, "path": r"folder\file 149", "bytes": 1490, "arrived": NOW - DAY});
    assert_eq!(largest[0], expected);
    let order = largest.iter().map(|file| file["bytes"].as_u64().unwrap());
    assert!(order.eq((50..150).rev().map(|at| at * 10)));
    let rest = (0..50).map(|at| at * 10).sum::<u64>();
    assert_eq!(week["other_files"], json!({"files": 50, "bytes": rest}));
    assert_eq!(week["total"]["files"], 150);
    for view in [("files", "other_files"), ("places", "others")] {
        assert_eq!(week["total"]["bytes"], sums(&week, view.0, view.1));
    }

    // Nothing, and only one.
    let nothing = arrived(NOW - 5 * DAY, Some(NOW - 4 * DAY));
    assert_eq!(nothing["files"], json!([]));
    assert_eq!(nothing["other_files"], json!({"files": 0, "bytes": 0}));
    let one = arrived(NOW - 21 * DAY, Some(NOW - 19 * DAY));
    assert_eq!(one["files"].as_array().unwrap().len(), 1);
    assert_eq!(one["files"][0]["path"], r"folder\before");
    assert_eq!(one["other_files"], json!({"files": 0, "bytes": 0}));
}

#[test]
fn what_kind_of_files_arrived() {
    let mut session = session(&[
        ("a.mp4", NOW - DAY, NOW - DAY, 10),
        ("b.MKV", NOW - DAY, NOW - DAY, 20),
        ("c.jpg", NOW - DAY, NOW - DAY, 40),
        ("d.pdf", NOW - DAY, NOW - DAY, 0),
        ("unclear", NOW - DAY, NOW - DAY, 500),
        ("old.zip", NOW - 20 * DAY, NOW - DAY, LARGE),
        ("tomorrow.iso", NOW + DAY, NOW + DAY, 5),
        ("long ago.txt", NOW - 90 * DAY, NOW - 90 * DAY, 7),
    ]);
    let mut kinds = |from: i64, until: Option<i64>| {
        let question = json!({"ask": "lists", "from": from, "until": until});
        let arrived = ask(&mut session, question)["ok"]["arrived"].take();
        let kinds = arrived["kinds"].as_array().unwrap().clone();
        // Always the same total as everything else that arrived.
        for part in ["files", "bytes"] {
            let sum: u64 = kinds.iter().map(|kind| kind[part].as_u64().unwrap()).sum();
            assert_eq!(arrived["total"][part], sum);
        }
        kinds
    };
    let kind = |kind, files, bytes| json!({"kind": kind, "files": files, "bytes": bytes});
    let week = [
        kind("Pictures", 1, 40),
        kind("Videos", 2, 30),
        kind("Documents", 1, 0),
        kind("Other", 1, 500), // The largest, but always last.
    ];
    assert_eq!(kinds(NOW - 7 * DAY, None), week);
    let month = kinds(NOW - 30 * DAY, None);
    assert_eq!(month[0], kind("Archives and disk images", 1, LARGE));
    assert_eq!(month[1..], week);
    // Only what is not clear, and nothing at all.
    assert_eq!(
        kinds(NOW - 100 * DAY, Some(NOW - 80 * DAY)),
        [kind("Other", 1, 7)]
    );
    assert!(kinds(NOW - 9 * DAY, Some(NOW - 8 * DAY)).is_empty());
}

#[test]
fn one_kind_is_a_part_of_the_light() {
    let mut session = session(&[
        ("a.mp4", NOW - DAY, NOW - DAY, 3 * LARGE),
        ("b.jpg", NOW - DAY, NOW - DAY, LARGE),
        ("old.mp4", NOW - 20 * DAY, NOW - DAY, LARGE),
    ]);
    ask(&mut session, map(json!("drive")));
    let mut light = |days: i64, kind: Value| {
        let from = NOW - days * DAY;
        let question = json!({"ask": "light", "map": 1, "from": from, "kind": kind});
        ask(&mut session, question)
    };
    for days in [7, 30] {
        let all = light(days, Value::Null);
        assert!(all["ok"]["total"].is_object() && all["ok"].get("of_kind").is_none());
        for kind in ["Videos", "Pictures", "Documents"] {
            let mut with = light(days, json!(kind));
            let of_kind = with["ok"].as_object_mut().unwrap().remove("of_kind");
            // Everything else stays about all files.
            assert_eq!(with, all);
            let bytes = match (kind, days) {
                ("Videos", 7) => 3 * LARGE,
                ("Videos", _) => 4 * LARGE,
                ("Pictures", _) => LARGE,
                _ => 0,
            };
            let of_kind = of_kind.unwrap();
            assert_eq!(of_kind["total"]["bytes"], bytes);
            assert_eq!(of_kind["arrived"][0], bytes);
            let blocks = of_kind["arrived"].as_array().unwrap().len();
            assert_eq!(blocks, all["ok"]["arrived"].as_array().unwrap().len());
        }
    }
    assert_eq!(
        light(7, json!("videos")),
        json!({"error": "There is no such kind."})
    );
    let mut kind = |item: usize| {
        let details = ask(&mut session, json!({"ask": "details", "item": item}));
        details["ok"].get("kind").cloned()
    };
    assert_eq!(kind(2), Some(json!("Videos")));
    assert_eq!(kind(1), None);
}

#[test]
fn a_file_without_a_block_has_light_too() {
    let mut session = session(&[
        ("large", NOW - 20 * DAY, NOW - 20 * DAY, 100_000 * LARGE),
        ("grown", NOW - 20 * DAY, NOW - DAY, LARGE),
        ("new", NOW - DAY, NOW - DAY, 10),
        ("empty", NOW - DAY, NOW - DAY, 0),
        ("tomorrow", NOW + DAY, NOW + DAY, 10),
    ]);
    let answer = ask(&mut session, map(json!(1)));
    let items = answer["ok"]["blocks"].as_array().unwrap().iter();
    let items: Vec<_> = items.map(|block| block["item"].clone()).collect();
    assert_eq!(items, [json!(1), json!(2), Value::Null]);

    let mut light = |file: Value, from: i64| {
        let question = json!({"ask": "light", "map": 1, "from": from, "file": file});
        ask(&mut session, question)
    };
    let expected = |files: u64, bytes: u64, may_have_grown: bool| json!({"arrived": {"files": files, "bytes": bytes}, "may_have_grown": may_have_grown});
    let week = NOW - 7 * DAY;
    assert_eq!(light(json!(3), week)["ok"]["file"], expected(0, 0, true));
    assert_eq!(light(json!(3), 0)["ok"]["file"], expected(1, LARGE, false));
    assert_eq!(light(json!(4), week)["ok"]["file"], expected(1, 10, false));
    assert_eq!(light(json!(5), week)["ok"]["file"], expected(1, 0, false));
    assert_eq!(light(json!(6), week)["ok"]["file"], expected(0, 0, false));
    // Only if it was asked for, and only for files that there are.
    assert!(light(Value::Null, week)["ok"].get("file").is_none());
    for none in [json!(0), json!(1), json!(7), json!("ntfs")] {
        assert!(light(none, week)["error"].is_string());
    }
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
    let largest = &lists["arrived"]["files"];
    assert_eq!(largest[0]["label"], "Windows hibernation file");
    assert!(largest[1].is_object() && largest[1].get("label").is_none());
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
    for file in answer["arrived"]["files"].as_array_mut().unwrap() {
        to_day(&mut file["arrived"]);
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

// ---- Reading again ------------------------------------------------------------------------

/// The top folder, a folder in it, and these files in that folder: record, name and size.
fn drive_with(files: &[(u64, &str, u64)]) -> Listing {
    let mut entries = vec![
        entry(5, ".", None, 0, 0, 0),
        entry(100, "folder", Some(0), NOW - 9 * DAY, NOW, 0),
    ];
    for &(record, name, size) in files {
        entries.push(entry(record, name, Some(1), NOW - DAY, NOW - DAY, size));
    }
    Listing {
        entries,
        unreadable: Vec::new(),
    }
}

#[test]
fn what_changed_since_the_first_reading() {
    let first = drive_with(&[
        (101, "same", 10),
        (102, "grows", 100),
        (103, "shrinks", 50),
        (104, "goes", 7),
    ]);
    let space = |free| Some(Space { free, total: 1000 });
    let first = Session::new(first, 'C', from_milliseconds(NOW), space(400), None);
    let earlier = first.keep();
    assert_eq!(earlier.memory(), 6 * 24);
    drop(first);

    let later = NOW + 3_600_000;
    let second = drive_with(&[
        (101, "same", 10),
        (102, "grows", 160),
        (103, "shrinks", 20),
        (105, "new", 30),
    ]);
    let mut session = Session::new(
        second,
        'C',
        from_milliseconds(later),
        space(330),
        Some(earlier),
    );
    assert_eq!(
        ask(&mut session, json!({"ask": "drive"}))["ok"]["since"],
        NOW
    );

    let compared = &ask(&mut session, json!({"ask": "compare"}))["ok"];
    assert_eq!(compared["since"], NOW);
    assert_eq!(
        compared["space"],
        json!([{"free": 400, "total": 1000}, {"free": 330, "total": 1000}])
    );
    let list = |path: &str, bytes: u64, size: u64| {
        json!({"total": {"files": 1, "bytes": bytes},
            "files": [{"item": 0, "path": path, "bytes": bytes, "size": size}],
            "others": {"files": 0, "bytes": 0}})
    };
    let at = |list: &Value| list["files"][0]["item"].as_u64().unwrap();
    let mut expected = list(r"folder\new", 30, 30);
    expected["files"][0]["item"] = json!(5);
    assert_eq!(compared["new"], expected);
    assert_eq!(at(&compared["grew"]), 3);
    assert_eq!(compared["grew"]["files"][0]["path"], r"folder\grows");
    assert_eq!(compared["grew"]["total"], json!({"files": 1, "bytes": 60}));
    assert_eq!(compared["grew"]["files"][0]["size"], 160);
    assert_eq!(
        compared["shrank"]["total"],
        json!({"files": 1, "bytes": 30})
    );
    assert_eq!(at(&compared["shrank"]), 4);
    let gone = json!({"total": {"files": 1, "bytes": 7},
        "files": [], "other_files": {"files": 1, "bytes": 7},
        "folders": [{"item": 1, "path": "folder", "files": 1, "bytes": 7}],
        "others": {"files": 0, "bytes": 0}});
    assert_eq!(compared["gone"], gone);
    assert_eq!(compared["unknown"], 0);
    assert!(compared.get("blocks").is_none());

    // What is new or grew, in each block of the map.
    let map = &ask(&mut session, map(json!("drive")))["ok"];
    let compared = &ask(&mut session, json!({"ask": "compare", "map": 1}))["ok"];
    let blocks = compared["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), map["blocks"].as_array().unwrap().len());
    assert_eq!(blocks[0], 90); // The drive: 30 new and 60 more.
    for (block, bytes) in map["blocks"].as_array().unwrap().iter().zip(blocks) {
        let expected = match block["item"].as_u64() {
            Some(1) => 90,
            Some(3) => 60,
            Some(5) => 30,
            Some(_) => 0,
            None => bytes.as_u64().unwrap(), // The drive.
        };
        assert_eq!(bytes, expected, "{block}");
    }
    let old_map = ask(&mut session, json!({"ask": "compare", "map": 7}));
    assert_eq!(old_map, json!({"error": "This is not the last map."}));
}

#[test]
fn large_gone_files_have_their_old_path() {
    let names: Vec<String> = (0..103).map(|number| format!("<b>{number}")).collect();
    let mut files: Vec<(u64, &str, u64)> = (200..)
        .zip(&names)
        .map(|(record, name)| (record, name.as_str(), NAMED + record))
        .collect();
    files.push((400, "small", NAMED - 1));
    let mut first = drive_with(&files);
    first
        .entries
        .push(entry(500, "hiberfil.sys", Some(0), NOW, NOW, 9 * NAMED));
    let time = from_milliseconds(NOW);
    let earlier = Session::new(first, 'C', time, None, None).keep();
    let mut session = Session::new(drive_with(&[]), 'C', time, None, Some(earlier));

    let gone = &ask(&mut session, json!({"ask": "compare"}))["ok"]["gone"];
    let list = gone["files"].as_array().unwrap();
    assert_eq!(list.len(), 100);
    // The largest first. There is no item, because nothing can be asked about it, only its folder.
    let label = "Windows hibernation file";
    let largest =
        json!({"folder": "drive", "path": "hiberfil.sys", "label": label, "bytes": 9 * NAMED});
    assert_eq!(list[0], largest);
    assert_eq!(
        list[1],
        json!({"folder": 1, "path": r"folder\<b>102", "bytes": NAMED + 302})
    );
    // Four with a name, and the small one.
    let others = [200, 201, 202, 203].map(|more| NAMED + more);
    let bytes = others.iter().sum::<u64>() + NAMED - 1;
    assert_eq!(gone["other_files"], json!({"files": 5, "bytes": bytes}));
    assert_eq!(gone["total"]["files"], 105);
    // The folders are the same total again.
    assert_eq!(gone["folders"][0]["files"], 104);
    assert_eq!(gone["folders"][1]["files"], 1);
}

/// What is gone from each block of the map: all of it, each in the innermost block that is left.
#[test]
fn what_is_gone_marks_the_folder_it_was_in() {
    let at = |record, name, parent, bytes| entry(record, name, parent, NOW, NOW, bytes);
    let folders = [
        at(5, ".", None, 0),
        at(50, "Users", Some(0), 0),
        at(51, "alex", Some(1), 0),
        at(52, "Downloads", Some(2), 0),
        at(53, "emptied", Some(2), 0),
    ];
    let stays = [
        at(200, "stays", Some(3), 600),
        at(201, "stays too", Some(2), 400),
    ];
    let mut first = folders.to_vec();
    first.push(at(54, "gone too", Some(3), 0));
    first.extend(stays.clone());
    first.extend([
        at(300, "large", Some(3), 5 * NAMED),
        at(301, "small", Some(3), 1),
        at(302, "in a folder that is gone", Some(5), 20),
        at(303, "in a folder that is empty now", Some(4), 300),
        at(304, "on the way", Some(1), 4000),
        at(305, "on top", Some(0), 50_000),
    ]);
    let second = folders.into_iter().chain(stays).collect();
    let list = |entries| Listing {
        entries,
        unreadable: Vec::new(),
    };
    let time = from_milliseconds(NOW);
    let earlier = Session::new(list(first), 'C', time, None, None).keep();
    let mut session = Session::new(list(second), 'C', time, None, Some(earlier));

    let mut gone_on = |folder: Value| {
        let blocks = ask(&mut session, map(folder))["ok"].take();
        let number = &blocks["map"];
        let compared = ask(&mut session, json!({"ask": "compare", "map": number}))["ok"].take();
        let gone = compared["gone_blocks"].as_array().unwrap().clone();
        let blocks = blocks["blocks"].as_array().unwrap();
        assert_eq!(gone.len(), blocks.len());
        let found: Vec<(Value, u64)> = (blocks.iter().zip(&gone))
            .map(|(block, gone)| (block["item"].clone(), gone.as_u64().unwrap()))
            .filter(|(_, gone)| *gone > 0)
            .collect();
        (found, compared["gone"]["total"]["bytes"].as_u64().unwrap())
    };
    // "Users" leads to "alex" alone, so both are one block. "emptied" has none.
    let (found, total) = gone_on(json!("drive"));
    let downloads = 5 * NAMED + 21;
    assert_eq!(
        found,
        [
            (json!("drive"), 50_000),
            (json!(2), 4300),
            (json!(3), downloads)
        ]
    );
    assert_eq!(found.iter().map(|(_, gone)| gone).sum::<u64>(), total);
    // In a folder, only what was in it. The same for one in the middle of a chain.
    assert_eq!(gone_on(json!(3)).0, [(json!(3), downloads)]);
    let users = [(json!(1), 4000), (json!(2), 300), (json!(3), downloads)];
    assert_eq!(gone_on(json!(1)).0, users);

    // Without a map, there are no blocks. The top folder is the drive for the map.
    let compared = &ask(&mut session, json!({"ask": "compare"}))["ok"];
    assert!(compared.get("gone_blocks").is_none());
    let items = compared["gone"]["folders"].as_array().unwrap().iter();
    let items: Vec<_> = items.map(|folder| folder["item"].clone()).collect();
    assert_eq!(items, [json!(3), json!("drive"), json!(1), json!(4)]);
}

#[test]
fn nothing_changed_or_nothing_to_compare_with() {
    let files = [(101, "same", 10), (102, "also", 100)];
    let first = Session::new(drive_with(&files), 'C', from_milliseconds(NOW), None, None);
    let mut session = Session::new(
        drive_with(&files),
        'C',
        from_milliseconds(NOW),
        None,
        Some(first.keep()),
    );
    let compared = &ask(&mut session, json!({"ask": "compare"}))["ok"];
    for part in ["new", "grew", "shrank", "gone"] {
        assert_eq!(
            compared[part]["total"],
            json!({"files": 0, "bytes": 0}),
            "{part}"
        );
    }
    assert_eq!(compared["space"], json!([null, null]));

    let mut first = first;
    assert_eq!(
        ask(&mut first, json!({"ask": "drive"}))["ok"]["since"],
        Value::Null
    );
    let answer = ask(&mut first, json!({"ask": "compare"}));
    assert_eq!(
        answer,
        json!({"error": "There is no first reading to compare with."})
    );
}

#[test]
fn how_old_everything_is() {
    let mut session = session(&[
        ("installed yesterday", NOW - DAY, NOW - 1100 * DAY, 300),
        ("half a year", NOW - 183 * DAY, NOW - 900 * DAY, 40),
        ("old", NOW - 900 * DAY, NOW - 800 * DAY, 5000),
        ("tomorrow", NOW - 900 * DAY, NOW + DAY, 7),
    ]);
    ask(&mut session, map(json!("drive")));
    let answer = &ask(&mut session, json!({"ask": "age", "map": 1}))["ok"];
    let step =
        |age: &str, files: u64, bytes: u64| json!({"age": age, "files": files, "bytes": bytes});
    let steps = json!([
        step("up to 30 days", 1, 300),
        step("30 days to 6 months", 1, 40),
        step("6 months to 1 year", 0, 0),
        step("1 to 2 years", 0, 0),
        step("more than 2 years", 1, 5000),
        step("unknown", 1, 7),
    ]);
    assert_eq!(answer["steps"], steps);
    let blocks = answer["blocks"].as_array().unwrap();
    assert_eq!(blocks[0], json!([300, 40, 0, 0, 5000, 7]));
    assert_eq!(blocks[1], blocks[0]);
    assert_eq!(blocks[2], json!([0, 0, 0, 0, 5000, 0]));
    // The details have it too, also for a file without a block, but not for a folder.
    let mut age = |item: usize| {
        let details = ask(&mut session, json!({"ask": "details", "item": item}));
        details["ok"]["age"].clone()
    };
    assert_eq!(age(2), "up to 30 days");
    assert_eq!(age(4), "more than 2 years");
    assert_eq!(age(5), "unknown");
    assert_eq!(age(1), Value::Null);
    // Only for the last map, as the light is.
    let other = ask(&mut session, json!({"ask": "age", "map": 2}));
    assert_eq!(other, json!({"error": "This is not the last map."}));
}

#[test]
fn what_is_marked_as_downloaded() {
    let mut entries = vec![entry(5, ".", None, 0, 0, 0)];
    // More than the list has room for, and the last one has no mark.
    for at in 0..103 {
        let name = format!("{at}.zip");
        let mut file = entry(101 + at, &name, Some(0), NOW - DAY, NOW, LARGE + at);
        if at < 102 {
            let (name, size) = ("Zone.Identifier".into(), 26);
            file.alternate_streams = [AlternateStream {
                name,
                size,
                on_disk: 0,
            }]
            .into();
        }
        entries.push(file);
    }
    let listing = Listing {
        entries,
        unreadable: Vec::new(),
    };
    let mut session = Session::new(listing, 'C', from_milliseconds(NOW), None, None);
    let question = json!({"ask": "downloaded", "map": 1});
    let error = json!({"error": "This is not the last map."});
    assert_eq!(ask(&mut session, question.clone()), error);
    let map = ask(&mut session, map(json!("drive")));
    let answer = &ask(&mut session, question)["ok"];
    assert_eq!(answer["total"]["files"], 102);
    assert_eq!(answer["blocks"][0], answer["total"]["bytes"]);
    let blocks = map["ok"]["blocks"].as_array().unwrap();
    assert_eq!(answer["blocks"].as_array().unwrap().len(), blocks.len());
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 100);
    let first = json!({"item": 102, "path": "101.zip", "bytes": LARGE + 101, "arrived": NOW - DAY});
    assert_eq!(files[0], first);
    // The two smallest.
    assert_eq!(
        answer["other_files"],
        json!({"files": 2, "bytes": 2 * LARGE + 1})
    );
    let mut marked = |item: Value| {
        let details = ask(&mut session, json!({"ask": "details", "item": item}));
        details["ok"].get("is_marked").cloned()
    };
    assert_eq!(marked(json!(102)), Some(json!(true)));
    assert_eq!(marked(json!(103)), Some(json!(false)));
    assert_eq!(marked(json!("drive")), None);
}
