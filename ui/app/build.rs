fn main() {
    // Only what is listed here, and allowed in capabilities/main.json, can be called by the page.
    let commands = tauri_build::AppManifest::new().commands(&[
        "again", "ask", "cancel", "drives", "forget", "read", "show", "state",
    ]);
    let attributes = tauri_build::Attributes::new().app_manifest(commands);
    if let Err(error) = tauri_build::try_build(attributes) {
        println!("cargo::error={error:#}");
    }
}
