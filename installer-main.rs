#![windows_subsystem = "windows"]

// WinRustExplorer-Setup — single-file pure-Rust glassmorphic installer
// Embeds rust-explorer.exe and winrust-hotkey.exe via include_bytes!
// Uses event-driven Win32 GetMessageW loop (0% idle CPU).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const RUST_EXPLORER_BIN: &str = "rust-explorer.exe";
pub const WINRUST_HOTKEY_BIN: &str = "winrust-hotkey.exe";

pub fn install_dir() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("WinRustExplorer")
}

pub fn apply_oxid_glass_theme() {
    if let Some(pd) = env::var_os("ProgramData") {
        let cfg_dir = PathBuf::from(pd).join("WinRust");
        let _ = fs::create_dir_all(&cfg_dir);
        let _ = fs::write(cfg_dir.join("style.txt"), "oxid");
    }
}

pub fn stop_running() {
    let _ = Command::new("taskkill").args(["/F", "/IM", RUST_EXPLORER_BIN]).status();
    let _ = Command::new("taskkill").args(["/F", "/IM", WINRUST_HOTKEY_BIN]).status();
}
