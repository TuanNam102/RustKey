//! RustKey core — phần dùng chung cho bản GUI và bản console.
//!
//! - `settings`: cấu hình (bật/tắt, Telex/VNI, ngủ đông khi chơi game) + lưu ra file .ini
//! - `runtime`: bộ xử lý phím (dùng engine vncore)
//! - `platform`: móc bàn phím / dò game fullscreen / khởi động cùng hệ thống

pub mod platform;
pub mod runtime;
pub mod settings;

pub use runtime::{Action, KeyEvent, KeyKind, Runtime};
pub use settings::{Settings, Method};
