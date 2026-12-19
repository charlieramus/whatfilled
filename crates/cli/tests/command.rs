//! Runs the program itself, where no admin prompt appears.

use std::path::Path;
use std::process::{Command, Output};

fn run(arguments: &[&str]) -> Output {
    let program = env!("CARGO_BIN_EXE_whatfilled");
    Command::new(program).args(arguments).output().unwrap()
}

#[test]
fn exit_codes() {
    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8(help.stdout).unwrap().contains("--since"));
    assert!(help.stderr.is_empty());

    let version = run(&["--version"]);
    let expected = format!("whatfilled {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(version.stdout, expected.as_bytes());

    let mistake = run(&["C:", "--since", "yesterday\u{1b}[2J"]);
    assert_eq!(mistake.status.code(), Some(2));
    assert!(mistake.stdout.is_empty());
    let text = String::from_utf8(mistake.stderr).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(!text.contains('\u{1b}'));

    let letter = ('D'..='Z').rev();
    let free = letter
        .map(|letter| format!("{letter}:"))
        .find(|drive| !Path::new(&format!(r"{drive}\")).exists());
    let failed = run(&[&free.unwrap()]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stdout.is_empty());
    // It says only this, and does not announce a prompt that never comes.
    let text = String::from_utf8(failed.stderr).unwrap();
    assert!(text.starts_with("There is no drive"), "{text}");
}
