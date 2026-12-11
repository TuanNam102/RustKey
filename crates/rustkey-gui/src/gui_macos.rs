//! RustKey GUI — bản macOS: icon trên thanh menu + bảng cài đặt native (AppKit) kiểu UniKey 4.6.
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
    fn NSBeep();
}

const REPO_URL: &str = "https://github.com/TuanNam102/RustKey";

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

unsafe fn send_id_id(recv: Id, name: &str, a: Id, b: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Id) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a, b)
}

unsafe fn send_bool_id_id(recv: Id, name: &str, a: Id, b: Id) -> bool {
    let f: unsafe extern "C" fn(Id, Sel, Id, Id) -> i8 =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a, b) != 0
}

unsafe fn send_bool_sel(recv: Id, name: &str, s: Sel) -> bool {
    let f: unsafe extern "C" fn(Id, Sel, Sel) -> i8 =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), s) != 0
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

unsafe fn send_color(r: f64, g: f64, b: f64, a: f64) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64, f64, f64, f64) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(class("NSColor"), sel("colorWithRed:green:blue:alpha:"), r, g, b, a)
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

const CONTENT_W: f64 = 516.0;
const CONTENT_H_EXPANDED: f64 = 492.0;
const CONTENT_H_COLLAPSED: f64 = 192.0;

/// Đổi toạ độ "tính từ trên xuống" sang gốc dưới-trái của AppKit với chiều cao cửa sổ cho trước.
fn r_in(total_h: f64, x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect {
        x,
        y: total_h - top - h,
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
    init(alloc(cls, sel("alloc")), sel("initWithFrame:pullsDown:"), rect, 0)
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

unsafe fn set_symbol_icon(btn: Id, symbol: &str, r: f64, g: f64, b: f64) {
    let img_cls = class("NSImage");
    if !send_bool_sel(
        img_cls,
        "respondsToSelector:",
        sel("imageWithSystemSymbolName:accessibilityDescription:"),
    ) {
        return;
    }
    let img = send_id_id(
        img_cls,
        "imageWithSystemSymbolName:accessibilityDescription:",
        nsstring(symbol),
        std::ptr::null_mut(),
    );
    if !img.is_null() {
        send_void_id(btn, "setImage:", img);
        send_void_long(btn, "setImagePosition:", 2); // NSImageLeft
        if send_bool_sel(btn, "respondsToSelector:", sel("setContentTintColor:")) {
            let color = send_color(r, g, b, 1.0);
            send_void_id(btn, "setContentTintColor:", color);
        }
    }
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

// ─────────────────────────── trạng thái menu ───────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Enabled,
    Telex,
    Vni,
    Sleep,
    Autostart,
    Clipboard,
    OpenSettings,
    Quit,
}

static ITEMS: Mutex<Vec<(usize, Item)>> = Mutex::new(Vec::new());
static STATUS_ITEM: Mutex<usize> = Mutex::new(0);
static TARGET: Mutex<usize> = Mutex::new(0);
static CLIP_CHANGE_COUNT: Mutex<i64> = Mutex::new(0);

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
            Item::Clipboard | Item::OpenSettings | Item::Quit => false,
        };
        unsafe { send_void_long(item, "setState:", if on { 1 } else { 0 }) };
    }
    drop(g);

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

unsafe fn normalize_clipboard_macos() {
    let pb = send0(class("NSPasteboard"), "generalPasteboard");
    if pb.is_null() {
        return;
    }
    let ty = nsstring("public.utf8-plain-text");
    let raw = send_id(pb, "stringForType:", ty);
    if raw.is_null() {
        return;
    }
    let text = nsstring_to_string(raw);
    let normalized = settings::normalize_unicode(&text);
    if normalized != text {
        send0(pb, "clearContents");
        let _ = send_bool_id_id(pb, "setString:forType:", nsstring(&normalized), ty);
    }
}

fn clicked(kind: Item) {
    match kind {
        Item::Enabled => {
            let s = settings::update_and_save(|s| s.enabled = !s.enabled);
            if s.warn_switch {
                unsafe { NSBeep() };
            }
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
        Item::Clipboard => unsafe { normalize_clipboard_macos() },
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

struct PositionedView {
    ptr: usize,
    x: f64,
    top: f64,
    w: f64,
    h: f64,
    collapsible: bool,
}

struct WindowUi {
    window: usize,
    collapsed: bool,
    checks: Vec<(usize, i64)>,
    popups: Vec<(usize, i64)>,
    rad_ctrl_shift: usize,
    rad_alt_z: usize,
    shortcuts_off: usize,
    btn_collapse: usize,
    btn_help: usize,
    btn_about: usize,
    btn_defaults: usize,
    lnk_home: usize,
    views: Vec<PositionedView>,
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

unsafe fn set_label(texts: &mut Vec<TextEntry>, ptr: Id, a: &'static str, b: &'static str) {
    texts.push(TextEntry {
        ptr: ptr as usize,
        is_title: false,
        vi: a,
        en: b,
    });
}

fn track(views: &mut Vec<PositionedView>, ptr: Id, x: f64, top: f64, w: f64, h: f64, collapsible: bool) {
    views.push(PositionedView {
        ptr: ptr as usize,
        x,
        top,
        w,
        h,
        collapsible,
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

unsafe fn make_radio(content: Id, rect: NSRect, title: &str, tag: i64, tg: Id, font: Id) -> Id {
    let b = make_button(title, tg, "onRadio:");
    send_void_long(b, "setButtonType:", 4); // NSRadioButton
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
    let l = send_id(class("NSTextField"), "wrappingLabelWithString:", nsstring(text));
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
    let h = CONTENT_H_EXPANDED;

    let win = make_window(
        NSRect { x: 0.0, y: 0.0, w: CONTENT_W, h },
        1 | 2 | 4, // titled | closable | miniaturizable
    );
    send_void_bool(win, "setReleasedWhenClosed:", false);

    let content = send0(win, "contentView");
    let font = send_id_f64(class("NSFont"), "systemFontOfSize:", 12.0);
    let bold = send_id_f64(class("NSFont"), "boldSystemFontOfSize:", 12.0);

    let mut texts: Vec<TextEntry> = Vec::new();
    let mut checks: Vec<(usize, i64)> = Vec::new();
    let mut popups: Vec<(usize, i64)> = Vec::new();
    let mut views: Vec<PositionedView> = Vec::new();

    // ── Nhóm "Điều khiển" ─────────────────────────────────────────────
    let g1 = make_box(content, r_in(h, 12.0, 10.0, 372.0, 124.0), bold);
    set_title(&mut texts, g1, vi, "Điều khiển", "Control");
    track(&mut views, g1, 12.0, 10.0, 372.0, 124.0, false);

    let l_enc = make_label(content, r_in(h, 24.0, 34.0, 86.0, 18.0), font, t(vi, "Bảng mã:", "Character set:"));
    set_label(&mut texts, l_enc, "Bảng mã:", "Character set:");
    track(&mut views, l_enc, 24.0, 34.0, 86.0, 18.0, false);

    let enc_items: Vec<&str> = Encoding::all().iter().map(|&e| encoding_label(e, vi)).collect();
    let enc_sel = Encoding::all().iter().position(|&e| e == s.encoding).unwrap_or(0) as i64;
    let cmb_enc = make_popup(content, r_in(h, 114.0, 29.0, 254.0, 24.0), 30, tg, font);
    fill_popup(cmb_enc, &enc_items, enc_sel);
    popups.push((cmb_enc as usize, 30));
    track(&mut views, cmb_enc, 114.0, 29.0, 254.0, 24.0, false);

    let l_method = make_label(content, r_in(h, 24.0, 64.0, 86.0, 18.0), font, t(vi, "Kiểu gõ:", "Input method:"));
    set_label(&mut texts, l_method, "Kiểu gõ:", "Input method:");
    track(&mut views, l_method, 24.0, 64.0, 86.0, 18.0, false);

    let method_sel = if s.method == Method::Vni { 1 } else { 0 };
    let cmb_method = make_popup(content, r_in(h, 114.0, 59.0, 216.0, 24.0), 31, tg, font);
    fill_popup(cmb_method, &[Method::Telex.name(), Method::Vni.name()], method_sel);
    popups.push((cmb_method as usize, 31));
    track(&mut views, cmb_method, 114.0, 59.0, 216.0, 24.0, false);

    let btn_method_opts = make_push(content, r_in(h, 334.0, 59.0, 34.0, 24.0), 109, tg, font);
    send_void_id(btn_method_opts, "setTitle:", nsstring("..."));
    track(&mut views, btn_method_opts, 334.0, 59.0, 34.0, 24.0, false);

    let l_switch = make_label(content, r_in(h, 24.0, 96.0, 86.0, 18.0), font, t(vi, "Phím chuyển:", "Switch key:"));
    set_label(&mut texts, l_switch, "Phím chuyển:", "Switch key:");
    track(&mut views, l_switch, 24.0, 96.0, 86.0, 18.0, false);

    let rad_ctrl_shift = make_radio(content, r_in(h, 114.0, 94.0, 120.0, 20.0), "CTRL + SHIFT", 40, tg, font);
    track(&mut views, rad_ctrl_shift, 114.0, 94.0, 120.0, 20.0, false);
    let rad_alt_z = make_radio(content, r_in(h, 244.0, 94.0, 104.0, 20.0), "ALT + Z", 41, tg, font);
    track(&mut views, rad_alt_z, 244.0, 94.0, 104.0, 20.0, false);

    // ── Nút bên phải: Đóng / Kết thúc / Thu nhỏ ───────────────────────
    let btn_close = make_push(content, r_in(h, 396.0, 18.0, 108.0, 32.0), 105, tg, font);
    set_title(&mut texts, btn_close, vi, "Đóng", "Close");
    set_symbol_icon(btn_close, "checkmark", 0.45, 0.76, 0.20);
    track(&mut views, btn_close, 396.0, 18.0, 108.0, 32.0, false);

    let btn_exit = make_push(content, r_in(h, 396.0, 58.0, 108.0, 32.0), 106, tg, font);
    set_title(&mut texts, btn_exit, vi, "Kết thúc", "Exit");
    set_symbol_icon(btn_exit, "rectangle.portrait.and.arrow.right", 0.82, 0.24, 0.24);
    track(&mut views, btn_exit, 396.0, 58.0, 108.0, 32.0, false);

    let btn_collapse = make_push(content, r_in(h, 396.0, 98.0, 108.0, 32.0), 104, tg, font);
    send_void_id(btn_collapse, "setTitle:", nsstring(t(vi, "Thu nhỏ", "Less")));
    set_symbol_icon(btn_collapse, "arrow.up", 0.15, 0.60, 0.88);
    track(&mut views, btn_collapse, 396.0, 98.0, 108.0, 32.0, false);

    // ── Nhóm "Tùy chọn khác" ──────────────────────────────────────────
    let g2 = make_box(content, r_in(h, 12.0, 144.0, 492.0, 144.0), bold);
    set_title(&mut texts, g2, vi, "Tùy chọn khác", "Other options");
    track(&mut views, g2, 12.0, 144.0, 492.0, 144.0, true);

    let chk_free = make_check(content, r_in(h, 24.0, 168.0, 234.0, 20.0), 11, tg, font);
    set_title(&mut texts, chk_free, vi, "Cho phép gõ tự do", "Allow free typing");
    checks.push((chk_free as usize, 11));
    track(&mut views, chk_free, 24.0, 168.0, 234.0, 20.0, true);

    let chk_tone = make_check(content, r_in(h, 24.0, 198.0, 234.0, 20.0), 24, tg, font);
    set_title(&mut texts, chk_tone, vi, "Đặt dấu oà, uý (thay vì òa, úy)", "Modern tone (oà, uý instead of òa, úy)");
    checks.push((chk_tone as usize, 24));
    track(&mut views, chk_tone, 24.0, 198.0, 234.0, 20.0, true);

    let chk_clip = make_check(content, r_in(h, 24.0, 228.0, 234.0, 20.0), 14, tg, font);
    set_title(&mut texts, chk_clip, vi, "Luôn sử dụng clipboard cho unicode", "Always use clipboard for Unicode");
    checks.push((chk_clip as usize, 14));
    track(&mut views, chk_clip, 24.0, 228.0, 234.0, 20.0, true);

    let chk_spell = make_check(content, r_in(h, 264.0, 168.0, 234.0, 20.0), 12, tg, font);
    set_title(&mut texts, chk_spell, vi, "Bật kiểm tra chính tả", "Enable spell checking");
    checks.push((chk_spell as usize, 12));
    track(&mut views, chk_spell, 264.0, 168.0, 234.0, 20.0, true);

    let chk_auto = make_check(content, r_in(h, 264.0, 198.0, 234.0, 20.0), 13, tg, font);
    set_title(&mut texts, chk_auto, vi, "Tự động khôi phục phím với từ sai", "Auto-restore keys for wrong words");
    checks.push((chk_auto as usize, 13));
    track(&mut views, chk_auto, 264.0, 198.0, 234.0, 20.0, true);

    let chk_notify = make_check(content, r_in(h, 264.0, 228.0, 234.0, 20.0), 15, tg, font);
    set_title(&mut texts, chk_notify, vi, "Hiện thông báo phản hồi", "Show feedback notifications");
    checks.push((chk_notify as usize, 15));
    track(&mut views, chk_notify, 264.0, 228.0, 234.0, 20.0, true);

    let chk_warn = make_check(content, r_in(h, 264.0, 258.0, 234.0, 20.0), 16, tg, font);
    set_title(&mut texts, chk_warn, vi, "Bật chuông khi chuyển ngôn ngữ", "Beep on language switch");
    checks.push((chk_warn as usize, 16));
    track(&mut views, chk_warn, 264.0, 258.0, 234.0, 20.0, true);

    // ── Nhóm "Tùy chọn gõ tắt" ────────────────────────────────────────
    let g3 = make_box(content, r_in(h, 12.0, 296.0, 248.0, 142.0), bold);
    set_title(&mut texts, g3, vi, "Tùy chọn gõ tắt", "Macro options");
    track(&mut views, g3, 12.0, 296.0, 248.0, 142.0, true);

    let chk_sc = make_check(content, r_in(h, 24.0, 318.0, 228.0, 20.0), 17, tg, font);
    set_title(&mut texts, chk_sc, vi, "Cho phép gõ tắt", "Enable macro");
    checks.push((chk_sc as usize, 17));
    track(&mut views, chk_sc, 24.0, 318.0, 228.0, 20.0, true);

    let chk_sc_off = make_check(content, r_in(h, 24.0, 346.0, 228.0, 20.0), 18, tg, font);
    set_title(&mut texts, chk_sc_off, vi, "Cho phép gõ tắt cả khi tắt tiếng Việt", "Allow macros when Vietnamese is off");
    checks.push((chk_sc_off as usize, 18));
    track(&mut views, chk_sc_off, 24.0, 346.0, 228.0, 20.0, true);

    let btn_sc = make_push(content, r_in(h, 38.0, 386.0, 196.0, 30.0), 103, tg, font);
    set_title(&mut texts, btn_sc, vi, "Bảng gõ tắt...", "Macro table...");
    track(&mut views, btn_sc, 38.0, 386.0, 196.0, 30.0, true);

    // ── Nhóm "Hệ thống" ───────────────────────────────────────────────
    let g4 = make_box(content, r_in(h, 268.0, 296.0, 236.0, 142.0), bold);
    set_title(&mut texts, g4, vi, "Hệ thống", "System");
    track(&mut views, g4, 268.0, 296.0, 236.0, 142.0, true);

    let chk_start = make_check(content, r_in(h, 280.0, 316.0, 216.0, 20.0), 19, tg, font);
    set_title(&mut texts, chk_start, vi, "Bật hội thoại này khi khởi động", "Show this dialog on startup");
    checks.push((chk_start as usize, 19));
    track(&mut views, chk_start, 280.0, 316.0, 216.0, 20.0, true);

    let chk_autostart = make_check(content, r_in(h, 280.0, 339.0, 216.0, 20.0), 20, tg, font);
    set_title(&mut texts, chk_autostart, vi, "Khởi động cùng macOS", "Start with macOS");
    checks.push((chk_autostart as usize, 20));
    track(&mut views, chk_autostart, 280.0, 339.0, 216.0, 20.0, true);

    let chk_perapp = make_check(content, r_in(h, 280.0, 362.0, 216.0, 20.0), 21, tg, font);
    set_title(&mut texts, chk_perapp, vi, "Bật/Tắt theo từng ứng dụng", "Per-application input state");
    checks.push((chk_perapp as usize, 21));
    track(&mut views, chk_perapp, 280.0, 362.0, 216.0, 20.0, true);

    let chk_vi = make_check(content, r_in(h, 280.0, 385.0, 216.0, 20.0), 22, tg, font);
    send_void_id(chk_vi, "setTitle:", nsstring("Vietnamese interface"));
    checks.push((chk_vi as usize, 22));
    track(&mut views, chk_vi, 280.0, 385.0, 216.0, 20.0, true);

    let chk_sleep = make_check(content, r_in(h, 280.0, 408.0, 216.0, 20.0), 23, tg, font);
    set_title(&mut texts, chk_sleep, vi, "Ngủ đông khi chơi game", "Sleep in fullscreen games");
    checks.push((chk_sleep as usize, 23));
    track(&mut views, chk_sleep, 280.0, 408.0, 216.0, 20.0, true);

    // ── Thanh dưới cùng ───────────────────────────────────────────────
    let btn_help = make_push(content, r_in(h, 12.0, 448.0, 106.0, 32.0), 100, tg, font);
    set_title(&mut texts, btn_help, vi, "Hướng dẫn", "Help");
    set_symbol_icon(btn_help, "book.fill", 0.78, 0.25, 0.30);

    let btn_about = make_push(content, r_in(h, 126.0, 448.0, 106.0, 32.0), 101, tg, font);
    set_title(&mut texts, btn_about, vi, "Thông tin", "About");
    set_symbol_icon(btn_about, "info.circle.fill", 0.12, 0.58, 0.90);

    let btn_defaults = make_push(content, r_in(h, 240.0, 448.0, 106.0, 32.0), 102, tg, font);
    set_title(&mut texts, btn_defaults, vi, "Mặc định", "Default");
    set_symbol_icon(btn_defaults, "arrow.clockwise", 0.36, 0.38, 0.40);

    let lnk_home = make_push(content, r_in(h, 360.0, 452.0, 144.0, 24.0), 110, tg, font);
    send_void_bool(lnk_home, "setBordered:", false);
    send_void_id(lnk_home, "setTitle:", nsstring("GitHub · RustKey"));
    if send_bool_sel(lnk_home, "respondsToSelector:", sel("setContentTintColor:")) {
        send_void_id(lnk_home, "setContentTintColor:", send_color(0.0, 0.40, 0.80, 1.0));
    }

    match UI.lock() {
        Ok(mut g) => {
            *g = Some(WindowUi {
                window: win as usize,
                collapsed: false,
                checks,
                popups,
                rad_ctrl_shift: rad_ctrl_shift as usize,
                rad_alt_z: rad_alt_z as usize,
                shortcuts_off: chk_sc_off as usize,
                btn_collapse: btn_collapse as usize,
                btn_help: btn_help as usize,
                btn_about: btn_about as usize,
                btn_defaults: btn_defaults as usize,
                lnk_home: lnk_home as usize,
                views,
                texts,
            })
        }
        Err(p) => {
            *p.into_inner() = Some(WindowUi {
                window: win as usize,
                collapsed: false,
                checks,
                popups,
                rad_ctrl_shift: rad_ctrl_shift as usize,
                rad_alt_z: rad_alt_z as usize,
                shortcuts_off: chk_sc_off as usize,
                btn_collapse: btn_collapse as usize,
                btn_help: btn_help as usize,
                btn_about: btn_about as usize,
                btn_defaults: btn_defaults as usize,
                lnk_home: lnk_home as usize,
                views,
                texts,
            })
        }
    }

    sync_window();
    send0(win, "center");
    bring_to_front(win);
}

unsafe fn toggle_collapse() {
    let mut collapsed = false;
    let mut win_ptr = 0usize;
    with_ui(|u| {
        u.collapsed = !u.collapsed;
        collapsed = u.collapsed;
        win_ptr = u.window;
        let total_h = if collapsed { CONTENT_H_COLLAPSED } else { CONTENT_H_EXPANDED };
        for v in u.views.iter() {
            let p = v.ptr as Id;
            if v.collapsible {
                send_void_bool(p, "setHidden:", collapsed);
            } else {
                send_rect(p, "setFrame:", r_in(total_h, v.x, v.top, v.w, v.h));
            }
        }
        let bottom_top = if collapsed { 148.0 } else { 448.0 };
        send_rect(u.btn_help as Id, "setFrame:", r_in(total_h, 12.0, bottom_top, 106.0, 32.0));
        send_rect(u.btn_about as Id, "setFrame:", r_in(total_h, 126.0, bottom_top, 106.0, 32.0));
        send_rect(u.btn_defaults as Id, "setFrame:", r_in(total_h, 240.0, bottom_top, 106.0, 32.0));
        send_rect(u.lnk_home as Id, "setFrame:", r_in(total_h, 360.0, bottom_top + 4.0, 144.0, 24.0));

        let vi = settings::get().vietnamese_ui;
        let btn = u.btn_collapse as Id;
        send_void_id(
            btn,
            "setTitle:",
            nsstring(if collapsed { t(vi, "Mở rộng", "More") } else { t(vi, "Thu nhỏ", "Less") }),
        );
        set_symbol_icon(
            btn,
            if collapsed { "arrow.down" } else { "arrow.up" },
            0.15,
            0.60,
            0.88,
        );
    });
    if win_ptr != 0 {
        let total_h = if collapsed { CONTENT_H_COLLAPSED } else { CONTENT_H_EXPANDED };
        send_size(win_ptr as Id, "setContentSize:", NSSize { w: CONTENT_W, h: total_h });
    }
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
    let vi = s.vietnamese_ui;
    with_ui(|u| {
        let title = format!(
            "RustKey 1.1.0 [{}]{}",
            if s.enabled { "V" } else { "E" },
            if s.enabled { "" } else { t(vi, " — tiếng Anh", " — English") }
        );
        send_void_id(u.window as Id, "setTitle:", nsstring(&title));

        for (ptr, tag) in u.checks.iter() {
            let on = match tag {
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
                24 => s.tone_style == ToneStyle::Modern,
                _ => false,
            };
            send_void_long(*ptr as Id, "setState:", if on { 1 } else { 0 });
        }
        let is_alt_z = s.switch_key == SwitchKey::AltZ;
        send_void_long(u.rad_ctrl_shift as Id, "setState:", if is_alt_z { 0 } else { 1 });
        send_void_long(u.rad_alt_z as Id, "setState:", if is_alt_z { 1 } else { 0 });

        for (ptr, tag) in u.popups.iter() {
            let index = match tag {
                30 => Encoding::all().iter().position(|&e| e == s.encoding).unwrap_or(0) as i64,
                31 => {
                    if s.method == Method::Vni { 1 } else { 0 }
                }
                _ => 0,
            };
            send_void_long(*ptr as Id, "selectItemAtIndex:", index);
        }
        send_void_bool(u.shortcuts_off as Id, "setEnabled:", s.shortcuts_enabled);
    });
}

unsafe fn retranslate() {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    with_ui(|u| {
        for entry in u.texts.iter() {
            let ptr = entry.ptr as Id;
            let value = t(vi, entry.vi, entry.en);
            if entry.is_title {
                send_void_id(ptr, "setTitle:", nsstring(value));
            } else {
                send_void_id(ptr, "setStringValue:", nsstring(value));
            }
        }
        send_void_id(
            u.btn_collapse as Id,
            "setTitle:",
            nsstring(if u.collapsed { t(vi, "Mở rộng", "More") } else { t(vi, "Thu nhỏ", "Less") }),
        );
        for (ptr, tag) in u.popups.iter() {
            let p = *ptr as Id;
            match tag {
                30 => {
                    let items: Vec<&str> = Encoding::all().iter().map(|&e| encoding_label(e, vi)).collect();
                    fill_popup(
                        p,
                        &items,
                        Encoding::all().iter().position(|&e| e == s.encoding).unwrap_or(0) as i64,
                    );
                }
                31 => fill_popup(
                    p,
                    &[Method::Telex.name(), Method::Vni.name()],
                    if s.method == Method::Vni { 1 } else { 0 },
                ),
                _ => {}
            }
        }
    });
    sync_window();
}

unsafe fn apply_settings() {
    let (checks, popups, rad_alt_z) = match with_ui(|u| (u.checks.clone(), u.popups.clone(), u.rad_alt_z)) {
        Some(v) => v,
        None => return,
    };

    let old = settings::get();
    let mut s = old;

    for (ptr, tag) in checks.iter() {
        let on = send_i64(*ptr as Id, "state") == 1;
        match tag {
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
            24 => {
                s.tone_style = if on { ToneStyle::Modern } else { ToneStyle::Traditional };
            }
            _ => {}
        }
    }

    s.switch_key = if send_i64(rad_alt_z as Id, "state") == 1 {
        SwitchKey::AltZ
    } else {
        SwitchKey::CtrlShift
    };

    for (ptr, tag) in popups.iter() {
        let index = send_i64(*ptr as Id, "indexOfSelectedItem").max(0) as usize;
        match tag {
            30 => {
                s.encoding = *Encoding::all().get(index).unwrap_or(&Encoding::Unicode);
            }
            31 => {
                s.method = if index == 1 { Method::Vni } else { Method::Telex };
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
             • Mở bảng điều khiển: Ctrl+Alt+S\n\
             • Nháy vào biểu tượng V/E trên thanh menu để mở menu nhanh.\n\n\
             Bảng mã:\n\
             • Unicode — dùng cho hầu hết ứng dụng hiện đại.\n\
             • Unicode tổ hợp — cho phần mềm cũ cần dấu rời.\n\
             • VIQR — dạng gõ ASCII.\n\n\
             Gõ tắt: bật “Cho phép gõ tắt”, mở “Bảng gõ tắt...”, mỗi dòng nhập:\n\
             \x20   tắt=nội dung (ví dụ: vn=Việt Nam)",
            s.switch_key.name()
        )
    } else {
        format!(
            "• Toggle Vietnamese: {}\n\
             • Switch Telex/VNI: Ctrl+Alt+M\n\
             • Toggle game sleep: Ctrl+Alt+G\n\
             • Open settings: Ctrl+Alt+S\n\
             • Click the V/E icon in the menu bar for the quick menu.\n\n\
             Encodings:\n\
             • Unicode — for modern applications.\n\
             • Unicode Compound — for legacy software.\n\
             • VIQR — plain ASCII input.\n\n\
             Macros: enable “Enable macro”, open “Macro table...”, one per line:\n\
             \x20   key=text (e.g. vn=Viet Nam)",
            s.switch_key.name()
        )
    };
    alert(t(vi, "Hướng dẫn RustKey", "RustKey Help"), &body);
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
             • Cấu hình: {}\n\
             • Trang chủ: {}",
            settings::config_path().display(),
            REPO_URL
        )
    } else {
        format!(
            "RustKey 1.1.0\n\
             Open-source Vietnamese input method written in Rust.\n\n\
             • Shared Telex/VNI engine (vncore).\n\
             • Native AppKit interface with zero external UI dependencies.\n\
             • Config: {}\n\
             • Homepage: {}",
            settings::config_path().display(),
            REPO_URL
        )
    };
    alert(t(vi, "Thông tin RustKey", "About RustKey"), &body);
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
    let win = make_window(NSRect { x: 0.0, y: 0.0, w: 460.0, h: 344.0 }, 1 | 2 | 4);
    send_void_bool(win, "setReleasedWhenClosed:", false);
    send_void_id(win, "setTitle:", nsstring(t(vi, "Bảng gõ tắt — RustKey", "Macro table — RustKey")));

    let content = send0(win, "contentView");
    let font = send_id_f64(class("NSFont"), "systemFontOfSize:", 12.0);
    let bold = send_id_f64(class("NSFont"), "boldSystemFontOfSize:", 12.0);
    let small = send_id_f64(class("NSFont"), "systemFontOfSize:", 11.0);

    make_wrap_label(
        content,
        NSRect { x: 12.0, y: 344.0 - 10.0 - 34.0, w: 436.0, h: 34.0 },
        small,
        t(
            vi,
            "Mỗi dòng nhập dạng: từ-không-dấu=nội dung. Ví dụ: vn=Việt Nam",
            "One entry per line: key=text. Example: vn=Viet Nam",
        ),
    );

    let scroll_rect = NSRect { x: 12.0, y: 344.0 - 48.0 - 240.0, w: 436.0, h: 240.0 };
    let scroll = alloc_rect(class("NSScrollView"), scroll_rect);
    send_void_long(scroll, "setBorderType:", 2);
    send_void_bool(scroll, "setHasVerticalScroller:", true);
    send_void_id(content, "addSubview:", scroll);

    let tv = alloc_rect(class("NSTextView"), NSRect { x: 0.0, y: 0.0, w: 420.0, h: 240.0 });
    send_void_id(tv, "setFont:", font);
    send_void_bool(tv, "setVerticallyResizable:", true);
    send_void_bool(tv, "setHorizontallyResizable:", false);
    let tc = send0(tv, "textContainer");
    send_void_bool(tc, "setWidthTracksTextView:", true);
    send_size(tc, "setContainerSize:", NSSize { w: 420.0, h: 1.0e7 });
    send_void_id(scroll, "setDocumentView:", tv);
    send_void_id(tv, "setString:", nsstring(&shortcuts_text()));

    let btn_save = make_push(content, NSRect { x: 12.0, y: 344.0 - 300.0 - 28.0, w: 100.0, h: 28.0 }, 107, tg, bold);
    send_void_id(btn_save, "setTitle:", nsstring(t(vi, "Lưu", "Save")));
    let btn_cancel = make_push(content, NSRect { x: 124.0, y: 344.0 - 300.0 - 28.0, w: 100.0, h: 28.0 }, 108, tg, font);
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
unsafe extern "C" fn on_clipboard(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Clipboard);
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

unsafe extern "C" fn on_radio(_self: Id, _cmd: Sel, sender: Id) {
    let tag = send_i64(sender, "tag");
    with_ui(|u| {
        send_void_long(u.rad_ctrl_shift as Id, "setState:", if tag == 40 { 1 } else { 0 });
        send_void_long(u.rad_alt_z as Id, "setState:", if tag == 41 { 1 } else { 0 });
    });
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
        104 => toggle_collapse(),
        105 => hide_window(),
        106 => std::process::exit(0),
        107 => save_shortcuts(),
        108 => hide_shortcuts(),
        109 => {
            settings::update_and_save(|s| s.method = s.method.next());
            sync_window();
            refresh();
        }
        110 => {
            let ws = send0(class("NSWorkspace"), "sharedWorkspace");
            let url = send_id(class("NSURL"), "URLWithString:", nsstring(REPO_URL));
            if !ws.is_null() && !url.is_null() {
                send_void_id(ws, "openURL:", url);
            }
        }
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
    if let Some(_msg) = settings::take_notification() {
        if settings::get().warn_switch {
            NSBeep();
        }
    }
    if settings::get().clipboard_unicode {
        let pb = send0(class("NSPasteboard"), "generalPasteboard");
        if !pb.is_null() {
            let count = send_i64(pb, "changeCount");
            let changed = {
                let mut g = match CLIP_CHANGE_COUNT.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                if *g == 0 {
                    *g = count;
                    false
                } else if *g != count {
                    *g = count;
                    true
                } else {
                    false
                }
            };
            if changed {
                normalize_clipboard_macos();
                let mut g = match CLIP_CHANGE_COUNT.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                *g = send_i64(pb, "changeCount");
            }
        }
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
        let methods: [(&str, unsafe extern "C" fn(Id, Sel, Id)); 13] = [
            ("toggleEnabled:", on_toggle),
            ("selectTelex:", on_telex),
            ("selectVni:", on_vni),
            ("toggleSleep:", on_sleep),
            ("toggleAutostart:", on_autostart),
            ("normalizeClipboard:", on_clipboard),
            ("openSettings:", on_open_settings),
            ("onCheck:", on_check),
            ("onRadio:", on_radio),
            ("onPopup:", on_popup),
            ("onButton:", on_button),
            ("quitApp:", on_quit),
            ("tick:", on_tick),
        ];
        for (name, imp) in methods {
            class_addMethod(cls, sel(name), imp as *const c_void, TYPES_ACTION.as_ptr() as *const c_char);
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

        let menu = send_id(send0(class("NSMenu"), "alloc"), "initWithTitle:", nsstring("RustKey"));
        send_void_long(menu, "setAutoenablesItems:", 0);

        add_item(menu, "Bật bộ gõ  (CTRL+SHIFT / ALT+Z)", "toggleEnabled:", "", Item::Enabled, target);
        add_item(menu, "Telex  (Ctrl+Alt+M)", "selectTelex:", "", Item::Telex, target);
        add_item(menu, "VNI", "selectVni:", "", Item::Vni, target);
        add_item(menu, "Ngủ đông khi chơi game  (Ctrl+Alt+G)", "toggleSleep:", "", Item::Sleep, target);
        add_item(menu, "Khởi động cùng macOS", "toggleAutostart:", "", Item::Autostart, target);
        add_item(menu, "Chuẩn hoá Clipboard → Unicode", "normalizeClipboard:", "", Item::Clipboard, target);
        add_item(menu, "Cài đặt…  (Ctrl+Alt+S)", "openSettings:", "", Item::OpenSettings, target);
        add_item(menu, "Kết thúc", "quitApp:", "q", Item::Quit, target);

        send_void_id(status_item, "setMenu:", menu);
        refresh();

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

        let f: unsafe extern "C" fn(Id, Sel) = std::mem::transmute(objc_msgSend as *const ());
        f(app, sel("run"));
    }
}
