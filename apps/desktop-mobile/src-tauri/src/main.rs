// AvaFlow desktop entry point. The real logic lives in avaflow_lib::run().
// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    avaflow_lib::run()
}
