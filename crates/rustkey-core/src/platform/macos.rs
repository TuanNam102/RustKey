//! macOS: CGEventTap (chặn được phím) + CGEventKeyboardSetUnicodeString để gõ chữ Việt.
//! Cần cấp quyền Accessibility cho app (System Settings → Privacy & Security → Accessibility).

#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    clippy::missing_safety_doc
)]

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use crate::runtime::{Action, KeyEvent, KeyKind, Runtime, GAME_ACTIVE};

type CFRef = *mut std::ffi::c_void;
type CGEventRef = *mut std::ffi::c_void;
type CGEventTapProxy = *mut std::ffi::c_void;

const CGEventTypeKeyDown: u32 = 10;
const CGEventTypeKeyUp: u32 = 11;
const CGEventTypeFlagsChanged: u32 = 12;

const KCG_KEYCODE: i64 = 9; // kCGKeyboardEventKeycode field
const KCG_KEYBOARD_EVENT_AUTOREPEAT: i64 = 8; // kCGKeyboardEventAutorepeat field
const KCG_EVENT_SOURCE_USER_DATA: i64 = 42; // kCGEventSourceUserData field

/// Dấu đánh vào sự kiện do chính RustKey bơm ra, để tap bỏ qua (tránh vòng lặp).
const RUSTKEY_EVENT_TAG: i64 = 0x5253_544B_4559; // "RSTKEY"

const MASK_SHIFT: u64 = 0x0002_0000;
const MASK_CONTROL: u64 = 0x0004_0000;
const MASK_ALTERNATE: u64 = 0x0008_0000;
const MASK_COMMAND: u64 = 0x0010_0000;

const KCG_HID_EVENT_TAP: u32 = 0;
const KCG_SESSION_EVENT_TAP: u32 = 1;
const KCG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const KCG_TAP_OPTION_DEFAULT: u32 = 0;

const VK_BACKSPACE: u16 = 51;
const VK_RETURN: u16 = 36;
const VK_TAB: u16 = 48;
const VK_SPACE: u16 = 49;
const VK_ESCAPE: u16 = 53;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: unsafe extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut std::ffi::c_void) -> CGEventRef,
        user_info: *mut std::ffi::c_void,
    ) -> CFRef;
    fn CGEventTapEnable(tap: CFRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: i64) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventCreateKeyboardEvent(source: CFRef, virtual_key: u16, key_down: bool) -> CGEventRef;
    fn CGEventKeyboardSetUnicodeString(event: CGEventRef, length: usize, string: *const u16);
    fn CGEventPost(tap: u32, event: CGEventRef);
    fn CGEventSetIntegerValueField(event: CGEventRef, field: i64, value: i64);
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> CFRef;
    fn CGRectMakeWithDictionaryRepresentation(dict: CFRef, rect: *mut CGRect) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(alloc: CFRef, port: CFRef, order: isize) -> CFRef;
    fn CFRunLoopGetCurrent() -> CFRef;
    fn CFRunLoopAddSource(rl: CFRef, source: CFRef, mode: CFRef);
    fn CFRunLoopRun();
    fn CFRelease(cf: CFRef);
    fn CFArrayGetCount(array: CFRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFRef, idx: isize) -> CFRef;
    fn CFDictionaryGetValue(dict: CFRef, key: *const std::ffi::c_void) -> CFRef;
    fn CFStringCreateWithCString(alloc: CFRef, s: *const std::os::raw::c_char, enc: u32) -> CFRef;
    static kCFRunLoopCommonModes: CFRef;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGPoint {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGSize {
    width: f64,
    height: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

static RT: Mutex<Option<Runtime>> = Mutex::new(None);

// ─────────────────────────── bảng phím ───────────────────────────

fn keycode_to_char(kc: u16, shift: bool) -> Option<char> {
    let c = match kc {
        0 => 'a',
        1 => 's',
        2 => 'd',
        3 => 'f',
        4 => 'h',
        5 => 'g',
        6 => 'z',
        7 => 'x',
        8 => 'c',
        9 => 'v',
        11 => 'b',
        12 => 'q',
        13 => 'w',
        14 => 'e',
        15 => 'r',
        16 => 'y',
        17 => 't',
        18 => '1',
        19 => '2',
        20 => '3',
        21 => '4',
        22 => '6',
        23 => '5',
        24 => '=',
        25 => '9',
        26 => '7',
        27 => '-',
        28 => '8',
        29 => '0',
        30 => ']',
        31 => 'o',
        32 => 'u',
        33 => '[',
        34 => 'i',
        35 => 'p',
        37 => 'l',
        38 => 'j',
        39 => '\'',
        40 => 'k',
        41 => ';',
        42 => '\\',
        43 => ',',
        44 => '/',
        45 => 'n',
        46 => 'm',
        47 => '.',
        50 => '`',
        _ => return None,
    };
    Some(if shift { c.to_ascii_uppercase() } else { c })
}

// ─────────────────────────── bơm phím ───────────────────────────

/// Đánh dấu sự kiện là do RustKey tạo ra.
unsafe fn tag_event(event: CGEventRef) {
    if !event.is_null() {
        CGEventSetIntegerValueField(event, KCG_EVENT_SOURCE_USER_DATA, RUSTKEY_EVENT_TAG);
    }
}

unsafe fn send_backspaces(n: usize) {
    for _ in 0..n {
        let down = CGEventCreateKeyboardEvent(std::ptr::null_mut(), VK_BACKSPACE, true);
        tag_event(down);
        CGEventPost(KCG_HID_EVENT_TAP, down);
        let up = CGEventCreateKeyboardEvent(std::ptr::null_mut(), VK_BACKSPACE, false);
        tag_event(up);
        CGEventPost(KCG_HID_EVENT_TAP, up);
        CFRelease(down);
        CFRelease(up);
    }
}

unsafe fn send_text(text: &str) {
    for c in text.chars() {
        let mut buf: [u16; 2] = [0; 2];
        let units: Vec<u16> = char_to_utf16(c, &mut buf);
        let down = CGEventCreateKeyboardEvent(std::ptr::null_mut(), 0, true);
        CGEventKeyboardSetUnicodeString(down, units.len(), units.as_ptr());
        tag_event(down);
        CGEventPost(KCG_HID_EVENT_TAP, down);
        let up = CGEventCreateKeyboardEvent(std::ptr::null_mut(), 0, false);
        CGEventKeyboardSetUnicodeString(up, units.len(), units.as_ptr());
        tag_event(up);
        CGEventPost(KCG_HID_EVENT_TAP, up);
        CFRelease(down);
        CFRelease(up);
    }
}

fn char_to_utf16(c: char, buf: &mut [u16; 2]) -> Vec<u16> {
    let n = c.encode_utf16(buf).len();
    buf[..n].to_vec()
}

// ─────────────────────────── tap ───────────────────────────

unsafe extern "C" fn tap_callback(
    _proxy: CGEventTapProxy,
    type_: u32,
    event: CGEventRef,
    _user: *mut std::ffi::c_void,
) -> CGEventRef {
    if type_ == CGEventTypeFlagsChanged {
        let flags = CGEventGetFlags(event);
        let shift = flags & MASK_SHIFT != 0;
        let ctrl = flags & MASK_CONTROL != 0;
        let alt = flags & MASK_ALTERNATE != 0;
        let cmd = flags & MASK_COMMAND != 0;
        if !cmd {
            let mut guard = match RT.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if let Some(rt) = guard.as_mut() {
                rt.on_modifier(ctrl, shift, alt);
            }
        }
        return event;
    }
    if type_ != CGEventTypeKeyDown {
        return event;
    }

    // Bỏ qua sự kiện do chính RustKey bơm qua CGEventPost (tránh vòng lặp vô hạn).
    if CGEventGetIntegerValueField(event, KCG_EVENT_SOURCE_USER_DATA) == RUSTKEY_EVENT_TAG {
        return event;
    }

    // Bỏ qua key repeat (phím giữ lâu): không xử lý IME, để OS xử lý bình thường.
    if CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_AUTOREPEAT) != 0 {
        return event;
    }

    let kc = CGEventGetIntegerValueField(event, KCG_KEYCODE) as u16;
    let flags = CGEventGetFlags(event);
    let shift = flags & MASK_SHIFT != 0;
    let ctrl = flags & MASK_CONTROL != 0;
    let alt = flags & MASK_ALTERNATE != 0;
    let cmd = flags & MASK_COMMAND != 0;

    // Cmd là phím tắt hệ thống: không can thiệp
    if cmd {
        return event;
    }

    let kind = match kc {
        VK_BACKSPACE => KeyKind::Backspace,
        VK_RETURN => KeyKind::Enter,
        VK_TAB => KeyKind::Tab,
        VK_ESCAPE => KeyKind::Escape,
        VK_SPACE => KeyKind::Char(' '),
        _ => match keycode_to_char(kc, shift) {
            Some(c) => KeyKind::Char(c),
            None => KeyKind::Other,
        },
    };

    let kev = KeyEvent {
        kind,
        ctrl,
        alt,
        shift,
    };

    let action = {
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        match guard.as_mut() {
            Some(rt) => rt.on_key(kev),
            None => Action::Pass,
        }
    };

    match action {
        Action::Pass => event,
        Action::Swallow => std::ptr::null_mut(),
        Action::Rewrite { backspaces, text } => {
            if backspaces > 0 {
                send_backspaces(backspaces);
            }
            if !text.is_empty() {
                send_text(&text);
            }
            std::ptr::null_mut()
        }
    }
}

// ─────────────────────────── dò game fullscreen ───────────────────────────

unsafe fn is_fullscreen() -> bool {
    let main = CGDisplayBounds(CGMainDisplayID());
    // kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements
    let list = CGWindowListCopyWindowInfo(0x1 | 0x10, 0);
    if list.is_null() {
        return false;
    }
    let key = CFStringCreateWithCString(std::ptr::null_mut(), b"kCGWindowBounds".as_ptr() as *const _, 0x0800_0100);
    let count = CFArrayGetCount(list);
    let mut result = false;
    for i in 0..count {
        let dict = CFArrayGetValueAtIndex(list, i);
        if dict.is_null() {
            continue;
        }
        let bounds = CFDictionaryGetValue(dict, key as *const _);
        if bounds.is_null() {
            continue;
        }
        let mut rect = CGRect::default();
        if !CGRectMakeWithDictionaryRepresentation(bounds, &mut rect) {
            continue;
        }
        if rect.size.width >= main.size.width && rect.size.height >= main.size.height {
            result = true;
            break;
        }
    }
    CFRelease(key);
    CFRelease(list);
    result
}

fn watcher() {
    loop {
        thread::sleep(Duration::from_millis(1500));
        let fs = unsafe { is_fullscreen() };
        GAME_ACTIVE.store(fs, std::sync::atomic::Ordering::Relaxed);
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some(rt) = guard.as_mut() {
            if let Some(msg) = rt.poll_game() {
                if !SILENT.load(std::sync::atomic::Ordering::Relaxed) {
                    println!("{}", msg);
                    println!("{}", rt.status_line());
                }
            }
        }
    }
}

// ─────────────────────────── chạy ───────────────────────────

static SILENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe fn install_tap() -> bool {
    let mask: u64 = (1u64 << CGEventTypeKeyDown)
        | (1u64 << CGEventTypeKeyUp)
        | (1u64 << CGEventTypeFlagsChanged);
    let tap = CGEventTapCreate(
        KCG_SESSION_EVENT_TAP,
        KCG_HEAD_INSERT_EVENT_TAP,
        KCG_TAP_OPTION_DEFAULT,
        mask,
        tap_callback,
        std::ptr::null_mut(),
    );
    if tap.is_null() {
        return false;
    }
    let source = CFMachPortCreateRunLoopSource(std::ptr::null_mut(), tap, 0);
    CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
    CGEventTapEnable(tap, true);
    true
}

/// Bản GUI: event tap phải sống trong run loop riêng nên chạy ở luồng phụ.
pub fn start_backend() -> bool {
    SILENT.store(true, std::sync::atomic::Ordering::Relaxed);
    {
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        *guard = Some(Runtime::new());
    }
    thread::spawn(watcher);

    let (tx, rx) = std::sync::mpsc::channel::<bool>();
    thread::spawn(move || unsafe {
        let ok = install_tap();
        let _ = tx.send(ok);
        if ok {
            CFRunLoopRun();
        }
    });
    rx.recv_timeout(Duration::from_secs(5)).unwrap_or(false)
}

pub fn run_console() {
    SILENT.store(false, std::sync::atomic::Ordering::Relaxed);
    println!("RustKey 1.1.0 — bộ gõ tiếng Việt (macOS)");
    println!("{}", Runtime::new().status_line());
    println!("Ctrl+Alt+V bật/tắt · Ctrl+Alt+M Telex/VNI · Ctrl+Alt+G ngủ đông khi chơi game");
    println!("Bản có giao diện: chạy RustKey.app (icon trên thanh menu).");

    unsafe {
        if !AXIsProcessTrusted() {
            println!("\nChưa có quyền Accessibility. Mở System Settings → Privacy & Security → Accessibility, thêm app này rồi chạy lại.");
        }
    }
    if !start_backend() {
        eprintln!("Không tạo được event tap — thiếu quyền Accessibility.");
        return;
    }
    unsafe {
        CFRunLoopRun();
    }
}

// ─────────────────────────── khởi động cùng macOS ───────────────────────────

fn plist_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join("Library/LaunchAgents/com.rustkey.ime.plist"))
}

pub fn autostart_enabled() -> bool {
    plist_path().map(|p| p.exists()).unwrap_or(false)
}

pub fn set_autostart(on: bool) -> bool {
    let path = match plist_path() {
        Some(p) => p,
        None => return false,
    };
    if !on {
        let _ = std::fs::remove_file(&path);
        return true;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "/Applications/RustKey.app".to_string());
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>com.rustkey.ime</string><key>ProgramArguments</key><array><string>{}</string></array><key>RunAtLoad</key><true/></dict></plist>\n",
        exe
    );
    std::fs::write(&path, plist).is_ok()
}

/// Ứng dụng foreground — chưa hỗ trợ trên macOS (dùng cho cấu hình theo ứng dụng).
pub fn foreground_app() -> Option<String> {
    None
}

