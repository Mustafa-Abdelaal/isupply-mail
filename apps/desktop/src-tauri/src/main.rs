// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// The WebDriver server lets any local process drive the app, so it must never ship.
#[cfg(all(feature = "e2e", not(debug_assertions)))]
compile_error!("the `e2e` feature is for test builds only");

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .setup(|_app| {
            // The shell links the engine from the start; commands arrive with later tickets.
            let _engine_version = mail_core::VERSION;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run the Tauri application");
}
