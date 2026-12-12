//! RustKey — bộ gõ tiếng Việt, bản có giao diện.
//!
//! - Windows: icon dưới khay hệ thống + bảng cài đặt native (Win32)
//! - Linux:   cửa sổ cài đặt X11 (ẩn xuống khay đồng hồ của desktop)
//! - macOS:   icon trên thanh menu + bảng cài đặt native (AppKit)

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod gui_windows;

#[cfg(target_os = "linux")]
mod gui_linux;

#[cfg(target_os = "macos")]
mod gui_macos;

fn main() {
    install_panic_log();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("RustKey 1.1.1 (GUI)");
        return;
    }

    // Nạp cấu hình, bảng gõ tắt và trạng thái theo ứng dụng đã lưu trước khi bật hook / dựng giao diện.
    let mut s = rustkey_core::settings::Settings::load_into_global();
    for (i, a) in args.iter().enumerate() {
        match a.as_str() {
            "--telex" => s.method = rustkey_core::settings::Method::Telex,
            "--vni" => s.method = rustkey_core::settings::Method::Vni,
            "--no-auto-sleep" => s.auto_sleep = false,
            "--method" | "-m" => {
                if let Some(v) = args.get(i + 1) {
                    s.method = rustkey_core::settings::Method::from_name(v);
                }
            }
            "--console" => {
                rustkey_core::settings::set(s);
                rustkey_core::platform::run_console();
                return;
            }
            _ => {}
        }
    }
    rustkey_core::settings::set(s);

    #[cfg(windows)]
    gui_windows::run();

    #[cfg(target_os = "linux")]
    gui_linux::run();

    #[cfg(target_os = "macos")]
    gui_macos::run();
}

/// Ghi panic (nếu có) ra `panic.log` để chẩn đoán trên máy người dùng.
fn install_panic_log() {
    std::panic::set_hook(Box::new(|info| {
        use std::io::Write;
        let dir = rustkey_core::settings::config_dir();
        let _ = std::fs::create_dir_all(&dir);
        let text = format!(
            "panic: {}\nbacktrace:\n{}\n",
            info,
            std::backtrace::Backtrace::force_capture()
        );
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("panic.log"))
        {
            let _ = f.write_all(text.as_bytes());
        }
    }));
}

fn print_help() {
    println!("RustKey 1.1.1 — bộ gõ tiếng Việt có giao diện\n");
    println!("Chạy không tham số để mở bảng cài đặt.");
    println!("  --telex / --vni      chọn kiểu gõ");
    println!("  --no-auto-sleep      không ngủ đông khi chơi game");
    println!("  --console            chạy bản console (không giao diện)\n");
    println!("Phím tắt: Ctrl+Alt+V bật/tắt · Ctrl+Alt+M Telex/VNI");
    println!("          Ctrl+Alt+G ngủ đông game · Ctrl+Alt+S mở bảng cài đặt");
}
