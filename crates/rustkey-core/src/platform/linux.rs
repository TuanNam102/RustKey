//! Linux: đọc trực tiếp thiết bị bàn phím (/dev/input) + bơm phím qua uinput,
//! chữ có dấu bơm qua X11 (XTest + Unicode keysym).
//!
//! Vì sao phải grab thiết bị: ở tầng X11 không có cách "nuốt" phím, nên bộ gõ
//! phải đứng dưới X (evdev), chặn bàn phím thật rồi tự bơm lại.
//!
//! Cần quyền đọc /dev/input và /dev/uinput: chạy bằng sudo, hoặc cài udev rule
//! (xem README). Chỉ hỗ trợ phiên X11; Wayland thuần thì dùng IBus.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_ulong, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use crate::runtime::{Action, KeyEvent, KeyKind, Runtime, GAME_ACTIVE};

// ─────────────────────────── syscall tối thiểu ───────────────────────────

extern "C" {
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn write(fd: c_int, buf: *const c_void, n: usize) -> isize;
    fn ioctl(fd: c_int, req: c_ulong, ...) -> c_int;
    fn usleep(usec: u32) -> c_int;
}

#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

const O_RDONLY: c_int = 0;
const O_RDWR: c_int = 2;
const O_NONBLOCK: c_int = 0o4000;
const RTLD_LAZY: c_int = 1;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const SYN_REPORT: u16 = 0;

const KEY_MAX: u32 = 767;
const KEY_BACKSPACE: u16 = 14;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_A: u16 = 30;

const EVIOCGRAB: c_ulong = 0x4004_4590;
const EVIOCGNAME: c_ulong = 0x8040_4546; // _IOC(_IOC_READ, 'E', 0x06, 256)
const UI_SET_EVBIT: c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: c_ulong = 0x4004_5565;
const UI_DEV_CREATE: c_ulong = 0x5501;

/// Tên của thiết bị bàn phím ảo do RustKey tạo (dùng để tự lọc, tránh đọc sự kiện của chính mình).
const VIRTUAL_KBD_NAME: &[u8] = b"RustKey virtual keyboard";

#[repr(C)]
#[derive(Clone, Copy)]
struct TimeVal {
    sec: i64,
    usec: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent {
    time: TimeVal,
    type_: u16,
    code: u16,
    value: i32,
}

#[repr(C)]
struct UInputUserDev {
    name: [u8; 80],
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
    ff_effects_max: u32,
    absmax: [i32; 64],
    absmin: [i32; 64],
    absfuzz: [i32; 64],
    absflat: [i32; 64],
}

// ─────────────────────────── trạng thái chung ───────────────────────────

static RT: Mutex<Option<Runtime>> = Mutex::new(None);
static UINPUT_FD: AtomicI32 = AtomicI32::new(-1);

// ─────────────────────────── X11 (nạp động) ───────────────────────────

type Display = c_void;
type Window = c_ulong;
type KeySym = c_ulong;
type KeyCode = u8;

struct X11 {
    dpy: *mut Display,
    open_display: unsafe extern "C" fn(*const c_char) -> *mut Display,
    close_display: unsafe extern "C" fn(*mut Display) -> c_int,
    default_root_window: unsafe extern "C" fn(*mut Display) -> Window,
    default_screen: unsafe extern "C" fn(*mut Display) -> c_int,
    display_width: unsafe extern "C" fn(*mut Display, c_int) -> c_int,
    display_height: unsafe extern "C" fn(*mut Display, c_int) -> c_int,
    display_keycodes: unsafe extern "C" fn(*mut Display, *mut c_int, *mut c_int) -> c_int,
    get_keyboard_mapping:
        unsafe extern "C" fn(*mut Display, c_int, c_int, *mut c_int) -> *mut KeySym,
    change_keyboard_mapping: unsafe extern "C" fn(*mut Display, c_int, c_int, *mut KeySym, c_int) -> c_int,
    keysym_to_keycode: unsafe extern "C" fn(*mut Display, KeySym) -> KeyCode,
    sync: unsafe extern "C" fn(*mut Display, c_int) -> c_int,
    flush: unsafe extern "C" fn(*mut Display) -> c_int,
    xfree: unsafe extern "C" fn(*mut c_void) -> c_int,
    intern_atom: unsafe extern "C" fn(*mut Display, *const c_char, c_int) -> c_ulong,
    get_window_property: unsafe extern "C" fn(
        *mut Display,
        Window,
        c_ulong,
        c_long,
        c_long,
        c_int,
        c_ulong,
        *mut c_ulong,
        *mut c_int,
        *mut c_ulong,
        *mut c_ulong,
        *mut *mut u8,
    ) -> c_int,
    get_window_attributes: unsafe extern "C" fn(*mut Display, Window, *mut XWindowAttributes) -> c_int,
    // XTest
    fake_key_event: unsafe extern "C" fn(*mut Display, c_uint_keycode, c_int, c_ulong) -> c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XWindowAttributesRaw {
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    border_width: c_int,
    depth: c_int,
    visual: *mut c_void,
    root: Window,
    class: c_int,
    bit_gravity: c_int,
    win_gravity: c_int,
    backing_store: c_int,
    backing_planes: c_ulong,
    backing_pixel: c_ulong,
    save_under: c_int,
    colormap: c_ulong,
    map_installed: c_int,
    map_state: c_int,
    all_event_masks: c_long,
    your_event_mask: c_long,
    do_not_propagate_mask: c_long,
    override_redirect: c_int,
    screen: *mut c_void,
}

type XWindowAttributes = XWindowAttributesRaw;
type c_uint_keycode = u32;

unsafe fn load_sym(handle: *mut c_void, name: &str) -> *mut c_void {
    let c = CString::new(name).unwrap();
    dlsym(handle, c.as_ptr())
}

unsafe impl Send for X11 {}
unsafe impl Sync for X11 {}

static X11_HANDLE: OnceLock<Option<X11>> = OnceLock::new();

fn x11() -> Option<&'static X11> {
    X11_HANDLE
        .get_or_init(|| unsafe { load_x11() })
        .as_ref()
}

unsafe fn load_x11() -> Option<X11> {
    let libx = dlopen(
        CString::new("libX11.so.6").unwrap().as_ptr(),
        RTLD_LAZY,
    );
    if libx.is_null() {
        return None;
    }
    let libxtst = dlopen(CString::new("libXtst.so.6").unwrap().as_ptr(), RTLD_LAZY);
    if libxtst.is_null() {
        return None;
    }
    let open_display: unsafe extern "C" fn(*const c_char) -> *mut Display =
        std::mem::transmute(load_sym(libx, "XOpenDisplay"));
    let dpy = (open_display)(std::ptr::null());
    if dpy.is_null() {
        return None;
    }
    Some(X11 {
        dpy,
        open_display,
        close_display: std::mem::transmute(load_sym(libx, "XCloseDisplay")),
        default_root_window: std::mem::transmute(load_sym(libx, "XDefaultRootWindow")),
        default_screen: std::mem::transmute(load_sym(libx, "XDefaultScreen")),
        display_width: std::mem::transmute(load_sym(libx, "XDisplayWidth")),
        display_height: std::mem::transmute(load_sym(libx, "XDisplayHeight")),
        display_keycodes: std::mem::transmute(load_sym(libx, "XDisplayKeycodes")),
        get_keyboard_mapping: std::mem::transmute(load_sym(libx, "XGetKeyboardMapping")),
        change_keyboard_mapping: std::mem::transmute(load_sym(libx, "XChangeKeyboardMapping")),
        keysym_to_keycode: std::mem::transmute(load_sym(libx, "XKeysymToKeycode")),
        sync: std::mem::transmute(load_sym(libx, "XSync")),
        flush: std::mem::transmute(load_sym(libx, "XFlush")),
        xfree: std::mem::transmute(load_sym(libx, "XFree")),
        intern_atom: std::mem::transmute(load_sym(libx, "XInternAtom")),
        get_window_property: std::mem::transmute(load_sym(libx, "XGetWindowProperty")),
        get_window_attributes: std::mem::transmute(load_sym(libx, "XGetWindowAttributes")),
        fake_key_event: std::mem::transmute(load_sym(libxtst, "XTestFakeKeyEvent")),
    })
}

/// Bơm một ký tự ở tầng X11.
unsafe fn type_char(x: &X11, c: char) {
    // ASCII: dùng keycode có sẵn, cần Shift cho chữ hoa / ký tự shift
    if c.is_ascii() && !c.is_ascii_control() {
        let (sym, need_shift) = ascii_to_keysym(c);
        let kc = (x.keysym_to_keycode)(x.dpy, sym);
        if kc != 0 {
            let shift_kc = (x.keysym_to_keycode)(x.dpy, 0xffe1 /* XK_Shift_L */);
            if need_shift {
                (x.fake_key_event)(x.dpy, shift_kc as u32, 1, 0);
            }
            (x.fake_key_event)(x.dpy, kc as u32, 1, 0);
            (x.fake_key_event)(x.dpy, kc as u32, 0, 0);
            if need_shift {
                (x.fake_key_event)(x.dpy, shift_kc as u32, 0, 0);
            }
            (x.flush)(x.dpy);
            return;
        }
    }

    // Unicode: mượn một keycode trống, gán keysym Unicode, bấm rồi trả lại
    let spare = match find_spare_keycode(x) {
        Some(k) => k,
        None => return,
    };
    let keysym: KeySym = 0x0100_0000 + (c as u32 as KeySym);
    let mut syms = [keysym];
    (x.change_keyboard_mapping)(x.dpy, spare as c_int, 1, syms.as_mut_ptr(), 1);
    (x.sync)(x.dpy, 0);
    (x.fake_key_event)(x.dpy, spare as u32, 1, 0);
    (x.fake_key_event)(x.dpy, spare as u32, 0, 0);
    (x.flush)(x.dpy);
    usleep(2000);
    // trả keycode về trống
    let mut none = [0 as KeySym];
    (x.change_keyboard_mapping)(x.dpy, spare as c_int, 1, none.as_mut_ptr(), 1);
    (x.sync)(x.dpy, 0);
}

unsafe fn find_spare_keycode(x: &X11) -> Option<u8> {
    let mut min: c_int = 0;
    let mut max: c_int = 0;
    (x.display_keycodes)(x.dpy, &mut min, &mut max);
    let mut per = 0;
    let map = (x.get_keyboard_mapping)(x.dpy, min, max - min + 1, &mut per);
    if map.is_null() || per <= 0 {
        return None;
    }
    let total = ((max - min + 1) * per) as usize;
    let slice = std::slice::from_raw_parts(map, total);
    let mut found = None;
    // bỏ qua 8 keycode đầu (thường là các phím đặc biệt) và tìm keycode trống
    for kc in (min + 8)..=max {
        let start = ((kc - min) * per) as usize;
        if start + per as usize > slice.len() {
            break;
        }
        if slice[start..start + per as usize].iter().all(|&s| s == 0) {
            found = Some(kc as u8);
            break;
        }
    }
    (x.xfree)(map as *mut c_void);
    found
}

fn ascii_to_keysym(c: char) -> (KeySym, bool) {
    let u = c as u32;
    let need_shift = c.is_ascii_uppercase();
    (u as KeySym, need_shift)
}

// ─────────────────────────── uinput ───────────────────────────

fn create_uinput() -> c_int {
    unsafe {
        let fd = open(CString::new("/dev/uinput").unwrap().as_ptr(), O_RDWR);
        if fd < 0 {
            return -1;
        }
        ioctl(fd, UI_SET_EVBIT, EV_KEY as c_int);
        ioctl(fd, UI_SET_EVBIT, EV_SYN as c_int);
        for code in 1..=KEY_MAX {
            ioctl(fd, UI_SET_KEYBIT, code as c_int);
        }
        let mut dev: UInputUserDev = std::mem::zeroed();
        let name = b"RustKey virtual keyboard";
        dev.name[..name.len()].copy_from_slice(name);
        dev.bustype = 0x03; // BUS_USB
        dev.vendor = 0x1209;
        dev.product = 0x0001;
        let p = &dev as *const UInputUserDev as *const c_void;
        if write(fd, p, std::mem::size_of::<UInputUserDev>()) < 0 {
            close(fd);
            return -1;
        }
        if ioctl(fd, UI_DEV_CREATE) < 0 {
            close(fd);
            return -1;
        }
        usleep(150_000);
        fd
    }
}

unsafe fn emit(fd: c_int, type_: u16, code: u16, value: i32) {
    let ev = InputEvent {
        time: TimeVal { sec: 0, usec: 0 },
        type_,
        code,
        value,
    };
    write(fd, &ev as *const InputEvent as *const c_void, std::mem::size_of::<InputEvent>());
    let syn = InputEvent {
        time: TimeVal { sec: 0, usec: 0 },
        type_: EV_SYN,
        code: SYN_REPORT,
        value: 0,
    };
    write(fd, &syn as *const InputEvent as *const c_void, std::mem::size_of::<InputEvent>());
}

unsafe fn tap_key(fd: c_int, code: u16) {
    emit(fd, EV_KEY, code, 1);
    emit(fd, EV_KEY, code, 0);
}

// ─────────────────────────── xử lý phím ───────────────────────────

unsafe fn handle_key(ev_dev: InputEvent, fd: c_int, mods: &mut Mods) {
    if ev_dev.type_ != EV_KEY {
        // vẫn chuyển tiếp các sự kiện khác (EV_REL, EV_MSC...) để không mất dữ liệu
        emit(fd, ev_dev.type_, ev_dev.code, ev_dev.value);
        return;
    }

    // cập nhật trạng thái phím bổ trợ
    let modifier = matches!(ev_dev.code, 42 | 54 | 29 | 97 | 56 | 100 | 125 | 126);
    match ev_dev.code {
        42 | 54 => mods.shift = ev_dev.value != 0,
        29 | 97 => mods.ctrl = ev_dev.value != 0,
        56 | 100 => mods.alt = ev_dev.value != 0,
        _ => {}
    }

    if modifier {
        if ev_dev.value != 2 {
            let mut guard = match RT.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if let Some(rt) = guard.as_mut() {
                rt.on_modifier(mods.ctrl, mods.shift, mods.alt);
            }
        }
        emit(fd, EV_KEY, ev_dev.code, if ev_dev.value == 0 { 0 } else { 1 });
        return;
    }

    // Bỏ qua phím nhả (value==0) và phím lặp (value==2) — chỉ xử lý nhấn lần đầu (value==1).
    if ev_dev.value == 0 {
        emit(fd, EV_KEY, ev_dev.code, 0);
        return;
    }
    if ev_dev.value == 2 {
        // Key repeat: không xử lý IME, chỉ chuyển tiếp để OS xử lý bình thường.
        emit(fd, EV_KEY, ev_dev.code, 1);
        return;
    }

    let kev = key_event(ev_dev.code, mods.shift, mods.ctrl, mods.alt);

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
        Action::Pass => emit(fd, EV_KEY, ev_dev.code, 1),
        Action::Swallow => {}
        Action::Rewrite { backspaces, text } => {
            for _ in 0..backspaces {
                tap_key(fd, KEY_BACKSPACE);
                usleep(1500);
            }
            if !text.is_empty() {
                if let Some(x) = x11() {
                    for c in text.chars() {
                        type_char(x, c);
                        usleep(4000);
                    }
                } else {
                    // Không có X11: gửi các ký tự ASCII qua uinput keycode.
                    // Các ký tự non-ASCII (Vietnamese có dấu) không thể gửi thiếu X11,
                    // chúng sẽ bị bỏ qua để không gây treo.
                    for c in text.chars() {
                        if let Some(code) = ascii_to_evdev(c) {
                            tap_key(fd, code);
                            usleep(1500);
                        }
                    }
                }
            }
        }
    }
}

/// Ánh xạ ký tự ASCII sang evdev keycode (dùng khi không có X11).
fn ascii_to_evdev(c: char) -> Option<u16> {
    let c = c.to_ascii_lowercase();
    match c {
        'a' => Some(30), 'b' => Some(48), 'c' => Some(46), 'd' => Some(32),
        'e' => Some(18), 'f' => Some(33), 'g' => Some(34), 'h' => Some(35),
        'i' => Some(23), 'j' => Some(36), 'k' => Some(37), 'l' => Some(38),
        'm' => Some(50), 'n' => Some(49), 'o' => Some(24), 'p' => Some(25),
        'q' => Some(16), 'r' => Some(19), 's' => Some(31), 't' => Some(20),
        'u' => Some(22), 'v' => Some(47), 'w' => Some(17), 'x' => Some(45),
        'y' => Some(21), 'z' => Some(44),
        '0' => Some(11), '1' => Some(2), '2' => Some(3), '3' => Some(4),
        '4' => Some(5), '5' => Some(6), '6' => Some(7), '7' => Some(8),
        '8' => Some(9), '9' => Some(10),
        ' ' => Some(57),
        _ => None,
    }
}

#[derive(Default)]
struct Mods {
    shift: bool,
    ctrl: bool,
    alt: bool,
}

fn key_event(code: u16, shift: bool, ctrl: bool, alt: bool) -> KeyEvent {
    let named = |k: KeyKind| KeyEvent::named(k, ctrl, alt, shift);
    match code {
        KEY_BACKSPACE => named(KeyKind::Backspace),
        28 => named(KeyKind::Enter),
        15 => named(KeyKind::Tab),
        1 => named(KeyKind::Escape),
        57 => named(KeyKind::Char(' ')),
        _ => match evdev_char(code, shift) {
            Some(c) => KeyEvent {
                kind: KeyKind::Char(c),
                ctrl,
                alt,
                shift,
            },
            None => named(KeyKind::Other),
        },
    }
}

fn evdev_char(code: u16, shift: bool) -> Option<char> {
    let c = match code {
        2 => '1',
        3 => '2',
        4 => '3',
        5 => '4',
        6 => '5',
        7 => '6',
        8 => '7',
        9 => '8',
        10 => '9',
        11 => '0',
        12 => '-',
        13 => '=',
        16 => 'q',
        17 => 'w',
        18 => 'e',
        19 => 'r',
        20 => 't',
        21 => 'y',
        22 => 'u',
        23 => 'i',
        24 => 'o',
        25 => 'p',
        26 => '[',
        27 => ']',
        30 => 'a',
        31 => 's',
        32 => 'd',
        33 => 'f',
        34 => 'g',
        35 => 'h',
        36 => 'j',
        37 => 'k',
        38 => 'l',
        39 => ';',
        40 => '\'',
        41 => '`',
        43 => '\\',
        44 => 'z',
        45 => 'x',
        46 => 'c',
        47 => 'v',
        48 => 'b',
        49 => 'n',
        50 => 'm',
        51 => ',',
        52 => '.',
        53 => '/',
        _ => return None,
    };
    Some(if shift { c.to_ascii_uppercase() } else { c })
}

// ─────────────────────────── dò game fullscreen (X11) ───────────────────────────

fn is_fullscreen(x: &X11) -> bool {
    unsafe {
        let root = (x.default_root_window)(x.dpy);
        let atom_name = CString::new("_NET_ACTIVE_WINDOW").unwrap();
        let atom = (x.intern_atom)(x.dpy, atom_name.as_ptr(), 0);
        let mut actual_type: c_ulong = 0;
        let mut actual_format: c_int = 0;
        let mut nitems: c_ulong = 0;
        let mut bytes_after: c_ulong = 0;
        let mut prop: *mut u8 = std::ptr::null_mut();
        let ok = (x.get_window_property)(
            x.dpy,
            root,
            atom,
            0,
            1,
            0,          // AnyPropertyType
            33,         // XA_WINDOW
            &mut actual_type,
            &mut actual_format,
            &mut nitems,
            &mut bytes_after,
            &mut prop,
        );
        if ok != 0 || prop.is_null() || nitems == 0 {
            return false;
        }
        let win = *(prop as *const Window);
        let mut attrs: XWindowAttributesRaw = std::mem::zeroed();
        let r = (x.get_window_attributes)(x.dpy, win, &mut attrs);
        (x.xfree)(prop as *mut c_void);
        if r == 0 {
            return false;
        }
        let screen = (x.default_screen)(x.dpy);
        let sw = (x.display_width)(x.dpy, screen);
        let sh = (x.display_height)(x.dpy, screen);
        attrs.width >= sw && attrs.height >= sh
    }
}

// ─────────────────────────── chạy ───────────────────────────

fn watcher() {
    loop {
        thread::sleep(Duration::from_millis(1500));
        if let Some(x) = x11() {
            let fs = is_fullscreen(x);
            GAME_ACTIVE.store(fs, Ordering::Relaxed);
            let mut guard = match RT.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if let Some(rt) = guard.as_mut() {
                if let Some(msg) = rt.poll_game() {
                    if !SILENT.load(Ordering::Relaxed) {
                        println!("{}", msg);
                        println!("{}", rt.status_line());
                    }
                }
            }
        }
    }
}

fn device_has_keys(fd: c_int) -> bool {
    unsafe {
        let mut bits = [0u8; 96]; // EV_MAX/8 + 1
        let len = bits.len() as c_ulong;
        let req: c_ulong = (2u64 << 30) | (len << 16) | (0x45 << 8) | 0x20; // EVIOCGBIT(0, len)
        if ioctl(fd, req, bits.as_mut_ptr()) < 0 {
            return false;
        }
        if bits[0] & 0b10 == 0 {
            return false; // không có EV_KEY
        }
        let mut keybits = [0u8; 96];
        let req2: c_ulong = (2u64 << 30) | (len << 16) | (0x45 << 8) | (0x20 + 1); // EVIOCGBIT(KEY)
        if ioctl(fd, req2, keybits.as_mut_ptr()) < 0 {
            return false;
        }
        // có phím A?
        let byte = (KEY_A / 8) as usize;
        keybits[byte] & (1 << (KEY_A % 8)) != 0
    }
}

/// Trả về true nếu thiết bị là bàn phím ảo do RustKey tạo (tên khớp VIRTUAL_KBD_NAME).
/// Dùng để tránh đọc sự kiện của chính bản thân → gây vòng lặp vô hạn.
fn is_virtual_keyboard(fd: c_int) -> bool {
    unsafe {
        let mut name = [0u8; 256];
        let req: c_ulong = EVIOCGNAME | ((name.len() as c_ulong) << 16);
        if ioctl(fd, req, name.as_mut_ptr() as *mut c_void) < 0 {
            return false;
        }
        let len = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        name.get(..len) == Some(VIRTUAL_KBD_NAME)
    }
}

fn spawn_reader(path: String) {
    thread::spawn(move || unsafe {
        let cpath = match CString::new(path.clone()) {
            Ok(p) => p,
            Err(_) => return,
        };
        let fd = open(cpath.as_ptr(), O_RDONLY | O_NONBLOCK);
        if fd < 0 {
            return;
        }
        // Bỏ qua bàn phím ảo của chính RustKey để tránh đọc sự kiện tự sinh → vòng lặp vô hạn.
        if is_virtual_keyboard(fd) {
            close(fd);
            return;
        }
        if !device_has_keys(fd) {
            close(fd);
            return;
        }
        if ioctl(fd, EVIOCGRAB, 1 as c_int) < 0 {
            eprintln!("Không grab được {} (cần sudo / udev rule)", path);
            close(fd);
            return;
        }
        let ufd = UINPUT_FD.load(Ordering::Relaxed);
        let mut mods = Mods::default();
        let mut buf = [0u8; std::mem::size_of::<InputEvent>() * 64];
        loop {
            let n = read(fd, buf.as_mut_ptr() as *mut c_void, buf.len());
            if n <= 0 {
                thread::sleep(Duration::from_millis(5));
                continue;
            }
            let count = n as usize / std::mem::size_of::<InputEvent>();
            for i in 0..count {
                let ev = std::ptr::read_unaligned(
                    buf.as_ptr().add(i * std::mem::size_of::<InputEvent>()) as *const InputEvent,
                );
                handle_key(ev, ufd, &mut mods);
            }
        }
    });
}

static SILENT: AtomicBool = AtomicBool::new(false);

/// Khởi động phần đọc bàn phím + bơm phím. Trả về false nếu thiếu quyền /dev/uinput.
pub fn start_backend() -> bool {
    let fd = create_uinput();
    if fd < 0 {
        return false;
    }
    UINPUT_FD.store(fd, Ordering::Relaxed);

    {
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        *guard = Some(Runtime::new());
    }

    thread::spawn(watcher);
    for i in 0..32 {
        let path = format!("/dev/input/event{}", i);
        if std::path::Path::new(&path).exists() {
            spawn_reader(path);
        }
    }
    true
}

/// Bản console: chạy nền và giữ tiến trình sống.
pub fn run_console() {
    SILENT.store(false, Ordering::Relaxed);
    println!("RustKey 1.1.0 — bộ gõ tiếng Việt (Linux)");
    println!("{}", Runtime::new().status_line());
    println!("Ctrl+Alt+V bật/tắt · Ctrl+Alt+M Telex/VNI · Ctrl+Alt+G ngủ đông khi chơi game");
    println!("Bản có giao diện: chạy ./RustKey (icon trong cửa sổ, ẩn xuống khay đồng hồ).\n");

    if !start_backend() {
        eprintln!("Không mở được /dev/uinput. Chạy: sudo ./RustKey  (hoặc cài udev rule trong README)");
        return;
    }
    if x11().is_none() {
        println!("Không thấy X11 — chữ có dấu sẽ không bơm được (Wayland?). Khuyến nghị dùng IBus.");
    }
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

// ─────────────────────────── khởi động cùng phiên đăng nhập ───────────────────────────

fn autostart_file() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("rustkey.desktop"))
}

pub fn autostart_enabled() -> bool {
    autostart_file().map(|p| p.exists()).unwrap_or(false)
}

pub fn set_autostart(on: bool) -> bool {
    let path = match autostart_file() {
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
        .unwrap_or_else(|_| "rustkey-gui".to_string());
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=RustKey\nComment=Bộ gõ tiếng Việt\nExec={}\nX-GNOME-Autostart-enabled=true\nTerminal=false\n",
        exe
    );
    std::fs::write(&path, entry).is_ok()
}

/// Ứng dụng foreground — chưa hỗ trợ trên Linux (dùng cho cấu hình theo ứng dụng).
pub fn foreground_app() -> Option<String> {
    None
}

