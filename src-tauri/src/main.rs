// No console window in release builds on Windows; harmless on macOS.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Claude runs the app's program this way, to reach the running app.
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return librarium::mcp::stdio();
    }
    librarium::run();
}
