//! Cấu hình của RustKey — một chỗ duy nhất, GUI và hook bàn phím cùng đọc.
//!
//! File: `config.ini` trong thư mục dữ liệu người dùng của từng hệ
//! - Windows: `%APPDATA%\rustkey\config.ini`
//! - Linux:   `~/.config/rustkey/config.ini`
//! - macOS:   `~/Library/Application Support/rustkey/config.ini`

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

pub use vncore::Method;

/// Trạng thái người dùng nhìn thấy trong bảng cài đặt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Bộ gõ đang bật.
    pub enabled: bool,
    /// Telex hay VNI.
    pub method: Method,
    /// Tự tắt khi phát hiện game fullscreen.
    pub auto_sleep: bool,
    /// Chạy cùng hệ thống khi đăng nhập.
    pub autostart: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            enabled: true,
            method: Method::Telex,
            auto_sleep: true,
            autostart: false,
        }
    }
}

static SETTINGS: Mutex<Settings> = Mutex::new(Settings {
    enabled: true,
    method: Method::Telex,
    auto_sleep: true,
    autostart: false,
});

/// Cờ báo cho tầng GUI biết có việc cần làm (đổi phím tắt, mở bảng cài đặt...).
pub const FLAG_OPEN: u8 = 1;
pub const FLAG_CHANGED: u8 = 2;
static PENDING: AtomicU8 = AtomicU8::new(0);

pub fn request_open() {
    PENDING.fetch_or(FLAG_OPEN, Ordering::SeqCst);
}

pub fn notify_changed() {
    PENDING.fetch_or(FLAG_CHANGED, Ordering::SeqCst);
}

/// Lấy và xoá cờ đang chờ (GUI gọi theo timer).
pub fn take_pending() -> u8 {
    PENDING.swap(0, Ordering::SeqCst)
}

pub fn peek_pending() -> u8 {
    PENDING.load(Ordering::SeqCst)
}

pub fn get() -> Settings {
    match SETTINGS.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    }
}

pub fn set(s: Settings) {
    match SETTINGS.lock() {
        Ok(mut g) => *g = s,
        Err(p) => *p.into_inner() = s,
    }
    notify_changed();
}

/// Sửa cấu hình tại chỗ.
pub fn update<F: FnOnce(&mut Settings)>(f: F) -> Settings {
    let mut s = get();
    f(&mut s);
    set(s);
    s
}

/// Đổi trạng thái + lưu ngay (dùng cho phím tắt). Toàn bộ thực hiện trong một lần lock.
pub fn update_and_save<F: FnOnce(&mut Settings)>(f: F) -> Settings {
    let mut s = get();
    f(&mut s);
    set(s);
    if let Err(e) = s.save() {
        eprintln!("RustKey: không lưu cấu hình: {e}");
    }
    s
}

// ─────────────────────────── file cấu hình ───────────────────────────

pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("rustkey")
    }
    #[cfg(target_os = "linux")]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("rustkey")
    }
    #[cfg(target_os = "macos")]
    {
        let base = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("rustkey")
    }
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.ini")
}

impl Settings {
    /// Đọc cấu hình đã lưu (thiếu file thì dùng mặc định).
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let path = config_path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                    continue;
                }
                let (k, v) = match line.split_once('=') {
                    Some(kv) => kv,
                    None => continue,
                };
                let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
                match k.as_str() {
                    "enabled" => s.enabled = v != "0",
                    "auto_sleep" => s.auto_sleep = v != "0",
                    "autostart" => s.autostart = v != "0",
                    "method" => s.method = Method::from_name(v),
                    _ => {}
                }
            }
        } else {
            // Chưa từng lưu: lấy theo trạng thái khởi động thật của hệ thống.
            s.autostart = crate::platform::autostart_enabled();
        }
        s
    }

    /// Nạp file cấu hình vào trạng thái toàn cục.
    pub fn load_into_global() -> Settings {
        let s = Settings::load();
        set(s);
        s
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let dir = config_dir();
        std::fs::create_dir_all(&dir)?;
        let path = config_path();
        let tmp_path = path.with_extension("ini.tmp");
        let text = format!(
            "# RustKey - cau hinh\n\
             enabled={}\n\
             method={}\n\
             auto_sleep={}\n\
             autostart={}\n",
            if self.enabled { 1 } else { 0 },
            self.method.name().to_ascii_lowercase(),
            if self.auto_sleep { 1 } else { 0 },
            if self.autostart { 1 } else { 0 }
        );
        std::fs::write(&tmp_path, text)?;
        std::fs::rename(&tmp_path, &path)?;
        Ok(())
    }
}
