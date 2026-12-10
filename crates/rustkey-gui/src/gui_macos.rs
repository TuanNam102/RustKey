//! RustKey GUI — bản macOS: icon trên thanh menu + bảng cài đặt native (AppKit).
//!
//! Dùng AppKit trực tiếp qua Objective-C runtime, không cần crate ngoài.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::Mutex;

use rustkey_core::platform;
use rustkey_core::settings::{self, Encoding, Method, Settings, SwitchKey, ToneStyle};

type Id = *mut c_void;
type Sel = *mut c_void;

#[link(name = "objc")]
extern "C" {
    fn objc_msgSend();
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_getClass(name: *const c_char) -> Id;
    fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
    fn objc_registerClassPair(cls: Id);
    fn class_addMethod(cls: Id, name: Sel, imp: *const c_void, types: *const c_char) -> bool;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {
    fn NSApplicationLoad() -> bool;
}

fn sel(name: &str) -> Sel {
    let c = CString::new(name).unwrap();
    unsafe { sel_registerName(c.as_ptr()) }
}

fn class(name: &str) -> Id {
    let c = CString::new(name).unwrap();
    unsafe { objc_getClass(c.as_ptr()) }
}

// ─────────────────────────── gọi Objective-C có kiểu ───────────────────────────

unsafe fn send0(recv: Id, name: &str) -> Id {
    let f: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name))
}

unsafe fn send_id(recv: Id, name: &str, a: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a)
}

unsafe fn send_void_id(recv: Id, name: &str, a: Id) {
    let f: unsafe extern "C" fn(Id, Sel, Id) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a)
}

unsafe fn send_void_sel(recv: Id, name: &str, a: Sel) {
    let f: unsafe extern "C" fn(Id, Sel, Sel) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a)
}

unsafe fn send_void_long(recv: Id, name: &str, a: i64) {
    let f: unsafe extern "C" fn(Id, Sel, i64) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a);
}

unsafe fn send_void_bool(recv: Id, name: &str, a: bool) {
    let f: unsafe extern "C" fn(Id, Sel, i8) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), if a { 1 } else { 0 });
}

unsafe fn send_i64(recv: Id, name: &str) -> i64 {
    let f: unsafe extern "C" fn(Id, Sel) -> i64 = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name))
}

unsafe fn send_id_f64(recv: Id, name: &str, a: f64) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a)
}

unsafe fn send_init_menu_item(recv: Id, name: &str, title: Id, action: Sel, key: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Sel, Id) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), title, action, key)
}

unsafe fn send_timer(recv: Id, name: &str, interval: f64, target: Id, s: Sel) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64, Id, Sel, Id, i8) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), interval, target, s, std::ptr::null_mut(), 1)
}

unsafe fn nsstring(s: &str) -> Id {
    let c = CString::new(s).unwrap();
    let cls = class("NSString");
    let f: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(cls, sel("stringWithUTF8String:"), c.as_ptr())
}

unsafe fn nsstring_to_string(s: Id) -> String {
    if s.is_null() {
        return String::new();
    }
    let f: unsafe extern "C" fn(Id, Sel) -> *const c_char =
        std::mem::transmute(objc_msgSend as *const ());
    let p = f(s, sel("UTF8String"));
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

// ─────────────────────────── hình học AppKit ───────────────────────────

#[repr(C)]
#[derive(Clone, Copy)]
struct NSRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[repr(C)]
struct NSSize {
    w: f64,
    h: f64,
}

const CONTENT_W: f64 = 520.0;
const CONTENT_H: f64 = 424.0;

/// Đổi toạ độ "tính từ trên xuống" (kiểu Win32) sang gốc dưới-trái của AppKit.
fn r(x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect {
        x,
        y: CONTENT_H - top - h,
        w,
        h,
    }
}

unsafe fn send_rect(recv: Id, name: &str, rect: NSRect) {
    let f: unsafe extern "C" fn(Id, Sel, NSRect) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), rect);
}

unsafe fn send_size(recv: Id, name: &str, size: NSSize) {
    let f: unsafe extern "C" fn(Id, Sel, NSSize) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), size);
}

unsafe fn alloc_init(cls: Id) -> Id {
    let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    let init: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    init(alloc(cls, sel("alloc")), sel("init"))
}

unsafe fn alloc_rect(cls: Id, rect: NSRect) -> Id {
    let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    let init: unsafe extern "C" fn(Id, Sel, NSRect) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    init(alloc(cls, sel("alloc")), sel("initWithFrame:"), rect)
}

unsafe fn alloc_rect_pulls_down(cls: Id, rect: NSRect) -> Id {
    let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    let init: unsafe extern "C" fn(Id, Sel, NSRect, i8) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    init(
        alloc(cls, sel("alloc")),
        sel("initWithFrame:pullsDown:"),
        rect,
        0,
    )
}

unsafe fn make_window(rect: NSRect, style: u64) -> Id {
    let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
    let init: unsafe extern "C" fn(Id, Sel, NSRect, u64, u64, i8) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    init(
        alloc(class("NSWindow"), sel("alloc")),
        sel("initWithContentRect:styleMask:backing:defer:"),
        rect,
        style,
        2, // NSBackingStoreBuffered
        0,
    )
}

unsafe fn make_button(title: &str, target: Id, action: &str) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Id, Sel) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(
        class("NSButton"),
        sel("buttonWithTitle:target:action:"),
        nsstring(title),
        target,
        sel(action),
    )
}

fn t(vi: bool, vi_text: &'static str, en_text: &'static str) -> &'static str {
    if vi {
        vi_text
    } else {
        en_text
    }
}

fn encoding_label(e: Encoding, vi: bool) -> &'static str {
    match e {
        Encoding::Unicode => "Unicode",
        Encoding::UnicodeCompound => t(vi, "Unicode tổ hợp", "Unicode Compound"),
        Encoding::Viqr => "VIQR",
    }
}

fn tone_label(style: ToneStyle, vi: bool) -> &'static str {
    match style {
        ToneStyle::Traditional => t(vi, "Cổ điển", "Traditional"),
        ToneStyle::Modern => t(vi, "Kiểu mới", "Modern"),
    }
}

// ─────────────────────────── trạng thái menu ───────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Enabled,
    Telex,
    Vni,
    Sleep,
    Autostart,
    OpenSettings,
    Quit,
}

static ITEMS: Mutex<Vec<(usize, Item)>> = Mutex::new(Vec::new());
static STATUS_ITEM: Mutex<usize> = Mutex::new(0);
static TARGET: Mutex<usize> = Mutex::new(0);

fn remember(item: Id, kind: Item) {
    let mut g = match ITEMS.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    g.push((item as usize, kind));
}

fn target() -> Id {
    match TARGET.lock() {
        Ok(g) => *g as Id,
        Err(p) => *p.into_inner() as Id,
    }
}

/// Cập nhật dấu tick + chữ trên thanh menu theo cấu hình hiện tại.
fn refresh() {
    let s = settings::get();
    let g = match ITEMS.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    for (ptr, kind) in g.iter() {
        let item = *ptr as Id;
        if item.is_null() {
            continue;
        }
        let on = match kind {
            Item::Enabled => s.enabled,
            Item::Telex => s.method == Method::Telex,
            Item::Vni => s.method == Method::Vni,
            Item::Sleep => s.auto_sleep,
            Item::Autostart => s.autostart,
            Item::OpenSettings | Item::Quit => false,
        };
        unsafe { send_void_long(item, "setState:", if on { 1 } else { 0 }) };
    }
    drop(g);

    // Chữ/tooltip cho icon trên thanh menu
    let status = match STATUS_ITEM.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    };
    if status != 0 {
        unsafe {
            let item = status as Id;
            let button = send0(item, "button");
            if !button.is_null() {
                let title = if s.enabled { "V" } else { "E" };
                send_void_id(button, "setTitle:", nsstring(title));
                let tip = format!(
                    "RustKey · {} · {}",
                    s.method.name(),
                    if s.enabled {
                        "tiếng Việt (bật)"
                    } else {
                        "tiếng Anh (tắt)"
                    }
                );
                send_void_id(button, "setToolTip:", nsstring(&tip));
            }
        }
    }
}

fn clicked(kind: Item) {
    match kind {
        Item::Enabled => {
            settings::update_and_save(|s| s.enabled = !s.enabled);
        }
        Item::Telex => {
            settings::update_and_save(|s| s.method = Method::Telex);
        }
        Item::Vni => {
            settings::update_and_save(|s| s.method = Method::Vni);
        }
        Item::Sleep => {
            settings::update_and_save(|s| s.auto_sleep = !s.auto_sleep);
        }
        Item::Autostart => {
            let on = !settings::get().autostart;
            platform::set_autostart(on);
            settings::update_and_save(|s| s.autostart = on);
        }
        Item::OpenSettings => unsafe { show_window() },
        Item::Quit => std::process::exit(0),
    }
    refresh();
}

// ─────────────────────────── bảng cài đặt ───────────────────────────

struct TextEntry {
    ptr: usize,
    is_title: bool,
    vi: &'static str,
    en: &'static str,
}

struct WindowUi {
    window: usize,
    checks: Vec<(usize, i64)>,
    popups: Vec<(usize, i64)>,
    shortcuts_off: usize,
    texts: Vec<TextEntry>,
}

static UI: Mutex<Option<WindowUi>> = Mutex::new(None);
static SC_WINDOW: Mutex<usize> = Mutex::new(0);
static SC_TEXT: Mutex<usize> = Mutex::new(0);

fn with_ui<R>(f: impl FnOnce(&mut WindowUi) -> R) -> Option<R> {
    let mut guard = match UI.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    guard.as_mut().map(f)
}

fn ui_window() -> usize {
    match UI.lock() {
        Ok(g) => g.as_ref().map(|u| u.window).unwrap_or(0),
        Err(p) => p.into_inner().as_ref().map(|u| u.window).unwrap_or(0),
    }
}

unsafe fn set_title(texts: &mut Vec<TextEntry>, ptr: Id, vi: bool, a: &'static str, b: &'static str) {
    send_void_id(ptr, "setTitle:", nsstring(t(vi, a, b)));
    texts.push(TextEntry {
        ptr: ptr as usize,
        is_title: true,
        vi: a,
        en: b,
    });
}

unsafe fn set_label(
    texts: &mut Vec<TextEntry>,
    ptr: Id,
    _vi: bool,
    a: &'static str,
    b: &'static str,
) {
    // Nội dung đặt sẵn ở nơi tạo; chỉ ghi nhận để dịch lại.
    texts.push(TextEntry {
        ptr: ptr as usize,
        is_title: false,
        vi: a,
        en: b,
    });
}

unsafe fn make_box(content: Id, rect: NSRect, font: Id) -> Id {
    let b = alloc_rect(class("NSBox"), rect);
    send_void_id(b, "setTitleFont:", font);
    send_void_long(b, "setTitlePosition:", 2); // NSAtTop
    send_void_long(b, "setBorderType:", 1); // NSLineBorder
    send_void_id(content, "addSubview:", b);
    b
}

unsafe fn make_check(content: Id, rect: NSRect, tag: i64, tg: Id, font: Id) -> Id {
    let b = make_button("", tg, "onCheck:");
    send_void_long(b, "setButtonType:", 3); // NSSwitchButton
    send_void_id(b, "setFont:", font);
    send_rect(b, "setFrame:", rect);
    send_void_long(b, "setTag:", tag);
    send_void_id(content, "addSubview:", b);
    b
}

unsafe fn make_push(content: Id, rect: NSRect, tag: i64, tg: Id, font: Id) -> Id {
    let b = make_button("", tg, "onButton:");
    send_void_id(b, "setFont:", font);
    send_rect(b, "setFrame:", rect);
    send_void_long(b, "setTag:", tag);
    send_void_id(content, "addSubview:", b);
    b
}

unsafe fn make_label(content: Id, rect: NSRect, font: Id, text: &str) -> Id {
    let l = send_id(class("NSTextField"), "labelWithString:", nsstring(text));
    send_void_id(l, "setFont:", font);
    send_rect(l, "setFrame:", rect);
    send_void_id(content, "addSubview:", l);
    l
}

unsafe fn make_wrap_label(content: Id, rect: NSRect, font: Id, text: &str) -> Id {
    let l = send_id(
        class("NSTextField"),
        "wrappingLabelWithString:",
        nsstring(text),
    );
    send_void_id(l, "setFont:", font);
    send_rect(l, "setFrame:", rect);
    send_void_id(content, "addSubview:", l);
    l
}

unsafe fn make_popup(content: Id, rect: NSRect, tag: i64, tg: Id, font: Id) -> Id {
    let p = alloc_rect_pulls_down(class("NSPopUpButton"), rect);
    send_void_id(p, "setFont:", font);
    send_void_long(p, "setTag:", tag);
    send_void_id(p, "setTarget:", tg);
    send_void_sel(p, "setAction:", sel("onPopup:"));
    send_void_id(content, "addSubview:", p);
    p
}

unsafe fn fill_popup(p: Id, items: &[&str], selected: i64) {
    send0(p, "removeAllItems");
    for item in items {
        send_void_id(p, "addItemWithTitle:", nsstring(item));
    }
    send_void_long(p, "selectItemAtIndex:", selected);
}

unsafe fn build_window() {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let tg = target();

    let win = make_window(
        NSRect {
            x: 0.0,
            y: 0.0,
            w: CONTENT_W,
            h: CONTENT_H,
        },
        1 | 2 | 4, // titled | closable | miniaturizable
    );
    send_void_bool(win, "setReleasedWhenClosed:", false);
    send_void_id(
        win,
        "setTitle:",
        nsstring(t(
            vi,
            "RustKey — Bộ gõ tiếng Việt",
            "RustKey — Vietnamese Input Method",
        )),
    );

    let content = send0(win, "contentView");
    let font = send_id_f64(class("NSFont"), "systemFontOfSize:", 12.0);
    let bold = send_id_f64(class("NSFont"), "boldSystemFontOfSize:", 12.0);
    let small = send_id_f64(class("NSFont"), "systemFontOfSize:", 11.0);

    let mut texts: Vec<TextEntry> = Vec::new();
    let mut checks: Vec<(usize, i64)> = Vec::new();
    let mut popups: Vec<(usize, i64)> = Vec::new();

    // ── Cột trái: Bộ gõ ────────────────────────────────────────────────
    let g1 = make_box(content, r(12.0, 12.0, 244.0, 148.0), bold);
    set_title(&mut texts, g1, vi, "Bộ gõ", "Input");

    let chk_enabled = make_check(content, r(24.0, 30.0, 220.0, 20.0), 10, tg, font);
    set_title(
        &mut texts,
        chk_enabled,
        vi,
        "Bật bộ gõ tiếng Việt",
        "Enable Vietnamese input",
    );
    checks.push((chk_enabled as usize, 10));

    let l_enc = make_label(content, r(24.0, 58.0, 80.0, 18.0), font, t(vi, "Bảng mã:", "Encoding:"));
    set_label(&mut texts, l_enc, vi, "Bảng mã:", "Encoding:");
    let enc_items: Vec<&str> = Encoding::all()
        .iter()
        .map(|&e| encoding_label(e, vi))
        .collect();
    let enc_sel = Encoding::all()
        .iter()
        .position(|&e| e == s.encoding)
        .unwrap_or(0) as i64;
    let cmb_enc = make_popup(content, r(106.0, 54.0, 138.0, 24.0), 30, tg, font);
    fill_popup(cmb_enc, &enc_items, enc_sel);
    popups.push((cmb_enc as usize, 30));

    let l_method = make_label(content, r(24.0, 86.0, 80.0, 18.0), font, t(vi, "Kiểu gõ:", "Method:"));
    set_label(&mut texts, l_method, vi, "Kiểu gõ:", "Method:");
    let method_sel = if s.method == Method::Vni { 1 } else { 0 };
    let cmb_method = make_popup(content, r(106.0, 82.0, 138.0, 24.0), 31, tg, font);
    fill_popup(
        cmb_method,
        &[Method::Telex.name(), Method::Vni.name()],
        method_sel,
    );
    popups.push((cmb_method as usize, 31));

    let l_switch = make_label(content, r(24.0, 114.0, 80.0, 18.0), font, t(vi, "Phím chuyển:", "Switch key:"));
    set_label(&mut texts, l_switch, vi, "Phím chuyển:", "Switch key:");
    let switch_sel = SwitchKey::all()
        .iter()
        .position(|&k| k == s.switch_key)
        .unwrap_or(0) as i64;
    let cmb_switch = make_popup(content, r(106.0, 110.0, 138.0, 24.0), 32, tg, font);
    fill_popup(
        cmb_switch,
        &[
            SwitchKey::CtrlAltV.name(),
            SwitchKey::CtrlAltSpace.name(),
            SwitchKey::AltZ.name(),
        ],
        switch_sel,
    );
    popups.push((cmb_switch as usize, 32));

    // ── Cột trái: Tuỳ chọn khác ───────────────────────────────────────
    let g2 = make_box(content, r(12.0, 168.0, 244.0, 204.0), bold);
    set_title(&mut texts, g2, vi, "Tuỳ chọn khác", "Other options");

    let l_tone = make_label(content, r(24.0, 190.0, 100.0, 18.0), font, t(vi, "Đặt dấu thanh:", "Tone placement:"));
    set_label(&mut texts, l_tone, vi, "Đặt dấu thanh:", "Tone placement:");
    let tone_sel = if s.tone_style == ToneStyle::Modern { 1 } else { 0 };
    let cmb_tone = make_popup(content, r(126.0, 186.0, 118.0, 24.0), 33, tg, font);
    fill_popup(
        cmb_tone,
        &[
            tone_label(ToneStyle::Traditional, vi),
            tone_label(ToneStyle::Modern, vi),
        ],
        tone_sel,
    );
    popups.push((cmb_tone as usize, 33));

    let chk_free = make_check(content, r(24.0, 216.0, 220.0, 20.0), 11, tg, font);
    set_title(
        &mut texts,
        chk_free,
        vi,
        "Cho phép gõ tự do",
        "Allow free typing",
    );
    checks.push((chk_free as usize, 11));

    let chk_spell = make_check(content, r(24.0, 242.0, 220.0, 20.0), 12, tg, font);
    set_title(
        &mut texts,
        chk_spell,
        vi,
        "Kiểm tra chính tả",
        "Check spelling",
    );
    checks.push((chk_spell as usize, 12));

    let chk_auto = make_check(content, r(24.0, 268.0, 220.0, 20.0), 13, tg, font);
    set_title(
        &mut texts,
        chk_auto,
        vi,
        "Tự động sửa lỗi gõ",
        "Auto-fix typos",
    );
    checks.push((chk_auto as usize, 13));

    let chk_clip = make_check(content, r(24.0, 294.0, 220.0, 20.0), 14, tg, font);
    set_title(
        &mut texts,
        chk_clip,
        vi,
        "Chuyển Clipboard sang Unicode",
        "Convert clipboard to Unicode",
    );
    checks.push((chk_clip as usize, 14));

    let chk_notify = make_check(content, r(24.0, 320.0, 220.0, 20.0), 15, tg, font);
    set_title(
        &mut texts,
        chk_notify,
        vi,
        "Hiện thông báo khi đổi chế độ",
        "Show mode notifications",
    );
    checks.push((chk_notify as usize, 15));

    let chk_warn = make_check(content, r(24.0, 346.0, 220.0, 20.0), 16, tg, font);
    set_title(
        &mut texts,
        chk_warn,
        vi,
        "Cảnh báo khi chuyển ngôn ngữ",
        "Warn on language switch",
    );
    checks.push((chk_warn as usize, 16));

    // ── Cột phải: Gõ tắt ──────────────────────────────────────────────
    let g3 = make_box(content, r(264.0, 12.0, 244.0, 110.0), bold);
    set_title(&mut texts, g3, vi, "Gõ tắt", "Text shortcuts");

    let chk_sc = make_check(content, r(276.0, 32.0, 220.0, 20.0), 17, tg, font);
    set_title(
        &mut texts,
        chk_sc,
        vi,
        "Cho phép gõ tắt",
        "Enable text shortcuts",
    );
    checks.push((chk_sc as usize, 17));

    let chk_sc_off = make_check(content, r(276.0, 58.0, 220.0, 20.0), 18, tg, font);
    set_title(
        &mut texts,
        chk_sc_off,
        vi,
        "Gõ tắt cả khi tắt tiếng Việt",
        "Shortcuts even when Vietnamese is off",
    );
    checks.push((chk_sc_off as usize, 18));

    let btn_sc = make_push(content, r(276.0, 84.0, 130.0, 24.0), 103, tg, font);
    set_title(&mut texts, btn_sc, vi, "Bảng gõ tắt…", "Shortcut table…");

    // ── Cột phải: Hệ thống ────────────────────────────────────────────
    let g4 = make_box(content, r(264.0, 130.0, 244.0, 242.0), bold);
    set_title(&mut texts, g4, vi, "Hệ thống", "System");

    let chk_start = make_check(content, r(276.0, 150.0, 220.0, 20.0), 19, tg, font);
    set_title(
        &mut texts,
        chk_start,
        vi,
        "Hiện hội thoại khi khởi động",
        "Show dialog on startup",
    );
    checks.push((chk_start as usize, 19));

    let chk_autostart = make_check(content, r(276.0, 176.0, 220.0, 20.0), 20, tg, font);
    set_title(
        &mut texts,
        chk_autostart,
        vi,
        "Khởi động cùng macOS",
        "Start with macOS",
    );
    checks.push((chk_autostart as usize, 20));

    let chk_perapp = make_check(content, r(276.0, 202.0, 220.0, 20.0), 21, tg, font);
    set_title(
        &mut texts,
        chk_perapp,
        vi,
        "Ghi nhớ theo ứng dụng",
        "Remember per application",
    );
    checks.push((chk_perapp as usize, 21));

    let chk_vi = make_check(content, r(276.0, 228.0, 220.0, 20.0), 22, tg, font);
    set_title(
        &mut texts,
        chk_vi,
        vi,
        "Giao diện tiếng Việt",
        "Vietnamese interface",
    );
    checks.push((chk_vi as usize, 22));

    let chk_sleep = make_check(content, r(276.0, 254.0, 220.0, 20.0), 23, tg, font);
    set_title(
        &mut texts,
        chk_sleep,
        vi,
        "Ngủ đông khi chơi game",
        "Sleep when a game is fullscreen",
    );
    checks.push((chk_sleep as usize, 23));

    let note_vi = "Phím tắt:\nCtrl+Alt+M — đổi Telex/VNI\nCtrl+Alt+G — ngủ đông khi chơi game\nCtrl+Alt+S — mở bảng cài đặt";
    let note_en = "Hotkeys:\nCtrl+Alt+M — Telex/VNI\nCtrl+Alt+G — game sleep\nCtrl+Alt+S — open settings";
    let note = make_wrap_label(content, r(276.0, 284.0, 220.0, 74.0), small, t(vi, note_vi, note_en));
    set_label(&mut texts, note, vi, note_vi, note_en);

    // ── Nút dưới cùng ─────────────────────────────────────────────────
    let btn_help = make_push(content, r(12.0, 384.0, 72.0, 28.0), 100, tg, font);
    set_title(&mut texts, btn_help, vi, "Trợ giúp", "Help");
    let btn_about = make_push(content, r(90.0, 384.0, 84.0, 28.0), 101, tg, font);
    set_title(&mut texts, btn_about, vi, "Giới thiệu", "About");
    let btn_defaults = make_push(content, r(180.0, 384.0, 80.0, 28.0), 102, tg, font);
    set_title(&mut texts, btn_defaults, vi, "Mặc định", "Defaults");
    let btn_min = make_push(content, r(264.0, 384.0, 84.0, 28.0), 104, tg, font);
    set_title(&mut texts, btn_min, vi, "Thu nhỏ", "Minimize");
    let btn_close = make_push(content, r(354.0, 384.0, 76.0, 28.0), 105, tg, font);
    set_title(&mut texts, btn_close, vi, "Đóng", "Close");
    let btn_exit = make_push(content, r(436.0, 384.0, 72.0, 28.0), 106, tg, bold);
    set_title(&mut texts, btn_exit, vi, "Thoát", "Exit");

    match UI.lock() {
        Ok(mut g) => {
            *g = Some(WindowUi {
                window: win as usize,
                checks,
                popups,
                shortcuts_off: chk_sc_off as usize,
                texts,
            })
        }
        Err(p) => {
            *p.into_inner() = Some(WindowUi {
                window: win as usize,
                checks,
                popups,
                shortcuts_off: chk_sc_off as usize,
                texts,
            })
        }
    }

    sync_window();
    send0(win, "center");
    bring_to_front(win);
}

unsafe fn bring_to_front(win: Id) {
    let app = send0(class("NSApplication"), "sharedApplication");
    send_void_bool(app, "activateIgnoringOtherApps:", true);
    send_void_id(win, "makeKeyAndOrderFront:", std::ptr::null_mut());
}

unsafe fn show_window() {
    let existing = ui_window();
    if existing != 0 {
        sync_window();
        bring_to_front(existing as Id);
    } else {
        build_window();
    }
}

unsafe fn hide_window() {
    let existing = ui_window();
    if existing != 0 {
        send_void_id(existing as Id, "orderOut:", std::ptr::null_mut());
    }
}

unsafe fn sync_window() {
    let s = settings::get();
    with_ui(|u| {
        for (ptr, tag) in u.checks.iter() {
            let on = match tag {
                10 => s.enabled,
                11 => s.free_typing,
                12 => s.spell_check,
                13 => s.auto_correct,
                14 => s.clipboard_unicode,
                15 => s.notify,
                16 => s.warn_switch,
                17 => s.shortcuts_enabled,
                18 => s.shortcuts_when_off,
                19 => s.show_on_start,
                20 => s.autostart,
                21 => s.per_app,
                22 => s.vietnamese_ui,
                23 => s.auto_sleep,
                _ => false,
            };
            send_void_long(*ptr as Id, "setState:", if on { 1 } else { 0 });
        }
        for (ptr, tag) in u.popups.iter() {
            let index = match tag {
                30 => Encoding::all()
                    .iter()
                    .position(|&e| e == s.encoding)
                    .unwrap_or(0) as i64,
                31 => {
                    if s.method == Method::Vni {
                        1
                    } else {
                        0
                    }
                }
                32 => SwitchKey::all()
                    .iter()
                    .position(|&k| k == s.switch_key)
                    .unwrap_or(0) as i64,
                33 => {
                    if s.tone_style == ToneStyle::Modern {
                        1
                    } else {
                        0
                    }
                }
                _ => 0,
            };
            send_void_long(*ptr as Id, "selectItemAtIndex:", index);
        }
        send_void_bool(
            u.shortcuts_off as Id,
            "setEnabled:",
            s.shortcuts_enabled,
        );
    });
}

unsafe fn retranslate() {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    with_ui(|u| {
        let win = u.window as Id;
        send_void_id(
            win,
            "setTitle:",
            nsstring(t(
                vi,
                "RustKey — Bộ gõ tiếng Việt",
                "RustKey — Vietnamese Input Method",
            )),
        );
        for entry in u.texts.iter() {
            let ptr = entry.ptr as Id;
            let value = t(vi, entry.vi, entry.en);
            if entry.is_title {
                send_void_id(ptr, "setTitle:", nsstring(value));
            } else {
                send_void_id(ptr, "setStringValue:", nsstring(value));
            }
        }
        for (ptr, tag) in u.popups.iter() {
            let p = *ptr as Id;
            match tag {
                30 => {
                    let items: Vec<&str> = Encoding::all()
                        .iter()
                        .map(|&e| encoding_label(e, vi))
                        .collect();
                    fill_popup(
                        p,
                        &items,
                        Encoding::all()
                            .iter()
                            .position(|&e| e == s.encoding)
                            .unwrap_or(0) as i64,
                    );
                }
                31 => fill_popup(
                    p,
                    &[Method::Telex.name(), Method::Vni.name()],
                    if s.method == Method::Vni { 1 } else { 0 },
                ),
                32 => fill_popup(
                    p,
                    &[
                        SwitchKey::CtrlAltV.name(),
                        SwitchKey::CtrlAltSpace.name(),
                        SwitchKey::AltZ.name(),
                    ],
                    SwitchKey::all()
                        .iter()
                        .position(|&k| k == s.switch_key)
                        .unwrap_or(0) as i64,
                ),
                33 => fill_popup(
                    p,
                    &[
                        tone_label(ToneStyle::Traditional, vi),
                        tone_label(ToneStyle::Modern, vi),
                    ],
                    if s.tone_style == ToneStyle::Modern {
                        1
                    } else {
                        0
                    },
                ),
                _ => {}
            }
        }
    });
}

/// Đọc trạng thái các ô điều khiển → lưu cấu hình.
unsafe fn apply_settings() {
    let (checks, popups) = match with_ui(|u| (u.checks.clone(), u.popups.clone())) {
        Some(v) => v,
        None => return,
    };

    let old = settings::get();
    let mut s = old;

    for (ptr, tag) in checks.iter() {
        let on = send_i64(*ptr as Id, "state") == 1;
        match tag {
            10 => s.enabled = on,
            11 => s.free_typing = on,
            12 => s.spell_check = on,
            13 => s.auto_correct = on,
            14 => s.clipboard_unicode = on,
            15 => s.notify = on,
            16 => s.warn_switch = on,
            17 => s.shortcuts_enabled = on,
            18 => s.shortcuts_when_off = on,
            19 => s.show_on_start = on,
            20 => s.autostart = on,
            21 => s.per_app = on,
            22 => s.vietnamese_ui = on,
            23 => s.auto_sleep = on,
            _ => {}
        }
    }

    for (ptr, tag) in popups.iter() {
        let index = send_i64(*ptr as Id, "indexOfSelectedItem").max(0) as usize;
        match tag {
            30 => {
                s.encoding = *Encoding::all().get(index).unwrap_or(&Encoding::Unicode);
            }
            31 => {
                s.method = if index == 1 { Method::Vni } else { Method::Telex };
            }
            32 => {
                s.switch_key = *SwitchKey::all().get(index).unwrap_or(&SwitchKey::CtrlAltV);
            }
            33 => {
                s.tone_style = if index == 1 {
                    ToneStyle::Modern
                } else {
                    ToneStyle::Traditional
                };
            }
            _ => {}
        }
    }

    if s.autostart != old.autostart {
        platform::set_autostart(s.autostart);
    }
    if s != old {
        settings::set(s);
        if let Err(e) = s.save() {
            eprintln!("RustKey: không lưu cấu hình: {e}");
        }
        if s.vietnamese_ui != old.vietnamese_ui {
            retranslate();
        }
    }
    sync_window();
    refresh();
}

unsafe fn reset_defaults() {
    let old = settings::get();
    let s = Settings::default();
    if old.autostart {
        platform::set_autostart(false);
    }
    settings::set(s);
    if let Err(e) = s.save() {
        eprintln!("RustKey: không lưu cấu hình: {e}");
    }
    retranslate();
    sync_window();
    refresh();
}

unsafe fn alert(title: &str, body: &str) {
    let a = alloc_init(class("NSAlert"));
    send_void_id(a, "setMessageText:", nsstring(title));
    send_void_id(a, "setInformativeText:", nsstring(body));
    send_void_id(a, "addButtonWithTitle:", nsstring("OK"));
    let _ = send_i64(a, "runModal");
}

unsafe fn show_help() {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let body = if vi {
        format!(
            "• Bật/tắt tiếng Việt: {}\n\
             • Đổi Telex/VNI: Ctrl+Alt+M\n\
             • Bật/tắt ngủ đông khi chơi game: Ctrl+Alt+G\n\
             • Mở bảng cài đặt: Ctrl+Alt+S\n\
             • Nháy chuột vào biểu tượng V trên thanh menu để mở menu nhanh.\n\n\
             Bảng mã:\n\
             • Unicode — dùng cho hầu hết ứng dụng hiện đại.\n\
             • Unicode tổ hợp — cho phần mềm cũ cần dấu rời.\n\
             • VIQR — dạng gõ ASCII.\n\n\
             Gõ tắt: bật “Cho phép gõ tắt”, mở “Bảng gõ tắt…”, mỗi dòng nhập dạng:\n\
             \x20   tắt=nội dung\n\
             Ví dụ: vn=Việt Nam",
            s.switch_key.name()
        )
    } else {
        format!(
            "• Toggle Vietnamese: {}\n\
             • Switch Telex/VNI: Ctrl+Alt+M\n\
             • Toggle game sleep: Ctrl+Alt+G\n\
             • Open settings: Ctrl+Alt+S\n\
             • Click the V icon in the menu bar for the quick menu.\n\n\
             Encodings:\n\
             • Unicode — for modern applications.\n\
             • Unicode Compound — for legacy software that expects separate marks.\n\
             • VIQR — plain ASCII input.\n\n\
             Text shortcuts: enable “Enable text shortcuts”, open “Shortcut table…”, one entry per line:\n\
             \x20   key=text\n\
             Example: vn=Viet Nam",
            s.switch_key.name()
        )
    };
    alert(t(vi, "Trợ giúp RustKey", "RustKey Help"), &body);
}

unsafe fn show_about() {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let body = if vi {
        format!(
            "RustKey 1.1.0\n\
             Bộ gõ tiếng Việt mã nguồn mở, viết bằng Rust.\n\n\
             • Engine Telex/VNI dùng chung vncore.\n\
             • Giao diện native AppKit, không phụ thuộc thư viện ngoài.\n\
             • Bảng mã: Unicode, Unicode tổ hợp, VIQR.\n\
             • Cấu hình: {}\n\n\
             Phím tắt: {} · Ctrl+Alt+M · Ctrl+Alt+G · Ctrl+Alt+S",
            settings::config_path().display(),
            s.switch_key.name()
        )
    } else {
        format!(
            "RustKey 1.1.0\n\
             Open-source Vietnamese input method written in Rust.\n\n\
             • Shared Telex/VNI engine (vncore).\n\
             • Native AppKit interface with no external UI dependencies.\n\
             • Encodings: Unicode, Unicode Compound, VIQR.\n\
             • Configuration: {}\n\n\
             Hotkeys: {} · Ctrl+Alt+M · Ctrl+Alt+G · Ctrl+Alt+S",
            settings::config_path().display(),
            s.switch_key.name()
        )
    };
    alert(t(vi, "Giới thiệu RustKey", "About RustKey"), &body);
}

// ─────────────────────────── bảng gõ tắt ───────────────────────────

fn sc_window() -> usize {
    match SC_WINDOW.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    }
}

fn sc_text() -> usize {
    match SC_TEXT.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    }
}

fn set_sc_window(v: usize) {
    match SC_WINDOW.lock() {
        Ok(mut g) => *g = v,
        Err(p) => *p.into_inner() = v,
    }
}

fn set_sc_text(v: usize) {
    match SC_TEXT.lock() {
        Ok(mut g) => *g = v,
        Err(p) => *p.into_inner() = v,
    }
}

unsafe fn shortcuts_text() -> String {
    let mut text = String::new();
    for (key, value) in settings::shortcuts() {
        text.push_str(&key);
        text.push('=');
        text.push_str(&value);
        text.push('\n');
    }
    text
}

unsafe fn open_shortcuts() {
    let existing = sc_window();
    if existing != 0 {
        let tv = sc_text() as Id;
        if !tv.is_null() {
            send_void_id(tv, "setString:", nsstring(&shortcuts_text()));
        }
        bring_to_front(existing as Id);
        return;
    }

    let s = settings::get();
    let vi = s.vietnamese_ui;
    let tg = target();
    let win = make_window(
        NSRect {
            x: 0.0,
            y: 0.0,
            w: 460.0,
            h: 344.0,
        },
        1 | 2 | 4,
    );
    send_void_bool(win, "setReleasedWhenClosed:", false);
    send_void_id(
        win,
        "setTitle:",
        nsstring(t(
            vi,
            "Bảng gõ tắt — RustKey",
            "Text shortcuts — RustKey",
        )),
    );

    let content = send0(win, "contentView");
    let font = send_id_f64(class("NSFont"), "systemFontOfSize:", 12.0);
    let bold = send_id_f64(class("NSFont"), "boldSystemFontOfSize:", 12.0);
    let small = send_id_f64(class("NSFont"), "systemFontOfSize:", 11.0);

    make_wrap_label(
        content,
        NSRect {
            x: 12.0,
            y: 344.0 - 10.0 - 34.0,
            w: 436.0,
            h: 34.0,
        },
        small,
        t(
            vi,
            "Mỗi dòng nhập dạng: từ-không-dấu=nội dung. Ví dụ: vn=Việt Nam",
            "One entry per line: key=text. Example: vn=Viet Nam",
        ),
    );

    let scroll_rect = NSRect {
        x: 12.0,
        y: 344.0 - 48.0 - 240.0,
        w: 436.0,
        h: 240.0,
    };
    let scroll = alloc_rect(class("NSScrollView"), scroll_rect);
    send_void_long(scroll, "setBorderType:", 2); // NSBezelBorder
    send_void_bool(scroll, "setHasVerticalScroller:", true);
    send_void_id(content, "addSubview:", scroll);

    let tv = alloc_rect(
        class("NSTextView"),
        NSRect {
            x: 0.0,
            y: 0.0,
            w: 420.0,
            h: 240.0,
        },
    );
    send_void_id(tv, "setFont:", font);
    send_void_bool(tv, "setVerticallyResizable:", true);
    send_void_bool(tv, "setHorizontallyResizable:", false);
    let tc = send0(tv, "textContainer");
    send_void_bool(tc, "setWidthTracksTextView:", true);
    send_size(
        tc,
        "setContainerSize:",
        NSSize {
            w: 420.0,
            h: 1.0e7,
        },
    );
    send_void_id(scroll, "setDocumentView:", tv);
    send_void_id(tv, "setString:", nsstring(&shortcuts_text()));

    let btn_save = make_push(
        content,
        NSRect {
            x: 12.0,
            y: 344.0 - 300.0 - 28.0,
            w: 100.0,
            h: 28.0,
        },
        107,
        tg,
        bold,
    );
    send_void_id(btn_save, "setTitle:", nsstring(t(vi, "Lưu", "Save")));
    let btn_cancel = make_push(
        content,
        NSRect {
            x: 124.0,
            y: 344.0 - 300.0 - 28.0,
            w: 100.0,
            h: 28.0,
        },
        108,
        tg,
        font,
    );
    send_void_id(btn_cancel, "setTitle:", nsstring(t(vi, "Huỷ", "Cancel")));

    set_sc_window(win as usize);
    set_sc_text(tv as usize);

    send0(win, "center");
    bring_to_front(win);
    send_void_id(win, "makeFirstResponder:", tv);
}

unsafe fn hide_shortcuts() {
    let w = sc_window();
    if w != 0 {
        send_void_id(w as Id, "orderOut:", std::ptr::null_mut());
    }
}

unsafe fn save_shortcuts() {
    let tv = sc_text() as Id;
    if tv.is_null() {
        return;
    }
    let text = nsstring_to_string(send0(tv, "string"));
    let mut list = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            if !key.is_empty() {
                list.push((key.to_string(), value.trim().to_string()));
            }
        }
    }
    settings::set_shortcuts(list);
    if let Err(e) = settings::save_shortcuts() {
        eprintln!("RustKey: không lưu bảng gõ tắt: {e}");
    }
    settings::notify_changed();
    hide_shortcuts();
}

// ─────────────────────────── các hàm nhận sự kiện ───────────────────────────

unsafe extern "C" fn on_toggle(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Enabled);
}
unsafe extern "C" fn on_telex(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Telex);
}
unsafe extern "C" fn on_vni(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Vni);
}
unsafe extern "C" fn on_sleep(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Sleep);
}
unsafe extern "C" fn on_autostart(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Autostart);
}
unsafe extern "C" fn on_open_settings(_self: Id, _cmd: Sel, _sender: Id) {
    show_window();
}
unsafe extern "C" fn on_quit(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Quit);
}

unsafe extern "C" fn on_check(_self: Id, _cmd: Sel, _sender: Id) {
    apply_settings();
}

unsafe extern "C" fn on_popup(_self: Id, _cmd: Sel, _sender: Id) {
    apply_settings();
}

unsafe extern "C" fn on_button(_self: Id, _cmd: Sel, sender: Id) {
    let tag = send_i64(sender, "tag");
    match tag {
        100 => show_help(),
        101 => show_about(),
        102 => reset_defaults(),
        103 => open_shortcuts(),
        104 => {
            let w = ui_window();
            if w != 0 {
                send_void_id(w as Id, "miniaturize:", std::ptr::null_mut());
            }
        }
        105 => hide_window(),
        106 => std::process::exit(0),
        107 => save_shortcuts(),
        108 => hide_shortcuts(),
        _ => {}
    }
}

unsafe extern "C" fn on_tick(_self: Id, _cmd: Sel, _timer: Id) {
    let flags = settings::take_pending();
    if flags & settings::FLAG_OPEN != 0 {
        show_window();
    } else if flags & settings::FLAG_CHANGED != 0 {
        if ui_window() != 0 {
            sync_window();
        }
    }
    if flags != 0 {
        refresh();
    }
}

const TYPES_ACTION: &[u8] = b"v@:@\0";

fn make_delegate() -> Id {
    unsafe {
        let ns_object = class("NSObject");
        let name = CString::new("RustKeyMenuDelegate").unwrap();
        let cls = objc_allocateClassPair(ns_object, name.as_ptr(), 0);
        if cls.is_null() {
            return std::ptr::null_mut();
        }
        let methods: [(&str, unsafe extern "C" fn(Id, Sel, Id)); 11] = [
            ("toggleEnabled:", on_toggle),
            ("selectTelex:", on_telex),
            ("selectVni:", on_vni),
            ("toggleSleep:", on_sleep),
            ("toggleAutostart:", on_autostart),
            ("openSettings:", on_open_settings),
            ("onCheck:", on_check),
            ("onPopup:", on_popup),
            ("onButton:", on_button),
            ("quitApp:", on_quit),
            ("tick:", on_tick),
        ];
        for (name, imp) in methods {
            class_addMethod(
                cls,
                sel(name),
                imp as *const c_void,
                TYPES_ACTION.as_ptr() as *const c_char,
            );
        }
        objc_registerClassPair(cls);

        let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        let init: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        init(alloc(cls, sel("alloc")), sel("init"))
    }
}

fn add_item(menu: Id, title: &str, action: &str, key: &str, kind: Item, target: Id) {
    unsafe {
        let item = send_init_menu_item(
            send0(class("NSMenuItem"), "alloc"),
            "initWithTitle:action:keyEquivalent:",
            nsstring(title),
            sel(action),
            nsstring(key),
        );
        send_void_id(item, "setTarget:", target);
        send_void_id(menu, "addItem:", item);
        remember(item, kind);
    }
}

pub fn run() {
    unsafe {
        NSApplicationLoad();
        let app = send0(class("NSApplication"), "sharedApplication");
        // Accessory: icon trên thanh menu, không chiếm Dock.
        send_void_long(app, "setActivationPolicy:", 1);

        let bar = send0(class("NSStatusBar"), "systemStatusBar");
        let status_item = send_id_f64(bar, "statusItemWithLength:", -1.0);
        {
            let mut g = match STATUS_ITEM.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            *g = status_item as usize;
        }

        let button = send0(status_item, "button");
        send_void_id(button, "setTitle:", nsstring("V"));
        send_void_id(button, "setToolTip:", nsstring("RustKey — bộ gõ tiếng Việt"));

        let target = make_delegate();
        {
            let mut g = match TARGET.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            *g = target as usize;
        }

        let menu = send_id(
            send0(class("NSMenu"), "alloc"),
            "initWithTitle:",
            nsstring("RustKey"),
        );
        send_void_long(menu, "setAutoenablesItems:", 0);

        add_item(menu, "Bật bộ gõ  (Ctrl+Alt+V)", "toggleEnabled:", "", Item::Enabled, target);
        add_item(menu, "Telex  (Ctrl+Alt+M)", "selectTelex:", "", Item::Telex, target);
        add_item(menu, "VNI", "selectVni:", "", Item::Vni, target);
        add_item(menu, "Ngủ đông khi chơi game  (Ctrl+Alt+G)", "toggleSleep:", "", Item::Sleep, target);
        add_item(menu, "Khởi động cùng macOS", "toggleAutostart:", "", Item::Autostart, target);
        add_item(menu, "Cài đặt…  (Ctrl+Alt+S)", "openSettings:", "", Item::OpenSettings, target);
        add_item(menu, "Thoát RustKey", "quitApp:", "q", Item::Quit, target);

        send_void_id(status_item, "setMenu:", menu);

        refresh();

        // Đồng bộ mỗi 0.5s (phím tắt toàn cục có thể vừa đổi trạng thái)
        send_timer(
            class("NSTimer"),
            "scheduledTimerWithTimeInterval:target:selector:userInfo:repeats:",
            0.5,
            target,
            sel("tick:"),
        );

        if !platform::start_backend() {
            eprintln!("Thiếu quyền Accessibility — mở System Settings → Privacy & Security → Accessibility.");
        }

        if settings::get().show_on_start {
            show_window();
        }

        // Vòng lặp chính của AppKit
        let f: unsafe extern "C" fn(Id, Sel) = std::mem::transmute(objc_msgSend as *const ());
        f(app, sel("run"));
    }
}
