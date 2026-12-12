//! Bộ xử lý phím dùng chung cho cả 3 hệ: nhận phím, quyết định làm gì.
//!
//! Phần này chỉ giữ *phiên gõ hiện tại*; trạng thái bật/tắt, Telex/VNI,
//! ngủ đông... nằm trong `settings` nên GUI sửa được ngay lúc đang chạy.

use std::sync::atomic::{AtomicBool, Ordering};
use vncore::{Session, Step};

use crate::platform;
use crate::settings::{self, Settings};

/// Loại phím (đã quy về ký tự thật theo bàn phím).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyKind {
    Char(char),
    Backspace,
    Enter,
    Tab,
    Escape,
    Other,
}

#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub kind: KeyKind,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl KeyEvent {
    pub fn ch(c: char, ctrl: bool, alt: bool, shift: bool) -> KeyEvent {
        KeyEvent {
            kind: KeyKind::Char(c),
            ctrl,
            alt,
            shift,
        }
    }
    pub fn named(kind: KeyKind, ctrl: bool, alt: bool, shift: bool) -> KeyEvent {
        KeyEvent {
            kind,
            ctrl,
            alt,
            shift,
        }
    }
}

/// Việc tầng hệ điều hành phải làm sau khi xử lý phím.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Cho phím đi qua như bình thường.
    Pass,
    /// Chặn phím (không cho ứng dụng nhận).
    Swallow,
    /// Xoá `backspaces` ký tự rồi gõ `text`.
    Rewrite { backspaces: usize, text: String },
}

/// Cửa sổ đang focus có phải game fullscreen? (luồng dò game cập nhật)
pub static GAME_ACTIVE: AtomicBool = AtomicBool::new(false);

pub struct Runtime {
    session: Session,
    /// Bản cấu hình đang áp vào phiên gõ.
    applied: Settings,
    /// Đang "ngủ đông" vì game.
    sleeping: bool,
    /// Tin nhắn trạng thái gần nhất (bản console in ra, GUI không cần).
    pub last_status: String,
    /// Phím thô của từ đang gõ, dùng cho gõ tắt / khôi phục từ sai.
    macro_buf: String,
    /// Ứng dụng foreground lần trước (cấu hình theo ứng dụng).
    last_app: Option<String>,
    /// Đang giữ Ctrl+Shift mà chưa gõ thêm phím nào (để chuyển V/E khi nhả).
    ctrl_shift_armed: bool,
}

impl Default for Runtime {
    fn default() -> Runtime {
        Runtime::new()
    }
}

impl Runtime {
    pub fn new() -> Runtime {
        let s = settings::get();
        let mut session = Session::with_options(s.method, s.engine_options());
        session.set_enabled(s.enabled);
        Runtime {
            session,
            applied: s,
            sleeping: false,
            last_status: String::new(),
            macro_buf: String::new(),
            last_app: None,
            ctrl_shift_armed: false,
        }
    }

    /// Đồng bộ phiên gõ với cấu hình mới nhất (GUI/phím tắt có thể vừa đổi).
    fn sync(&mut self, s: Settings) {
        if s.method != self.applied.method {
            self.session.set_method(s.method);
        }
        if s.enabled != self.applied.enabled {
            self.session.set_enabled(s.enabled);
        }
        let opts = s.engine_options();
        if opts != self.session.options() {
            self.session.set_options(opts);
        }
        if s != self.applied {
            self.applied = s;
        }
    }

    pub fn sleeping(&self) -> bool {
        self.sleeping
    }

    /// Xoá bộ đệm gõ hiện tại (dùng khi focus chuyển sang cửa sổ của chính RustKey).
    pub fn reset_session(&mut self) {
        self.session.reset();
        self.macro_buf.clear();
    }

    /// Cập nhật trạng thái game (gọi từ luồng dò game). Trả về tin nhắn nếu vừa đổi.
    pub fn poll_game(&mut self) -> Option<String> {
        let now = GAME_ACTIVE.load(Ordering::Relaxed);
        let s = settings::get();
        self.sync(s);
        let want_sleep = s.auto_sleep && now;
        if want_sleep != self.sleeping {
            self.sleeping = want_sleep;
            self.session.reset();
            self.macro_buf.clear();
            self.last_status = if want_sleep {
                "Game fullscreen: tạm ngủ đông (gõ tiếng Anh bình thường)".into()
            } else {
                "Đã bật lại bộ gõ".into()
            };
            return Some(self.last_status.clone());
        }
        None
    }

    fn announce(&self, s: &Settings, msg: String) {
        if s.notify || s.warn_switch {
            settings::notify(msg.clone());
        }
    }

    /// Bật/tắt tiếng Việt bằng phím chuyển.
    fn toggle_language(&mut self) -> Action {
        let s = settings::update_and_save(|s| s.enabled = !s.enabled);
        self.sync(s);
        self.session.reset();
        self.macro_buf.clear();
        if s.per_app {
            let app = self
                .last_app
                .clone()
                .or_else(platform::foreground_app);
            if let Some(app) = app {
                settings::set_app_enabled(&app, s.enabled);
                let _ = settings::save_app_states();
            }
        }
        let msg = if s.enabled {
            "Bật bộ gõ tiếng Việt".to_string()
        } else {
            "Tắt bộ gõ tiếng Việt (gõ tiếng Anh)".to_string()
        };
        self.announce(&s, msg.clone());
        self.last_status = msg;
        Action::Swallow
    }

    fn hotkey(&mut self, c: char) -> Option<Action> {
        let s = match c.to_ascii_lowercase() {
            'm' => settings::update_and_save(|s| s.method = s.method.next()),
            'g' => settings::update_and_save(|s| s.auto_sleep = !s.auto_sleep),
            // Mở bảng cài đặt (chỉ bản GUI xử lý cờ này).
            's' => {
                settings::request_open();
                return Some(Action::Swallow);
            }
            _ => return None,
        };
        self.sync(s);
        self.session.reset();
        self.macro_buf.clear();
        let msg = match c.to_ascii_lowercase() {
            'm' => format!("Kiểu gõ: {}", s.method.name()),
            _ => format!(
                "Tự ngủ đông khi chơi game: {}",
                if s.auto_sleep { "BẬT" } else { "TẮT" }
            ),
        };
        self.announce(&s, msg.clone());
        self.last_status = msg;
        Some(Action::Swallow)
    }

    /// Nhớ trạng thái bật/tắt riêng cho từng ứng dụng đang focus.
    fn sync_app(&mut self) {
        let cur = settings::get();
        if !cur.per_app {
            self.last_app = None;
            return;
        }
        let app = match platform::foreground_app() {
            Some(a) => a,
            None => return,
        };
        if self.last_app.as_deref() == Some(app.as_str()) {
            return;
        }
        if let Some(old) = self.last_app.take() {
            settings::set_app_enabled(&old, cur.enabled);
            let _ = settings::save_app_states();
        }
        match settings::app_enabled(&app) {
            Some(on) if on != cur.enabled => {
                let _ = settings::update_and_save(|s| s.enabled = on);
            }
            Some(_) => {}
            None => settings::set_app_enabled(&app, cur.enabled),
        }
        self.last_app = Some(app);
    }

    /// Kết thúc một từ: mở rộng gõ tắt hoặc khôi phục từ sai trước khi reset.
    fn finish_word(&mut self, delimiter: Option<char>, s: &Settings) -> Option<Action> {
        let key = self.macro_buf.to_ascii_lowercase();
        let shortcuts = s.shortcuts_enabled && (s.enabled || s.shortcuts_when_off);
        if shortcuts && !key.is_empty() {
            if let Some(expansion) = settings::lookup_shortcut(&key) {
                let shown = if s.enabled {
                    self.session.emitted_text().chars().count()
                } else {
                    self.macro_buf.chars().count()
                };
                self.session.reset();
                self.macro_buf.clear();
                let mut text = expansion;
                if let Some(c) = delimiter {
                    text.push(c);
                }
                return Some(Action::Rewrite {
                    backspaces: shown,
                    text,
                });
            }
        }
        // Kiểm tra chính tả + tự động khôi phục phím với từ sai.
        if s.enabled && s.spell_check && s.auto_correct {
            let raw = self.session.raw_buffer().to_string();
            if !raw.is_empty() && !vncore::is_valid_word(&raw, s.method) {
                let shown = self.session.emitted_text().chars().count();
                self.session.reset();
                self.macro_buf.clear();
                let mut text = raw;
                if let Some(c) = delimiter {
                    text.push(c);
                }
                return Some(Action::Rewrite {
                    backspaces: shown,
                    text,
                });
            }
        }
        self.session.reset();
        self.macro_buf.clear();
        None
    }

    /// Theo dõi tổ hợp phím bổ trợ (Ctrl+Shift) khi được chọn làm phím chuyển.
    pub fn on_modifier(&mut self, ctrl: bool, shift: bool, alt: bool) {
        if settings::get().switch_key != settings::SwitchKey::CtrlShift {
            self.ctrl_shift_armed = false;
            return;
        }
        if alt {
            self.ctrl_shift_armed = false;
            return;
        }
        if ctrl && shift {
            self.ctrl_shift_armed = true;
        } else if self.ctrl_shift_armed {
            self.ctrl_shift_armed = false;
            self.sync_app();
            let _ = self.toggle_language();
        }
    }

    /// Xử lý một phím nhấn xuống.
    pub fn on_key(&mut self, ev: KeyEvent) -> Action {
        self.ctrl_shift_armed = false;
        let ch = match ev.kind {
            KeyKind::Char(c) => Some(c),
            _ => None,
        };

        // Phím chuyển tiếng Việt / tiếng Anh (cấu hình được).
        if settings::get().switch_key.matches(ch, ev.ctrl, ev.alt) {
            return self.toggle_language();
        }

        // Phím tổ hợp Ctrl/Alt không phải để gõ chữ.
        if ev.ctrl || ev.alt {
            if ev.ctrl && ev.alt {
                if let Some(c) = ch {
                    // Chỉ nhận hotkey với các phím xác định: m/g/s.
                    // Tránh nhầm AltGr (Ctrl+Alt trên Windows) với phím tắt hệ thống.
                    if matches!(c.to_ascii_lowercase(), 'm' | 'g' | 's') {
                        if let Some(a) = self.hotkey(c) {
                            return a;
                        }
                    }
                }
            }
            // AltGr / Ctrl+Alt phím khác: để qua OS, không reset phiên gõ.
            return Action::Pass;
        }

        self.sync_app();
        let s = settings::get();
        self.sync(s);

        if !s.enabled {
            // Vẫn ghi nhớ phím thô để gõ tắt khi "cho phép gõ tắt khi tắt tiếng Việt".
            if let Some(c) = ch {
                if c.is_ascii_alphanumeric() {
                    if self.macro_buf.chars().count() < 32 {
                        self.macro_buf.push(c.to_ascii_lowercase());
                    }
                } else if let Some(a) = self.finish_word(Some(c), &s) {
                    return a;
                }
            } else if !matches!(ev.kind, KeyKind::Backspace) {
                self.macro_buf.clear();
            }
            self.session.reset();
            return Action::Pass;
        }

        if self.sleeping {
            self.session.reset();
            self.macro_buf.clear();
            return Action::Pass;
        }

        match ev.kind {
            KeyKind::Char(c) => {
                if c.is_ascii_alphanumeric() {
                    if self.macro_buf.chars().count() < 32 {
                        self.macro_buf.push(c.to_ascii_lowercase());
                    }
                } else if let Some(a) = self.finish_word(Some(c), &s) {
                    return a;
                }
                match self.session.on_char(c) {
                    Step::Pass => Action::Pass,
                    Step::Rewrite { backspaces, text } => Action::Rewrite { backspaces, text },
                }
            }
            KeyKind::Backspace => {
                self.macro_buf.pop();
                match self.session.on_backspace() {
                    // Không còn bộ đệm: để OS xoá ký tự mặc định.
                    Step::Pass => Action::Pass,
                    // Engine tự đồng bộ lại màn hình (kể cả rewrite rỗng để nuốt phím).
                    Step::Rewrite { backspaces, text } => Action::Rewrite { backspaces, text },
                }
            }
            _ => {
                self.session.reset();
                self.macro_buf.clear();
                Action::Pass
            }
        }
    }

    /// Dòng trạng thái cho bản console.
    pub fn status_line(&self) -> String {
        let s = settings::get();
        let state = if !s.enabled {
            "TẮT"
        } else if self.sleeping {
            "NGỦ ĐÔNG (game)"
        } else {
            "BẬT"
        };
        format!(
            "RustKey | {} | {} | bảng mã {} | tự ngủ đông: {}",
            s.method.name(),
            state,
            s.encoding.name(),
            if s.auto_sleep { "có" } else { "không" }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::SwitchKey;

    #[test]
    fn ctrl_shift_arms_and_disarms_on_regular_key() {
        settings::update(|s| {
            s.enabled = true;
            s.switch_key = SwitchKey::CtrlShift;
        });
        let mut rt = Runtime::new();

        rt.on_modifier(true, true, false);
        assert!(rt.ctrl_shift_armed);

        // Nếu gõ thêm phím khác (vd Ctrl+Shift+T) thì phải huỷ trạng thái armed.
        rt.on_key(KeyEvent::ch('t', true, false, true));
        assert!(!rt.ctrl_shift_armed);

        // Nếu nhấn Alt khi đang armed thì cũng phải huỷ.
        rt.on_modifier(true, true, false);
        assert!(rt.ctrl_shift_armed);
        rt.on_modifier(true, true, true);
        assert!(!rt.ctrl_shift_armed);
    }
}
