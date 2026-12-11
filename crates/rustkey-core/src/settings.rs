//! Cấu hình của RustKey — một chỗ duy nhất, GUI và hook bàn phím cùng đọc.
//!
//! File: `config.ini` trong thư mục dữ liệu người dùng của từng hệ
//! - Windows: `%APPDATA%\rustkey\config.ini`
//! - Linux:   `~/.config/rustkey/config.ini`
//! - macOS:   `~/Library/Application Support/rustkey/config.ini`
//!
//! Bảng gõ tắt lưu riêng ở `shortcuts.ini`, trạng thái theo ứng dụng ở `apps.ini`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

pub use vncore::{Encoding, Method, Options, ToneStyle};

/// Tổ hợp phím dùng để bật/tắt chế độ tiếng Việt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchKey {
    CtrlShift,
    AltZ,
    CtrlAltV,
    CtrlAltSpace,
}

impl SwitchKey {
    pub fn name(self) -> &'static str {
        match self {
            SwitchKey::CtrlShift => "CTRL + SHIFT",
            SwitchKey::AltZ => "ALT + Z",
            SwitchKey::CtrlAltV => "Ctrl + Alt + V",
            SwitchKey::CtrlAltSpace => "Ctrl + Alt + Space",
        }
    }

    pub fn from_name(s: &str) -> SwitchKey {
        let s = s.trim().to_ascii_lowercase();
        if s.contains("alt+z") || s.contains("alt + z") || s == "altz" {
            SwitchKey::AltZ
        } else if s.contains("space") || s.contains("khoang") || s.contains("dau cach") {
            SwitchKey::CtrlAltSpace
        } else if s.contains("ctrl+alt+v") || s.contains("ctrl + alt + v") {
            SwitchKey::CtrlAltV
        } else {
            SwitchKey::CtrlShift
        }
    }

    /// Phím này có phải tổ hợp chuyển chế độ không?
    pub fn matches(self, c: Option<char>, ctrl: bool, alt: bool) -> bool {
        let ch = match c {
            Some(ch) => ch.to_ascii_lowercase(),
            None => return false,
        };
        match self {
            SwitchKey::CtrlShift => false, // xử lý qua sự kiện phím bổ trợ (on_modifier)
            SwitchKey::CtrlAltV => ctrl && alt && ch == 'v',
            SwitchKey::CtrlAltSpace => ctrl && alt && ch == ' ',
            SwitchKey::AltZ => alt && !ctrl && ch == 'z',
        }
    }

    pub fn all() -> [SwitchKey; 4] {
        [
            SwitchKey::CtrlShift,
            SwitchKey::AltZ,
            SwitchKey::CtrlAltV,
            SwitchKey::CtrlAltSpace,
        ]
    }
}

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
    /// Bảng mã đầu ra.
    pub encoding: Encoding,
    /// Kiểu đặt dấu thanh.
    pub tone_style: ToneStyle,
    /// Tổ hợp phím chuyển tiếng Việt / tiếng Anh.
    pub switch_key: SwitchKey,
    /// Cho phép gõ tự do (từ không hợp lệ vẫn bỏ dấu).
    pub free_typing: bool,
    /// Kiểm tra chính tả.
    pub spell_check: bool,
    /// Tự động khôi phục phím với từ sai.
    pub auto_correct: bool,
    /// Lệnh chuẩn hoá clipboard sang Unicode dựng sẵn.
    pub clipboard_unicode: bool,
    /// Hiện thông báo khi đổi trạng thái.
    pub notify: bool,
    /// Cảnh báo khi chuyển ngôn ngữ.
    pub warn_switch: bool,
    /// Cho phép gõ tắt.
    pub shortcuts_enabled: bool,
    /// Gõ tắt cả khi đang tắt tiếng Việt.
    pub shortcuts_when_off: bool,
    /// Hiện bảng cài đặt khi khởi động.
    pub show_on_start: bool,
    /// Ghi nhớ bật/tắt theo ứng dụng đang dùng.
    pub per_app: bool,
    /// Giao diện tiếng Việt (tắt = tiếng Anh).
    pub vietnamese_ui: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            enabled: true,
            method: Method::Telex,
            auto_sleep: true,
            autostart: false,
            encoding: Encoding::Unicode,
            tone_style: ToneStyle::Traditional,
            switch_key: SwitchKey::CtrlShift,
            free_typing: true,
            spell_check: false,
            auto_correct: true,
            clipboard_unicode: false,
            notify: true,
            warn_switch: true,
            shortcuts_enabled: false,
            shortcuts_when_off: false,
            show_on_start: true,
            per_app: false,
            vietnamese_ui: true,
        }
    }
}

static SETTINGS: Mutex<Settings> = Mutex::new(Settings {
    enabled: true,
    method: Method::Telex,
    auto_sleep: true,
    autostart: false,
    encoding: Encoding::Unicode,
    tone_style: ToneStyle::Traditional,
    switch_key: SwitchKey::CtrlShift,
    free_typing: true,
    spell_check: false,
    auto_correct: true,
    clipboard_unicode: false,
    notify: true,
    warn_switch: true,
    shortcuts_enabled: false,
    shortcuts_when_off: false,
    show_on_start: true,
    per_app: false,
    vietnamese_ui: true,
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

// ─────────────────────────── thông báo cho GUI ───────────────────────────

static NOTIFICATION: Mutex<Option<String>> = Mutex::new(None);

/// Đặt một dòng thông báo để GUI hiện ở khay hệ thống.
pub fn notify(msg: impl Into<String>) {
    if let Ok(mut g) = NOTIFICATION.lock() {
        *g = Some(msg.into());
    }
}

/// Lấy (và xoá) thông báo đang chờ.
pub fn take_notification() -> Option<String> {
    match NOTIFICATION.lock() {
        Ok(mut g) => g.take(),
        Err(p) => p.into_inner().take(),
    }
}

// ─────────────────────────── gõ tắt ───────────────────────────

static SHORTCUTS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub fn shortcuts() -> Vec<(String, String)> {
    match SHORTCUTS.lock() {
        Ok(g) => g.clone(),
        Err(p) => p.into_inner().clone(),
    }
}

pub fn set_shortcuts(list: Vec<(String, String)>) {
    let clean: Vec<(String, String)> = list
        .into_iter()
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v))
        .filter(|(k, _)| !k.is_empty())
        .collect();
    match SHORTCUTS.lock() {
        Ok(mut g) => *g = clean,
        Err(p) => *p.into_inner() = clean,
    }
    notify_changed();
}

pub fn lookup_shortcut(key: &str) -> Option<String> {
    let key = key.trim().to_ascii_lowercase();
    match SHORTCUTS.lock() {
        Ok(g) => g
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.clone()),
        Err(p) => p
            .into_inner()
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.clone()),
    }
}

pub fn shortcuts_path() -> PathBuf {
    config_dir().join("shortcuts.ini")
}

pub fn load_shortcuts() {
    let mut list = Vec::new();
    if let Ok(text) = std::fs::read_to_string(shortcuts_path()) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim().to_ascii_lowercase();
                if !k.is_empty() {
                    list.push((k, v.to_string()));
                }
            }
        }
    }
    match SHORTCUTS.lock() {
        Ok(mut g) => *g = list,
        Err(p) => *p.into_inner() = list,
    }
}

pub fn save_shortcuts() -> Result<(), std::io::Error> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let list = shortcuts();
    let mut text = String::from("# RustKey - bang go tat (moi dong: tu-tat=noi-dung)\n");
    for (k, v) in list {
        text.push_str(&k);
        text.push('=');
        text.push_str(&v);
        text.push('\n');
    }
    let path = shortcuts_path();
    let tmp = path.with_extension("ini.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

// ─────────────────────────── trạng thái theo ứng dụng ───────────────────────────

static APP_STATES: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

pub fn apps_path() -> PathBuf {
    config_dir().join("apps.ini")
}

pub fn app_enabled(app: &str) -> Option<bool> {
    match APP_STATES.lock() {
        Ok(g) => lookup_app(&g, app),
        Err(p) => lookup_app(&p.into_inner(), app),
    }
}

fn lookup_app(list: &[(String, bool)], app: &str) -> Option<bool> {
    list.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(app))
        .map(|(_, v)| *v)
}

pub fn set_app_enabled(app: &str, on: bool) {
    if app.is_empty() {
        return;
    }
    let mut list = match APP_STATES.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if let Some(slot) = list.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(app)) {
        slot.1 = on;
    } else {
        list.push((app.to_string(), on));
    }
}

pub fn load_app_states() {
    let mut list = Vec::new();
    if let Ok(text) = std::fs::read_to_string(apps_path()) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some((on, app)) = line.split_once('|') {
                let app = app.trim();
                if !app.is_empty() {
                    list.push((app.to_string(), on.trim() == "1"));
                }
            }
        }
    }
    match APP_STATES.lock() {
        Ok(mut g) => *g = list,
        Err(p) => *p.into_inner() = list,
    }
}

pub fn save_app_states() -> Result<(), std::io::Error> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let list = match APP_STATES.lock() {
        Ok(g) => g.clone(),
        Err(p) => p.into_inner().clone(),
    };
    let mut text = String::from("# RustKey - trang thai theo ung dung (1|duong-dan)\n");
    for (app, on) in list {
        text.push_str(if on { "1|" } else { "0|" });
        text.push_str(&app);
        text.push('\n');
    }
    let path = apps_path();
    let tmp = path.with_extension("ini.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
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
    /// Tuỳ chọn chuyển cho engine vncore.
    pub fn engine_options(&self) -> Options {
        Options {
            encoding: self.encoding,
            tone_style: self.tone_style,
            free_typing: self.free_typing,
        }
    }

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
                    "encoding" => s.encoding = Encoding::from_name(v),
                    "tone_style" => s.tone_style = ToneStyle::from_name(v),
                    "switch_key" => s.switch_key = SwitchKey::from_name(v),
                    "free_typing" => s.free_typing = v != "0",
                    "spell_check" => s.spell_check = v != "0",
                    "auto_correct" => s.auto_correct = v != "0",
                    "clipboard_unicode" => s.clipboard_unicode = v != "0",
                    "notify" => s.notify = v != "0",
                    "warn_switch" => s.warn_switch = v != "0",
                    "shortcuts" => s.shortcuts_enabled = v != "0",
                    "shortcuts_when_off" => s.shortcuts_when_off = v != "0",
                    "show_on_start" => s.show_on_start = v != "0",
                    "per_app" => s.per_app = v != "0",
                    "vietnamese_ui" => s.vietnamese_ui = v != "0",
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
        load_shortcuts();
        load_app_states();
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
             autostart={}\n\
             encoding={}\n\
             tone_style={}\n\
             switch_key={}\n\
             free_typing={}\n\
             spell_check={}\n\
             auto_correct={}\n\
             clipboard_unicode={}\n\
             notify={}\n\
             warn_switch={}\n\
             shortcuts={}\n\
             shortcuts_when_off={}\n\
             show_on_start={}\n\
             per_app={}\n\
             vietnamese_ui={}\n",
            if self.enabled { 1 } else { 0 },
            self.method.name().to_ascii_lowercase(),
            if self.auto_sleep { 1 } else { 0 },
            if self.autostart { 1 } else { 0 },
            self.encoding.name(),
            self.tone_style.name(),
            self.switch_key.name(),
            if self.free_typing { 1 } else { 0 },
            if self.spell_check { 1 } else { 0 },
            if self.auto_correct { 1 } else { 0 },
            if self.clipboard_unicode { 1 } else { 0 },
            if self.notify { 1 } else { 0 },
            if self.warn_switch { 1 } else { 0 },
            if self.shortcuts_enabled { 1 } else { 0 },
            if self.shortcuts_when_off { 1 } else { 0 },
            if self.show_on_start { 1 } else { 0 },
            if self.per_app { 1 } else { 0 },
            if self.vietnamese_ui { 1 } else { 0 }
        );
        std::fs::write(&tmp_path, text)?;
        std::fs::rename(&tmp_path, &path)?;
        Ok(())
    }
}

// ─────────────────────────── chuẩn hoá Unicode (NFD → NFC) ───────────────────────────

const VOWEL_A: [char; 6] = ['a', 'á', 'à', 'ả', 'ã', 'ạ'];
const VOWEL_A_BREVE: [char; 6] = ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'];
const VOWEL_A_CIRC: [char; 6] = ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'];
const VOWEL_E: [char; 6] = ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'];
const VOWEL_E_CIRC: [char; 6] = ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'];
const VOWEL_I: [char; 6] = ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'];
const VOWEL_O: [char; 6] = ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'];
const VOWEL_O_CIRC: [char; 6] = ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'];
const VOWEL_O_HORN: [char; 6] = ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'];
const VOWEL_U: [char; 6] = ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'];
const VOWEL_U_HORN: [char; 6] = ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'];
const VOWEL_Y: [char; 6] = ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'];

fn tone_index(tone: Option<char>) -> Option<usize> {
    match tone {
        None => Some(0),
        Some('\u{0301}') => Some(1),
        Some('\u{0300}') => Some(2),
        Some('\u{0309}') => Some(3),
        Some('\u{0303}') => Some(4),
        Some('\u{0323}') => Some(5),
        _ => None,
    }
}

fn compose_vowel(base: char, shape: Option<char>, tone: Option<char>) -> Option<char> {
    let table: &[char; 6] = match (base.to_ascii_lowercase(), shape) {
        ('a', None) => &VOWEL_A,
        ('a', Some('\u{0306}')) => &VOWEL_A_BREVE,
        ('a', Some('\u{0302}')) => &VOWEL_A_CIRC,
        ('e', None) => &VOWEL_E,
        ('e', Some('\u{0302}')) => &VOWEL_E_CIRC,
        ('i', None) => &VOWEL_I,
        ('o', None) => &VOWEL_O,
        ('o', Some('\u{0302}')) => &VOWEL_O_CIRC,
        ('o', Some('\u{031B}')) => &VOWEL_O_HORN,
        ('u', None) => &VOWEL_U,
        ('u', Some('\u{031B}')) => &VOWEL_U_HORN,
        ('y', None) => &VOWEL_Y,
        _ => return None,
    };
    let index = tone_index(tone)?;
    let composed = table[index];
    Some(if base.is_ascii_uppercase() {
        composed.to_uppercase().next().unwrap_or(composed)
    } else {
        composed
    })
}

/// Gộp các dấu tổ hợp Unicode (NFD) thành chữ Việt dựng sẵn (NFC).
pub fn normalize_unicode(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let base = chars[i];
        if base.is_ascii_alphabetic() {
            let mut shape = None;
            let mut tone = None;
            let mut j = i + 1;
            while j < chars.len() {
                match chars[j] {
                    '\u{0302}' | '\u{0306}' | '\u{031B}' => {
                        shape = Some(chars[j]);
                        j += 1;
                    }
                    '\u{0300}' | '\u{0301}' | '\u{0303}' | '\u{0309}' | '\u{0323}' => {
                        tone = Some(chars[j]);
                        j += 1;
                    }
                    _ => break,
                }
            }
            if j > i + 1 {
                if let Some(composed) = compose_vowel(base, shape, tone) {
                    out.push(composed);
                } else {
                    out.push(base);
                    for &mark in &chars[i + 1..j] {
                        out.push(mark);
                    }
                }
                i = j;
                continue;
            }
        }
        out.push(base);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_nfd_to_nfc() {
        let nfd = "Tie\u{0302}\u{0301}ng Vie\u{0302}\u{0323}t hoa\u{0300}n ha\u{0309}o";
        assert_eq!(normalize_unicode(nfd), "Tiếng Việt hoàn hảo");
    }

    #[test]
    fn switch_key_parse_and_match() {
        assert_eq!(SwitchKey::from_name("CTRL + SHIFT"), SwitchKey::CtrlShift);
        assert_eq!(SwitchKey::from_name("ALT + Z"), SwitchKey::AltZ);
        assert!(SwitchKey::AltZ.matches(Some('z'), false, true));
        assert!(!SwitchKey::CtrlShift.matches(Some('v'), true, true));
    }
}
