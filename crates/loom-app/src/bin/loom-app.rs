//! The `loom-app` program. Everything it does is in the `loom_app` library.

// A release build on Windows is a windowed app, so a double-click opens no
// console beside it. Output sent to a file or a pipe still arrives. A debug
// build keeps the console, for its messages.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = loom_app::run() {
        eprintln!("loom-app: {error}");
        std::process::exit(1);
    }
}
