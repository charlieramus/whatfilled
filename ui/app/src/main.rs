//! The WhatFilled window. It runs as a normal user, and starts `whatfilled-helper.exe` as admin to
//! read the drive.

#![forbid(unsafe_code)]
// What is on the drive and what the page asks are untrusted input, so this must give errors, not
// panic.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod folder;
mod reading;

use std::path::Path;
use std::process::ExitCode;

use folder::BrowserFolder;
use reading::{Reading, State};
use serde::Serialize;
use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{App, Manager, RunEvent, Url, WebviewUrl};
use whatfilled_bridge::Space;
use whatfilled_helper::show_in_explorer;

#[derive(Serialize)]
struct Drive {
    letter: char,
    /// Why it can't be read, if that is clear already.
    problem: Option<String>,
    /// Only for a drive that can be read, and if Windows knows it.
    space: Option<Space>,
}

/// The drives of this computer, with C: first.
#[tauri::command]
async fn drives() -> Vec<Drive> {
    let drives = whatfilled_helper::drives().into_iter();
    let drives = drives.map(|(letter, result)| Drive {
        letter,
        // Not for the others: a network drive that doesn't answer would hold up the whole list.
        space: result.is_ok().then(|| space(letter)).flatten(),
        problem: result.err().map(|error| error.explain(letter)),
    });
    let mut drives: Vec<_> = drives.collect();
    drives.sort_by_key(|drive| drive.letter != 'C');
    drives
}

/// Asks Windows for the serial number of the volume behind this letter now.
fn serial(letter: char) -> Option<u32> {
    whatfilled_helper::serial(letter).ok()
}

/// Asks Windows how full this drive is now.
fn space(letter: char) -> Option<Space> {
    let whatfilled_helper::Space { free, total } = whatfilled_helper::space(letter).ok()?;
    Some(Space { free, total })
}

/// Windows shows its admin prompt for this. `state` says how it goes on.
#[tauri::command]
fn read(letter: char, reading: tauri::State<'_, Reading>) {
    if letter.is_ascii_uppercase() {
        reading.start(letter);
    }
}

/// Reads the last drive again, to compare it with the last reading. Windows shows its admin prompt
/// again. Does nothing if no drive was read.
#[tauri::command]
fn again(reading: tauri::State<'_, Reading>) {
    reading.again();
}

#[tauri::command]
fn state(reading: tauri::State<'_, Reading>) -> State {
    reading.state()
}

#[tauri::command]
fn cancel(reading: tauri::State<'_, Reading>) {
    reading.cancel();
}

/// Frees the memory of the last drive. Like `ask`, it is `async` to run outside the window's thread.
#[tauri::command(async)]
fn forget(reading: tauri::State<'_, Reading>) {
    reading.forget();
}

/// A question for `whatfilled_bridge`, which checks it.
#[tauri::command(async)]
fn ask(question: String, reading: tauri::State<'_, Reading>) -> Result<String, &'static str> {
    let answer = reading.with_session(|session| session.ask(&question));
    answer.ok_or("No drive was read.")
}

/// Selects a file or folder in Explorer, by its position in the list. It never opens the file.
#[tauri::command(async)]
fn show(item: usize, reading: tauri::State<'_, Reading>) -> Result<(), String> {
    let path = reading.with_session(|session| session.path_for_explorer(item));
    let path = path.flatten().ok_or("Explorer can't show this one.")?;
    show_in_explorer(Path::new(&path)).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => "It is not there any more.".into(),
        _ => format!("Explorer can't show it: {error}"),
    })
}

/// Whether this is our own page. WebView2 shows it under this address, which is not on the network.
fn is_ours(url: &Url) -> bool {
    url.scheme() == "http" && url.host_str() == Some("tauri.localhost") && url.port().is_none()
}

fn main() -> ExitCode {
    let Ok(folder) = BrowserFolder::create() else {
        return ExitCode::FAILURE;
    };
    let code = open(folder.path()).map(|app| {
        app.run_return(|app, event| {
            // The helper would notice it when this program ends, but that can take a moment.
            if matches!(event, RunEvent::Exit) {
                app.state::<Reading>().cancel();
            }
        })
    });
    drop(folder); // After the window, because WebView2 uses it until then.
    match code {
        Ok(code) => u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from),
        Err(_) => ExitCode::FAILURE, // If WebView2 is missing, Tauri has shown a message.
    }
}

/// Without these, WebView2 contacts Microsoft by itself: for settings, for updates of its parts, and
/// for the profile of the Windows account. Only the first two are documented by Chromium, so a new
/// WebView2 can ignore the others, and nothing may promise that there are no connections.
///
/// The first three features are the ones that wry switches off if nothing is given here.
const QUIET: &str = "--disable-background-networking --disable-component-update \
    --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,\
    msOneAuthWAM,msLazyLoadOneAuthInWebView,msLoadOneAuthInBackground,msForceOneAuthWAM";

fn open(browser_files: &Path) -> tauri::Result<App> {
    let app = tauri::Builder::default()
        .manage(Reading::default())
        .invoke_handler(tauri::generate_handler![
            again, ask, cancel, drives, forget, read, show, state
        ])
        .build(tauri::generate_context!())?;
    // Not in Tauri's own `setup`, which panics if there is an error.
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::App("index.html".into()))
        .title("WhatFilled")
        .inner_size(1000.0, 700.0)
        .min_inner_size(360.0, 400.0)
        .data_directory(browser_files.to_path_buf())
        .incognito(true)
        .additional_browser_args(QUIET)
        .general_autofill_enabled(false)
        .zoom_hotkeys_enabled(true)
        .on_navigation(is_ours)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .build()?;
    Ok(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drive_has_a_problem_or_its_space() {
        let drives = tauri::async_runtime::block_on(drives());
        assert_eq!(drives.first().unwrap().letter, 'C');
        assert!(drives.first().unwrap().space.is_some());
        for drive in &drives {
            // Windows may not know the space of a drive that can be read, but never the other way.
            assert!(drive.problem.is_none() || drive.space.is_none());
        }
    }

    #[test]
    fn only_our_own_page_can_be_opened() {
        let ours = |url: &str| is_ours(&Url::parse(url).unwrap());
        assert!(ours("http://tauri.localhost/"));
        assert!(ours("http://tauri.localhost/index.html"));
        for url in [
            "https://example.com/",
            "http://tauri.localhost.example.com/",
            "http://tauri.localhost:8080/",
            "http://tauri.localhost@example.com/",
            "file:///C:/Windows/win.ini",
            "data:text/html,x",
            "about:blank",
        ] {
            assert!(!ours(url), "{url}");
        }
    }
}
