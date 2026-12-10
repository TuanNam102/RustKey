//! RustKey GUI — bản Linux: cửa sổ cài đặt X11 (vẽ trực tiếp, không cần GTK).
//!
//! Chữ có dấu vẽ bằng Xft (khử răng cưa), nếu máy không có libXft thì tự
//! quay về font lõi của X11.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::ptr;

use rustkey_core::platform;
use rustkey_core::settings::{self, Method};

// ─────────────────────────── X11 tối thiểu ───────────────────────────

type Display = c_void;
type Window = c_ulong;
type Drawable = c_ulong;
type Gc = *mut c_void;
type Visual = c_void;
type Colormap = c_ulong;

#[repr(C)]
#[derive(Clone, Copy)]
struct XClientMessageEvent {
    type_: c_int,
    _pad0: c_int,
    serial: c_ulong,
    send_event: c_int,
    _pad1: c_int,
    display: *mut Display,
    window: Window,
    message_type: c_ulong,
    format: c_int,
    _pad2: c_int,
    data: [c_long_t; 5],
}

type c_long_t = i64;

#[repr(C)]
#[derive(Clone, Copy)]
struct XButtonEvent {
    type_: c_int,
    _pad0: c_int,
    serial: c_ulong,
    send_event: c_int,
    _pad1: c_int,
    display: *mut Display,
    window: Window,
    root: Window,
    subwindow: Window,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    button: c_uint,
    same_screen: c_int,
    _pad2: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XExposeEvent {
    type_: c_int,
    _pad0: c_int,
    serial: c_ulong,
    send_event: c_int,
    _pad1: c_int,
    display: *mut Display,
    window: Window,
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    count: c_int,
    _pad2: c_int,
}

#[repr(C)]
union XEvent {
    pad: [u8; 192],
    button: XButtonEvent,
    expose: XExposeEvent,
    client: XClientMessageEvent,
}

#[repr(C)]
struct XRenderColor {
    red: u16,
    green: u16,
    blue: u16,
    alpha: u16,
}

#[repr(C)]
struct XftColor {
    pixel: c_ulong,
    color: XRenderColor,
}

#[repr(C)]
#[derive(Default)]
struct XGlyphInfo {
    width: u16,
    height: u16,
    x: i16,
    y: i16,
    x_off: i16,
    y_off: i16,
}

// ─────────────────────────── nạp thư viện lúc chạy ───────────────────────────

extern "C" {
    fn dlopen(path: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}

const RTLD_LAZY: c_int = 1;

fn sym(h: *mut c_void, name: &str) -> *mut c_void {
    let c = CString::new(name).unwrap();
    unsafe { dlsym(h, c.as_ptr()) }
}

struct Xlib {
    h: *mut c_void,
    OpenDisplay: unsafe extern "C" fn(*const c_char) -> *mut Display,
    CloseDisplay: unsafe extern "C" fn(*mut Display) -> c_int,
    DefaultScreen: unsafe extern "C" fn(*mut Display) -> c_int,
    DefaultVisual: unsafe extern "C" fn(*mut Display, c_int) -> *mut Visual,
    DefaultColormap: unsafe extern "C" fn(*mut Display, c_int) -> Colormap,
    RootWindow: unsafe extern "C" fn(*mut Display, c_int) -> Window,
    CreateSimpleWindow:
        unsafe extern "C" fn(*mut Display, Window, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong) -> Window,
    StoreName: unsafe extern "C" fn(*mut Display, Window, *const c_char) -> c_int,
    SelectInput: unsafe extern "C" fn(*mut Display, Window, c_long_t) -> c_int,
    MapWindow: unsafe extern "C" fn(*mut Display, Window) -> c_int,
    UnmapWindow: unsafe extern "C" fn(*mut Display, Window) -> c_int,
    Flush: unsafe extern "C" fn(*mut Display) -> c_int,
    Sync: unsafe extern "C" fn(*mut Display, c_int) -> c_int,
    Pending: unsafe extern "C" fn(*mut Display) -> c_int,
    NextEvent: unsafe extern "C" fn(*mut Display, *mut XEvent) -> c_int,
    DestroyWindow: unsafe extern "C" fn(*mut Display, Window) -> c_int,
    CreateGc: unsafe extern "C" fn(*mut Display, Drawable, c_ulong, *const c_void) -> Gc,
    SetForeground: unsafe extern "C" fn(*mut Display, Gc, c_ulong) -> c_int,
    SetLineAttributes: unsafe extern "C" fn(*mut Display, Gc, c_uint, c_int, c_int, c_int) -> c_int,
    FillRectangle: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint) -> c_int,
    DrawRectangle: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint) -> c_int,
    DrawLine: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_int, c_int) -> c_int,
    FillArc: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint, c_int, c_int) -> c_int,
    DrawArc: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint, c_int, c_int) -> c_int,
    DrawString: unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, *const c_char, c_int) -> c_int,
    SetWMProtocols: unsafe extern "C" fn(*mut Display, Window, *mut c_ulong, c_int) -> c_int,
    InternAtom: unsafe extern "C" fn(*mut Display, *const c_char, c_int) -> c_ulong,
}

struct Xft {
    OpenName: unsafe extern "C" fn(*mut Display, c_int, *const c_char) -> *mut c_void,
    DrawCreate: unsafe extern "C" fn(*mut Display, Drawable, *mut Visual, Colormap) -> *mut c_void,
    DrawDestroy: unsafe extern "C" fn(*mut c_void),
    ColorAllocValue:
        unsafe extern "C" fn(*mut Display, *mut Visual, Colormap, *const XRenderColor, *mut XftColor) -> c_int,
    DrawStringUtf8:
        unsafe extern "C" fn(*mut c_void, *const XftColor, *mut c_void, c_int, c_int, *const u8, c_uint),
    DrawRect: unsafe extern "C" fn(*mut c_void, *const XftColor, c_int, c_int, c_uint, c_uint),
    TextExtentsUtf8:
        unsafe extern "C" fn(*mut Display, *mut c_void, *const u8, c_uint, *mut XGlyphInfo),
}

struct Gui {
    x: Xlib,
    xft: Option<Xft>,
    dpy: *mut Display,
    win: Window,
    screen: c_int,
    visual: *mut Visual,
    cmap: Colormap,
    gc: Gc,
    width: c_int,
    height: c_int,
    draw: *mut c_void,
    font: *mut c_void,
    font_bold: *mut c_void,
    font_small: *mut c_void,
    bg: c_ulong,
    card: c_ulong,
    brand: c_ulong,
    white: c_ulong,
    border: c_ulong,
    mapped: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> c_ulong {
    // TrueColor 24-bit: pixel = R<<16 | G<<8 | B
    ((r as c_ulong) << 16) | ((g as c_ulong) << 8) | (b as c_ulong)
}

macro_rules! load {
    ($h:expr, $s:expr, $t:ty) => {{
        let p = sym($h, $s);
        if p.is_null() {
            return None;
        }
        unsafe { std::mem::transmute::<*mut c_void, $t>(p) }
    }};
}

fn load_xlib() -> Option<Xlib> {
    unsafe {
        let h = dlopen(CString::new("libX11.so.6").ok()?.as_ptr(), RTLD_LAZY);
        if h.is_null() {
            return None;
        }
        Some(Xlib {
            h,
            OpenDisplay: load!(h, "XOpenDisplay", unsafe extern "C" fn(*const c_char) -> *mut Display),
            CloseDisplay: load!(h, "XCloseDisplay", unsafe extern "C" fn(*mut Display) -> c_int),
            DefaultScreen: load!(h, "XDefaultScreen", unsafe extern "C" fn(*mut Display) -> c_int),
            DefaultVisual: load!(h, "XDefaultVisual", unsafe extern "C" fn(*mut Display, c_int) -> *mut Visual),
            DefaultColormap: load!(h, "XDefaultColormap", unsafe extern "C" fn(*mut Display, c_int) -> Colormap),
            RootWindow: load!(h, "XRootWindow", unsafe extern "C" fn(*mut Display, c_int) -> Window),
            CreateSimpleWindow: load!(
                h,
                "XCreateSimpleWindow",
                unsafe extern "C" fn(*mut Display, Window, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong) -> Window
            ),
            StoreName: load!(h, "XStoreName", unsafe extern "C" fn(*mut Display, Window, *const c_char) -> c_int),
            SelectInput: load!(h, "XSelectInput", unsafe extern "C" fn(*mut Display, Window, c_long_t) -> c_int),
            MapWindow: load!(h, "XMapWindow", unsafe extern "C" fn(*mut Display, Window) -> c_int),
            UnmapWindow: load!(h, "XUnmapWindow", unsafe extern "C" fn(*mut Display, Window) -> c_int),
            Flush: load!(h, "XFlush", unsafe extern "C" fn(*mut Display) -> c_int),
            Sync: load!(h, "XSync", unsafe extern "C" fn(*mut Display, c_int) -> c_int),
            Pending: load!(h, "XPending", unsafe extern "C" fn(*mut Display) -> c_int),
            NextEvent: load!(h, "XNextEvent", unsafe extern "C" fn(*mut Display, *mut XEvent) -> c_int),
            DestroyWindow: load!(h, "XDestroyWindow", unsafe extern "C" fn(*mut Display, Window) -> c_int),
            CreateGc: load!(h, "XCreateGC", unsafe extern "C" fn(*mut Display, Drawable, c_ulong, *const c_void) -> Gc),
            SetForeground: load!(h, "XSetForeground", unsafe extern "C" fn(*mut Display, Gc, c_ulong) -> c_int),
            SetLineAttributes: load!(h, "XSetLineAttributes", unsafe extern "C" fn(*mut Display, Gc, c_uint, c_int, c_int, c_int) -> c_int),
            FillRectangle: load!(h, "XFillRectangle", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint) -> c_int),
            DrawRectangle: load!(h, "XDrawRectangle", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint) -> c_int),
            DrawLine: load!(h, "XDrawLine", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_int, c_int) -> c_int),
            FillArc: load!(h, "XFillArc", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint, c_int, c_int) -> c_int),
            DrawArc: load!(h, "XDrawArc", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, c_uint, c_uint, c_int, c_int) -> c_int),
            DrawString: load!(h, "XDrawString", unsafe extern "C" fn(*mut Display, Drawable, Gc, c_int, c_int, *const c_char, c_int) -> c_int),
            SetWMProtocols: load!(h, "XSetWMProtocols", unsafe extern "C" fn(*mut Display, Window, *mut c_ulong, c_int) -> c_int),
            InternAtom: load!(h, "XInternAtom", unsafe extern "C" fn(*mut Display, *const c_char, c_int) -> c_ulong),
        })
    }
}

fn load_xft() -> Option<Xft> {
    unsafe {
        let h = dlopen(CString::new("libXft.so.2").ok()?.as_ptr(), RTLD_LAZY);
        if h.is_null() {
            return None;
        }
        Some(Xft {
            OpenName: load!(h, "XftFontOpenName", unsafe extern "C" fn(*mut Display, c_int, *const c_char) -> *mut c_void),
            DrawCreate: load!(h, "XftDrawCreate", unsafe extern "C" fn(*mut Display, Drawable, *mut Visual, Colormap) -> *mut c_void),
            DrawDestroy: load!(h, "XftDrawDestroy", unsafe extern "C" fn(*mut c_void)),
            ColorAllocValue: load!(
                h,
                "XftColorAllocValue",
                unsafe extern "C" fn(*mut Display, *mut Visual, Colormap, *const XRenderColor, *mut XftColor) -> c_int
            ),
            DrawStringUtf8: load!(
                h,
                "XftDrawStringUtf8",
                unsafe extern "C" fn(*mut c_void, *const XftColor, *mut c_void, c_int, c_int, *const u8, c_uint)
            ),
            DrawRect: load!(h, "XftDrawRect", unsafe extern "C" fn(*mut c_void, *const XftColor, c_int, c_int, c_uint, c_uint)),
            TextExtentsUtf8: load!(
                h,
                "XftTextExtentsUtf8",
                unsafe extern "C" fn(*mut Display, *mut c_void, *const u8, c_uint, *mut XGlyphInfo)
            ),
        })
    }
}

// ─────────────────────────── vẽ ───────────────────────────

impl Gui {
    unsafe fn fill(&self, color: c_ulong, x: c_int, y: c_int, w: c_int, h: c_int) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.FillRectangle)(self.dpy, self.win, self.gc, x, y, w as c_uint, h as c_uint);
    }

    unsafe fn line(&self, color: c_ulong, x1: c_int, y1: c_int, x2: c_int, y2: c_int, width: c_uint) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.SetLineAttributes)(self.dpy, self.gc, width, 0 /*LineSolid*/, 0 /*CapButt*/, 0 /*JoinMiter*/);
        (self.x.DrawLine)(self.dpy, self.win, self.gc, x1, y1, x2, y2);
        (self.x.SetLineAttributes)(self.dpy, self.gc, 1, 0, 0, 0);
    }

    unsafe fn rect(&self, color: c_ulong, x: c_int, y: c_int, w: c_int, h: c_int) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.DrawRectangle)(self.dpy, self.win, self.gc, x, y, w as c_uint, h as c_uint);
    }

    unsafe fn text_at(&self, font: *mut c_void, color: u32, x: c_int, baseline: c_int, s: &str) {
        if let Some(xft) = &self.xft {
            let mut c = XftColor { pixel: 0, color: XRenderColor { red: 0, green: 0, blue: 0, alpha: 0xFFFF } };
            // color dạng 0xRRGGBB
            let rc = XRenderColor {
                red: (((color >> 16) & 0xFF) as u16) * 0x101,
                green: (((color >> 8) & 0xFF) as u16) * 0x101,
                blue: ((color & 0xFF) as u16) * 0x101,
                alpha: 0xFFFF,
            };
            (xft.ColorAllocValue)(self.dpy, self.visual, self.cmap, &rc, &mut c);
            let bytes = s.as_bytes();
            (xft.DrawStringUtf8)(self.draw, &c, font, x, baseline, bytes.as_ptr(), bytes.len() as c_uint);
        } else {
            (self.x.SetForeground)(self.dpy, self.gc, color as c_ulong);
            let c = CString::new(s).unwrap();
            (self.x.DrawString)(self.dpy, self.win, self.gc, x, baseline, c.as_ptr(), s.len() as c_int);
        }
    }

    unsafe fn text_center(&self, font: *mut c_void, color: u32, cx: c_int, baseline: c_int, s: &str) {
        let w = self.text_width(font, s);
        self.text_at(font, color, cx - w / 2, baseline, s);
    }

    unsafe fn text_width(&self, font: *mut c_void, s: &str) -> c_int {
        if let Some(xft) = &self.xft {
            let mut info = XGlyphInfo::default();
            (xft.TextExtentsUtf8)(self.dpy, font, s.as_ptr(), s.len() as c_uint, &mut info);
            info.width as c_int
        } else {
            s.len() as c_int * 7
        }
    }

    unsafe fn check_box(&self, x: c_int, y: c_int, on: bool, accent: c_ulong) {
        let s = 16;
        if on {
            self.fill(accent, x, y, s, s);
            self.line(self.white, x + 4, y + 8, x + 7, y + 11, 2);
            self.line(self.white, x + 7, y + 11, x + 12, y + 4, 2);
        } else {
            self.fill(self.white, x, y, s, s);
            self.rect(self.border, x, y, s - 1, s - 1);
        }
    }

    unsafe fn radio(&self, x: c_int, y: c_int, on: bool, accent: c_ulong) {
        let s = 16u32;
        if on {
            self.fill(accent, x, y, s as c_int, s as c_int);
            (self.x.SetForeground)(self.dpy, self.gc, self.bg);
            (self.x.FillArc)(self.dpy, self.win, self.gc, x + 4, y + 4, 8, 8, 0, 360 * 64);
        } else {
            self.fill(self.white, x, y, s as c_int, s as c_int);
            (self.x.SetForeground)(self.dpy, self.gc, self.border);
            (self.x.DrawArc)(self.dpy, self.win, self.gc, x, y, s, s, 0, 360 * 64);
        }
    }

    unsafe fn button(&self, x: c_int, y: c_int, w: c_int, h: c_int, label: &str, primary: bool) {
        let bg = if primary { self.brand } else { self.card };
        self.fill(bg, x, y, w, h);
        self.rect(if primary { self.brand } else { self.border }, x, y, w - 1, h - 1);
        let color = if primary { 0xFFFFFF } else { 0x222222 };
        let font = if primary { self.font_bold } else { self.font };
        self.text_center(font, color, x + w / 2, y + h / 2 + 5, label);
    }

    unsafe fn group(&self, x: c_int, y: c_int, w: c_int, h: c_int, title: &str) {
        self.fill(self.card, x, y, w, h);
        self.rect(self.border, x, y, w - 1, h - 1);
        let tw = self.text_width(self.font_small, title);
        self.fill(self.bg, x + 12, y - 7, tw + 10, 14);
        self.text_at(self.font_small, 0x666666, x + 17, y + 4, title);
    }

    unsafe fn paint(&mut self) {
        let s = settings::get();
        let (w, h) = (self.width, self.height);
        self.fill(self.bg, 0, 0, w, h);

        // Bật bộ gõ
        self.check_box(16, 14, s.enabled, self.brand);
        self.text_at(self.font_bold, 0x111111, 40, 26, "Bật bộ gõ tiếng Việt");
        self.text_at(self.font_small, 0x777777, 236, 26, "(Ctrl + Alt + V)");

        // Nhóm kiểu gõ
        self.group(12, 46, 336, 84, "Kiểu gõ");
        self.radio(28, 68, s.method == Method::Telex, self.brand);
        self.text_at(self.font, 0x111111, 52, 81, "Telex");
        self.radio(28, 96, s.method == Method::Vni, self.brand);
        self.text_at(self.font, 0x111111, 52, 109, "VNI");

        // Nhóm tuỳ chọn
        self.group(12, 138, 336, 84, "Tuỳ chọn");
        self.check_box(28, 160, s.auto_sleep, self.brand);
        self.text_at(self.font, 0x111111, 52, 173, "Ngủ đông khi chơi game");
        self.text_at(self.font_small, 0x777777, 250, 173, "(Ctrl + Alt + G)");
        self.check_box(28, 188, s.autostart, self.brand);
        self.text_at(self.font, 0x111111, 52, 201, "Khởi động cùng máy");

        // Trạng thái
        let (icon, state) = if s.enabled {
            ("V", "tiếng Việt (đang bật)")
        } else {
            ("E", "tiếng Anh (đang tắt)")
        };
        let status = format!("Trạng thái: {} · {} · Kiểu gõ {}", icon, state, s.method.name());
        self.text_at(self.font, 0x333333, 16, 240, &status);

        // Nút
        self.button(16, 252, 96, 28, "Thoát", false);
        self.button(194, 252, 150, 28, "Ẩn cửa sổ", true);

        (self.x.Flush)(self.dpy);
    }
}

// ─────────────────────────── tương tác ───────────────────────────

fn inside(x: i32, y: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> bool {
    x >= rx && x < rx + rw && y >= ry && y < ry + rh
}

unsafe fn handle_click(g: &mut Gui, x: i32, y: i32) {
    let s = settings::get();
    let mut changed = true;
    if inside(x, y, 12, 10, 336, 28) {
        settings::update_and_save(|s| s.enabled = !s.enabled);
    } else if inside(x, y, 20, 60, 320, 32) {
        settings::update_and_save(|s| s.method = Method::Telex);
    } else if inside(x, y, 20, 88, 320, 32) {
        settings::update_and_save(|s| s.method = Method::Vni);
    } else if inside(x, y, 20, 152, 320, 32) {
        settings::update_and_save(|s| s.auto_sleep = !s.auto_sleep);
    } else if inside(x, y, 20, 180, 320, 32) {
        let on = !s.autostart;
        platform::set_autostart(on);
        settings::update_and_save(|s| s.autostart = on);
    } else if inside(x, y, 194, 252, 150, 28) {
        (g.x.UnmapWindow)(g.dpy, g.win);
        (g.x.Flush)(g.dpy);
        g.mapped = false;
        changed = false;
    } else if inside(x, y, 16, 252, 96, 28) {
        std::process::exit(0);
    } else {
        changed = false;
    }
    if changed {
        let s = settings::get();
        let title = if s.enabled {
            CString::new("RustKey — V (tiếng Việt)").unwrap()
        } else {
            CString::new("RustKey — E (tiếng Anh)").unwrap()
        };
        (g.x.StoreName)(g.dpy, g.win, title.as_ptr());
        g.paint();
    }
    g.paint();
}

// ─────────────────────────── chạy ───────────────────────────

pub fn run() {
    unsafe {
        let x = match load_xlib() {
            Some(x) => x,
            None => {
                eprintln!("Không mở được libX11 — dùng bản console: RustKey");
                return;
            }
        };
        let dpy = (x.OpenDisplay)(ptr::null());
        if dpy.is_null() {
            eprintln!("Không kết nối được X11 (Wayland?). Dùng bản console hoặc IBus.");
            return;
        }
        let screen = (x.DefaultScreen)(dpy);
        let root = (x.RootWindow)(dpy, screen);
        let visual = (x.DefaultVisual)(dpy, screen);
        let cmap = (x.DefaultColormap)(dpy, screen);

        let width = 360;
        let height = 292;
        let bg = rgb(0xF5, 0xF5, 0xF7);
        let win = (x.CreateSimpleWindow)(dpy, root, 60, 80, width as c_uint, height as c_uint, 0, 0, bg);
        if win == 0 {
            eprintln!("Không tạo được cửa sổ X11.");
            return;
        }
        let s = settings::get();
        let title = if s.enabled {
            CString::new("RustKey — V (tiếng Việt)").unwrap()
        } else {
            CString::new("RustKey — E (tiếng Anh)").unwrap()
        };
        (x.StoreName)(dpy, win, title.as_ptr());
        // ExposureMask | ButtonPressMask | StructureNotifyMask
        (x.SelectInput)(dpy, win, (1 << 15) | (1 << 2) | (1 << 17));

        let wm_delete = (x.InternAtom)(dpy, CString::new("WM_DELETE_WINDOW").unwrap().as_ptr(), 0);
        let mut protocols = [wm_delete];
        (x.SetWMProtocols)(dpy, win, protocols.as_mut_ptr(), 1);

        let gc = (x.CreateGc)(dpy, win, 0, ptr::null());

        let mut gui = Gui {
            xft: load_xft(),
            x,
            dpy,
            win,
            screen,
            visual,
            cmap,
            gc,
            width,
            height,
            draw: ptr::null_mut(),
            font: ptr::null_mut(),
            font_bold: ptr::null_mut(),
            font_small: ptr::null_mut(),
            bg,
            card: rgb(0xFF, 0xFF, 0xFF),
            brand: rgb(0xF2, 0x50, 0x2C),
            white: rgb(0xFF, 0xFF, 0xFF),
            border: rgb(0xD0, 0xD0, 0xD6),
            mapped: true,
        };

        if let Some(xft) = &gui.xft {
            gui.draw = (xft.DrawCreate)(gui.dpy, gui.win, gui.visual, gui.cmap);
            let f = |name: &str| {
                let c = CString::new(name).unwrap();
                (xft.OpenName)(gui.dpy, gui.screen, c.as_ptr())
            };
            gui.font = f("DejaVu Sans:size=9");
            gui.font_bold = f("DejaVu Sans:style=Bold:size=9");
            gui.font_small = f("DejaVu Sans:size=8");
        }

        (gui.x.MapWindow)(gui.dpy, gui.win);
        (gui.x.Flush)(gui.dpy);

        if !platform::start_backend() {
            eprintln!("Cần quyền /dev/input + /dev/uinput: chạy bằng sudo hoặc cài udev rule (xem README).");
        }

        gui.paint();

        loop {
            while (gui.x.Pending)(gui.dpy) > 0 {
                let mut ev: XEvent = std::mem::zeroed();
                (gui.x.NextEvent)(gui.dpy, &mut ev);
                let kind = ev.pad[0] as i32 | ((ev.pad[1] as i32) << 8) | ((ev.pad[2] as i32) << 16);
                match kind {
                    4 => {
                        // ButtonPress
                        let b = ev.button;
                        if b.button == 1 {
                            handle_click(&mut gui, b.x, b.y);
                        }
                    }
                    12 => {
                        // Expose
                        gui.paint();
                    }
                    33 => {
                        // ClientMessage (WM_DELETE_WINDOW)
                        let c = ev.client;
                        if c.data[0] as c_ulong == wm_delete {
                            std::process::exit(0);
                        }
                    }
                    _ => {}
                }
            }

            let flags = settings::take_pending();
            if flags & settings::FLAG_OPEN != 0 && !gui.mapped {
                (gui.x.MapWindow)(gui.dpy, gui.win);
                (gui.x.Flush)(gui.dpy);
                gui.mapped = true;
            }
            if flags != 0 {
                let s = settings::get();
                let title = if s.enabled {
                    CString::new("RustKey — V (tiếng Việt)").unwrap()
                } else {
                    CString::new("RustKey — E (tiếng Anh)").unwrap()
                };
                (gui.x.StoreName)(gui.dpy, gui.win, title.as_ptr());
                gui.paint();
            }

            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
}
