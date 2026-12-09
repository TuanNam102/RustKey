//! Bộ xử lý phím dùng chung cho cả 3 hệ: nhận phím, quyết định làm gì.
//!
//! Phần này chỉ giữ *phiên gõ hiện tại*; trạng thái bật/tắt, Telex/VNI,
//! ngủ đông... nằm trong `settings` nên GUI sửa được ngay lúc đang chạy.

use std::sync::atomic::{AtomicBool, Ordering};
use vncore::{Session, Step};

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
}

impl Default for Runtime {
    fn default() -> Runtime {
        Runtime::new()
    }
}

impl Runtime {
    pub fn new() -> Runtime {
        let s = settings::get();
        let mut session = Session::new(s.method);
        session.set_enabled(s.enabled);
        Runtime {
            session,
            applied: s,
            sleeping: false,
            last_status: String::new(),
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
        if s != self.applied {
            self.applied = s;
        }
    }

    pub fn sleeping(&self) -> bool {
        self.sleeping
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
            self.last_status = if want_sleep {
                "Game fullscreen: tạm ngủ đông (gõ tiếng Anh bình thường)".into()
            } else {
                "Đã bật lại bộ gõ".into()
            };
            return Some(self.last_status.clone());
        }
        None
    }

    fn hotkey(&mut self, c: char) -> Option<Action> {
        let s = match c.to_ascii_lowercase() {
            'v' => settings::update_and_save(|s| s.enabled = !s.enabled),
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
        self.last_status = match c.to_ascii_lowercase() {
            'v' => {
                if s.enabled {
                    "Bật bộ gõ".to_string()
                } else {
                    "Tắt bộ gõ".to_string()
                }
            }
            'm' => format!("Kiểu gõ: {}", s.method.name()),
            _ => format!(
                "Tự ngủ đông khi chơi game: {}",
                if s.auto_sleep { "BẬT" } else { "TẮT" }
            ),
        };
        Some(Action::Swallow)
    }

    /// Xử lý một phím nhấn xuống.
    pub fn on_key(&mut self, ev: KeyEvent) -> Action {
        // Phím tổ hợp Ctrl/Alt không phải để gõ chữ.
        if ev.ctrl || ev.alt {
            if ev.ctrl && ev.alt {
                if let KeyKind::Char(c) = ev.kind {
                    // Chỉ nhận hotkey với các phím xác định: v/m/g/s.
                    // Tránh nhầm AltGr (Ctrl+Alt trên Windows) với phím tắt hệ thống.
                    if matches!(c.to_ascii_lowercase(), 'v' | 'm' | 'g' | 's') {
                        if let Some(a) = self.hotkey(c) {
                            return a;
                        }
                    }
                }
            }
            // AltGr / Ctrl+Alt phím khác: để qua OS, không reset phiên gõ.
            return Action::Pass;
        }

        let s = settings::get();
        self.sync(s);

        if !s.enabled || self.sleeping {
            self.session.reset();
            return Action::Pass;
        }

        match ev.kind {
            KeyKind::Char(c) => match self.session.on_char(c) {
                Step::Pass => Action::Pass,
                Step::Rewrite { backspaces, text } => Action::Rewrite { backspaces, text },
            },
            KeyKind::Backspace => match self.session.on_backspace() {
                // Không còn bộ đệm: để OS xoá ký tự mặc định.
                Step::Pass => Action::Pass,
                // Engine tự đồng bộ lại màn hình (kể cả rewrite rỗng để nuốt phím).
                Step::Rewrite { backspaces, text } => Action::Rewrite { backspaces, text },
            },
            _ => {
                self.session.reset();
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
            "RustKey | {} | {} | tự ngủ đông: {}",
            s.method.name(),
            state,
            if s.auto_sleep { "có" } else { "không" }
        )
    }
}
