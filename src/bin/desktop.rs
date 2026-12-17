//! Run the Laravel Rust application as a native Tauri v2 desktop application.
//!
//! Laravel boots inside the Tauri process and serves the Inertia application over an embedded
//! loopback HTTP server, which the Tauri WebView loads.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use laravel_rust_tauri::Desktop;

fn main() -> ExitCode {
    match Desktop::new(app::configure)
        .title("Laravel Rust Desktop Starter")
        .size(1200.0, 800.0)
        .sqlite("notes.sqlite")
        .auto_migrate(true)
        .start_path("/notes")
        .run(tauri::generate_context!())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("failed to start desktop application: {error}");
            ExitCode::FAILURE
        }
    }
}
