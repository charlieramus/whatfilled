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

use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use folder::BrowserFolder;
use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{App, Url, WebviewUrl};

#[derive(serde::Serialize)]
struct Totals {
    files: usize,
    on_disk: u64,
}

/// Counts what is on C:. It takes a while, so it runs on a thread of its own.
#[tauri::command]
async fn read_totals() -> Result<Totals, String> {
    static READING: AtomicBool = AtomicBool::new(false);
    if READING.swap(true, Ordering::AcqRel) {
        return Err("It is being read already.".into());
    }
    let result = tauri::async_runtime::spawn_blocking(|| {
        let listing = whatfilled_helper::read_drive('C', || {}).map_err(|e| e.to_string())?;
        Ok(Totals {
            files: listing.entries.iter().filter(|e| !e.is_directory).count(),
            on_disk: listing.total_on_disk(),
        })
    })
    .await;
    READING.store(false, Ordering::Release);
    result.unwrap_or_else(|_| Err("It stopped unexpectedly.".into()))
}

/// Whether this is our own page. WebView2 shows it under this address, which is not on the network.
fn is_ours(url: &Url) -> bool {
    url.scheme() == "http" && url.host_str() == Some("tauri.localhost") && url.port().is_none()
}

fn main() -> ExitCode {
    let Ok(folder) = BrowserFolder::create() else {
        return ExitCode::FAILURE;
    };
    let code = open(folder.path()).map(|app| app.run_return(|_, _| {}));
    drop(folder); // After the window, because WebView2 uses it until then.
    match code {
        Ok(code) => u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from),
        Err(_) => ExitCode::FAILURE, // If WebView2 is missing, Tauri has shown a message.
    }
}

fn open(browser_files: &Path) -> tauri::Result<App> {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![read_totals])
        .build(tauri::generate_context!())?;
    // Not in Tauri's own `setup`, which panics if there is an error.
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::App("index.html".into()))
        .title("WhatFilled")
        .inner_size(1000.0, 700.0)
        .min_inner_size(360.0, 400.0)
        .data_directory(browser_files.to_path_buf())
        .incognito(true)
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
