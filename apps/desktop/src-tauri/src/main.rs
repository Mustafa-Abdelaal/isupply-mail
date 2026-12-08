// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .setup(|_app| {
            // The shell links the engine from the start; commands arrive with later tickets.
            let _engine_version = mail_core::VERSION;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run the Tauri application");
}
