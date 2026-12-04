//! Tauri アプリケーションのエントリポイント。

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Tauri アプリケーションを起動する。
fn main() {
    weaverail_lib::run()
}
