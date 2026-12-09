//! Tầng nền tảng — mỗi hệ một kiểu móc bàn phím.
//!
//! API giống nhau cho cả 3 hệ:
//! - `start_backend()` — cài hook / đọc bàn phím ở luồng riêng (dùng cho bản GUI)
//! - `run_console()`   — bản console: chạy và giữ tiến trình
//! - `autostart_enabled()` / `set_autostart()` — chạy cùng hệ thống

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::{autostart_enabled, foreground_app, run_console, set_autostart, start_backend};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{autostart_enabled, foreground_app, run_console, set_autostart, start_backend};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{autostart_enabled, foreground_app, run_console, set_autostart, start_backend};
