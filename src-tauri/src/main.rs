// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    adaq_lib::run()
}
