// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    aleph_edge_lib::run()
}
