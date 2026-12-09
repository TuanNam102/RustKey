//! RustKey GUI — bản macOS: icon trên thanh menu (menu bar), menu tiếng Việt.
//!
//! Dùng AppKit trực tiếp qua Objective-C runtime, không cần crate ngoài.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::{c_char, c_void, CString};
use std::sync::Mutex;

use rustkey_core::platform;
use rustkey_core::settings::{self, Method};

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

#[link(name = "AppKit")]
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

unsafe fn send_void_long(recv: Id, name: &str, a: i64) {
    let f: unsafe extern "C" fn(Id, Sel, i64) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a);
}

unsafe fn send_void_f64(recv: Id, name: &str, a: f64) {
    let f: unsafe extern "C" fn(Id, Sel, f64) = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a);
}

unsafe fn send_id_f64(recv: Id, name: &str, a: f64) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a)
}

unsafe fn send_id_sel_id(recv: Id, name: &str, a: Sel, b: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Sel, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a, b)
}

unsafe fn send_id_sel_id_sel(recv: Id, name: &str, a: Sel, b: Id, c: Sel) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Sel, Id, Sel) -> Id =
        std::mem::transmute(objc_msgSend as *const ());
    f(recv, sel(name), a, b, c)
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

// ─────────────────────────── trạng thái menu ───────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Enabled,
    Telex,
    Vni,
    Sleep,
    Autostart,
    Quit,
}

static ITEMS: Mutex<Vec<(usize, Item)>> = Mutex::new(Vec::new());
static STATUS_ITEM: Mutex<usize> = Mutex::new(0);

fn remember(item: Id, kind: Item) {
    let mut g = match ITEMS.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    g.push((item as usize, kind));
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
            Item::Quit => false,
        };
        unsafe { send_void_long(item, "setState:", if on { 1 } else { 0 }) };
    }
    drop(g);

    // Tooltip cho icon trên thanh menu
    let status = match STATUS_ITEM.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    };
    if status != 0 {
        unsafe {
            let item = status as Id;
            let button = send0(item, "button");
            if !button.is_null() {
                let tip = format!(
                    "RustKey · {} · {}",
                    s.method.name(),
                    if s.enabled { "đang bật" } else { "đang tắt" }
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
        Item::Quit => std::process::exit(0),
    }
    refresh();
}

// ─────────────────────────── các hàm nhận sự kiện menu ───────────────────────────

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
unsafe extern "C" fn on_quit(_self: Id, _cmd: Sel, _sender: Id) {
    clicked(Item::Quit);
}
unsafe extern "C" fn on_tick(_self: Id, _cmd: Sel, _timer: Id) {
    let flags = settings::take_pending();
    if flags != 0 {
        refresh();
    }
}

const TYPES_ACTION: &[u8] = b"v@:@\0";
const TYPES_TICK: &[u8] = b"v@:@\0";

fn make_delegate() -> Id {
    unsafe {
        let ns_object = class("NSObject");
        let name = CString::new("RustKeyMenuDelegate").unwrap();
        let cls = objc_allocateClassPair(ns_object, name.as_ptr(), 0);
        if cls.is_null() {
            return std::ptr::null_mut();
        }
        let methods: [(&str, unsafe extern "C" fn(Id, Sel, Id)); 6] = [
            ("toggleEnabled:", on_toggle),
            ("selectTelex:", on_telex),
            ("selectVni:", on_vni),
            ("toggleSleep:", on_sleep),
            ("toggleAutostart:", on_autostart),
            ("quitApp:", on_quit),
        ];
        for (name, imp) in methods {
            class_addMethod(
                cls,
                sel(name),
                imp as *const c_void,
                TYPES_ACTION.as_ptr() as *const c_char,
            );
        }
        class_addMethod(
            cls,
            sel("tick:"),
            on_tick as *const c_void,
            TYPES_TICK.as_ptr() as *const c_char,
        );
        objc_registerClassPair(cls);

        let alloc: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        let init: unsafe extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        init(alloc(cls, sel("alloc")), sel("init"))
    }
}

fn add_item(menu: Id, title: &str, action: &str, key: &str, kind: Item, target: Id) {
    unsafe {
        let item = send_id_sel_id_sel(
            send0(class("NSMenuItem"), "alloc"),
            "initWithTitle:action:keyEquivalent:",
            sel(action),
            nsstring(title),
            sel(key),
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
        // Accessory: chỉ icon trên thanh menu, không chiếm Dock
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

        let menu = send_id(
            send0(class("NSMenu"), "alloc"),
            "initWithTitle:",
            nsstring("RustKey"),
        );
        send_void_long(menu, "setAutoenablesItems:", 0);

        add_item(menu, "Bật bộ gõ  (Ctrl+Alt+V)", "toggleEnabled:", "v", Item::Enabled, target);
        add_item(menu, "Telex  (Ctrl+Alt+M)", "selectTelex:", "", Item::Telex, target);
        add_item(menu, "VNI", "selectVni:", "", Item::Vni, target);
        add_item(menu, "Ngủ đông khi chơi game  (Ctrl+Alt+G)", "toggleSleep:", "g", Item::Sleep, target);
        add_item(menu, "Khởi động cùng macOS", "toggleAutostart:", "", Item::Autostart, target);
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

        // Vòng lặp chính của AppKit
        let f: unsafe extern "C" fn(Id, Sel) = std::mem::transmute(objc_msgSend as *const ());
        f(app, sel("run"));
    }
}
