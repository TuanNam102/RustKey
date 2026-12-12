//! RustKey GUI — bản Linux: cửa sổ cài đặt X11 kiểu UniKey 4.6 (vẽ trực tiếp, không cần GTK).
//!
//! Chữ có dấu vẽ bằng Xft (khử răng cưa), nếu máy không có libXft thì tự quay về font lõi của X11.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::ptr;

use rustkey_core::platform;
use rustkey_core::settings::{self, Encoding, Method, Settings, SwitchKey, ToneStyle};

const REPO_URL: &str = "https://github.com/TuanNam102/RustKey";

const WIN_W: c_int = 516;
const WIN_H_EXPANDED: c_int = 492;
const WIN_H_COLLAPSED: c_int = 192;

// ─────────────────────────── X11 tối thiểu ───────────────────────────

type Display = c_void;
type Window = c_ulong;
type Drawable = c_ulong;
type Gc = *mut c_void;
type Visual = c_void;
type Colormap = c_ulong;
type KeySym = c_ulong;
type c_long_t = i64;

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
struct XKeyEvent {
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
    keycode: c_uint,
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
    key: XKeyEvent,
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
    OpenDisplay: unsafe extern "C" fn(*const c_char) -> *mut Display,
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
    ResizeWindow: unsafe extern "C" fn(*mut Display, Window, c_uint, c_uint) -> c_int,
    Flush: unsafe extern "C" fn(*mut Display) -> c_int,
    Pending: unsafe extern "C" fn(*mut Display) -> c_int,
    NextEvent: unsafe extern "C" fn(*mut Display, *mut XEvent) -> c_int,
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
    LookupString: unsafe extern "C" fn(*mut XKeyEvent, *mut c_char, c_int, *mut KeySym, *mut c_void) -> c_int,
}

struct Xft {
    OpenName: unsafe extern "C" fn(*mut Display, c_int, *const c_char) -> *mut c_void,
    DrawCreate: unsafe extern "C" fn(*mut Display, Drawable, *mut Visual, Colormap) -> *mut c_void,
    ColorAllocValue:
        unsafe extern "C" fn(*mut Display, *mut Visual, Colormap, *const XRenderColor, *mut XftColor) -> c_int,
    DrawStringUtf8:
        unsafe extern "C" fn(*mut c_void, *const XftColor, *mut c_void, c_int, c_int, *const u8, c_uint),
    TextExtentsUtf8:
        unsafe extern "C" fn(*mut Display, *mut c_void, *const u8, c_uint, *mut XGlyphInfo),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ComboKind {
    Encoding,
    Method,
}

#[derive(Clone, PartialEq, Eq)]
enum Overlay {
    None,
    Combo(ComboKind),
    Message { title: String, lines: Vec<String> },
    Shortcuts { text: String },
}

#[derive(Clone, Copy)]
enum Glyph {
    CloseCheck,
    ExitDoor,
    ArrowUp,
    ArrowDown,
    BookHelp,
    InfoCircle,
    ResetCycle,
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
    btn_bg: c_ulong,
    accent: c_ulong,
    white: c_ulong,
    border: c_ulong,
    group_border: c_ulong,
    mapped: bool,
    collapsed: bool,
    overlay: Overlay,
}

fn rgb(r: u8, g: u8, b: u8) -> c_ulong {
    ((r as c_ulong) << 16) | ((g as c_ulong) << 8) | (b as c_ulong)
}

macro_rules! load {
    ($h:expr, $s:expr, $t:ty) => {{
        let p = sym($h, $s);
        if p.is_null() {
            return None;
        }
        std::mem::transmute::<*mut c_void, $t>(p)
    }};
}

fn load_xlib() -> Option<Xlib> {
    unsafe {
        let h = dlopen(CString::new("libX11.so.6").ok()?.as_ptr(), RTLD_LAZY);
        if h.is_null() {
            return None;
        }
        Some(Xlib {
            OpenDisplay: load!(h, "XOpenDisplay", unsafe extern "C" fn(*const c_char) -> *mut Display),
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
            ResizeWindow: load!(h, "XResizeWindow", unsafe extern "C" fn(*mut Display, Window, c_uint, c_uint) -> c_int),
            Flush: load!(h, "XFlush", unsafe extern "C" fn(*mut Display) -> c_int),
            Pending: load!(h, "XPending", unsafe extern "C" fn(*mut Display) -> c_int),
            NextEvent: load!(h, "XNextEvent", unsafe extern "C" fn(*mut Display, *mut XEvent) -> c_int),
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
            LookupString: load!(
                h,
                "XLookupString",
                unsafe extern "C" fn(*mut XKeyEvent, *mut c_char, c_int, *mut KeySym, *mut c_void) -> c_int
            ),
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
            TextExtentsUtf8: load!(
                h,
                "XftTextExtentsUtf8",
                unsafe extern "C" fn(*mut Display, *mut c_void, *const u8, c_uint, *mut XGlyphInfo)
            ),
        })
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

// ─────────────────────────── vẽ nguyên thủy ───────────────────────────

impl Gui {
    unsafe fn fill(&self, color: c_ulong, x: c_int, y: c_int, w: c_int, h: c_int) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.FillRectangle)(self.dpy, self.win, self.gc, x, y, w.max(0) as c_uint, h.max(0) as c_uint);
    }

    unsafe fn line(&self, color: c_ulong, x1: c_int, y1: c_int, x2: c_int, y2: c_int, width: c_uint) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.SetLineAttributes)(self.dpy, self.gc, width, 0, 1 /* CapRound */, 0);
        (self.x.DrawLine)(self.dpy, self.win, self.gc, x1, y1, x2, y2);
        (self.x.SetLineAttributes)(self.dpy, self.gc, 1, 0, 0, 0);
    }

    unsafe fn rect(&self, color: c_ulong, x: c_int, y: c_int, w: c_int, h: c_int) {
        (self.x.SetForeground)(self.dpy, self.gc, color);
        (self.x.DrawRectangle)(self.dpy, self.win, self.gc, x, y, (w - 1).max(0) as c_uint, (h - 1).max(0) as c_uint);
    }

    unsafe fn text_at(&self, font: *mut c_void, color: u32, x: c_int, baseline: c_int, s: &str) {
        if let Some(xft) = &self.xft {
            let mut c = XftColor {
                pixel: 0,
                color: XRenderColor { red: 0, green: 0, blue: 0, alpha: 0xFFFF },
            };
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
            let c = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
            (self.x.DrawString)(self.dpy, self.win, self.gc, x, baseline, c.as_ptr(), s.len() as c_int);
        }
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

    unsafe fn text_center(&self, font: *mut c_void, color: u32, cx: c_int, baseline: c_int, s: &str) {
        let w = self.text_width(font, s);
        self.text_at(font, color, cx - w / 2, baseline, s);
    }

    unsafe fn group(&self, x: c_int, y: c_int, w: c_int, h: c_int, title: &str) {
        self.rect(self.group_border, x, y, w, h);
        let tw = self.text_width(self.font_small, title);
        self.fill(self.bg, x + 10, y - 7, tw + 10, 14);
        self.text_at(self.font_small, 0x333333, x + 15, y + 4, title);
    }

    unsafe fn check_box(&self, x: c_int, y: c_int, on: bool, enabled: bool) {
        let s = 14;
        if !enabled {
            self.fill(rgb(0xE8, 0xE8, 0xEA), x, y, s, s);
            self.rect(rgb(0xC8, 0xC8, 0xCC), x, y, s, s);
            return;
        }
        if on {
            self.fill(self.accent, x, y, s, s);
            self.line(self.white, x + 3, y + 7, x + 6, y + 10, 2);
            self.line(self.white, x + 6, y + 10, x + 11, y + 3, 2);
        } else {
            self.fill(self.white, x, y, s, s);
            self.rect(self.border, x, y, s, s);
        }
    }

    unsafe fn radio(&self, x: c_int, y: c_int, on: bool) {
        let s = 14u32;
        if on {
            (self.x.SetForeground)(self.dpy, self.gc, self.accent);
            (self.x.FillArc)(self.dpy, self.win, self.gc, x, y, s, s, 0, 360 * 64);
            (self.x.SetForeground)(self.dpy, self.gc, self.white);
            (self.x.FillArc)(self.dpy, self.win, self.gc, x + 4, y + 4, 6, 6, 0, 360 * 64);
        } else {
            (self.x.SetForeground)(self.dpy, self.gc, self.white);
            (self.x.FillArc)(self.dpy, self.win, self.gc, x, y, s, s, 0, 360 * 64);
            (self.x.SetForeground)(self.dpy, self.gc, self.border);
            (self.x.DrawArc)(self.dpy, self.win, self.gc, x, y, s, s, 0, 360 * 64);
        }
    }

    unsafe fn combo(&self, x: c_int, y: c_int, w: c_int, h: c_int, label: &str) {
        self.fill(self.white, x, y, w, h);
        self.rect(self.border, x, y, w, h);
        self.text_at(self.font, 0x1E1E1E, x + 8, y + 17, label);
        // mũi tên thả xuống
        let ax = x + w - 16;
        let ay = y + 10;
        self.line(rgb(0x55, 0x55, 0x55), ax, ay, ax + 4, ay + 4, 1);
        self.line(rgb(0x55, 0x55, 0x55), ax + 4, ay + 4, ax + 8, ay, 1);
    }

    unsafe fn draw_glyph(&self, glyph: Glyph, x: c_int, y: c_int) {
        match glyph {
            Glyph::CloseCheck => {
                let c = rgb(0x7C, 0xC4, 0x30);
                self.line(c, x + 2, y + 9, x + 6, y + 13, 2);
                self.line(c, x + 6, y + 13, x + 13, y + 3, 2);
            }
            Glyph::ExitDoor => {
                let c = rgb(0xD0, 0x3C, 0x3C);
                self.rect(c, x + 2, y + 2, 8, 12);
                self.line(c, x + 7, y + 8, x + 14, y + 8, 2);
                self.line(c, x + 11, y + 5, x + 14, y + 8, 2);
                self.line(c, x + 11, y + 11, x + 14, y + 8, 2);
            }
            Glyph::ArrowUp => {
                let c = rgb(0x26, 0x98, 0xE0);
                self.line(c, x + 8, y + 2, x + 8, y + 14, 3);
                self.line(c, x + 3, y + 7, x + 8, y + 2, 2);
                self.line(c, x + 13, y + 7, x + 8, y + 2, 2);
            }
            Glyph::ArrowDown => {
                let c = rgb(0x26, 0x98, 0xE0);
                self.line(c, x + 8, y + 2, x + 8, y + 14, 3);
                self.line(c, x + 3, y + 9, x + 8, y + 14, 2);
                self.line(c, x + 13, y + 9, x + 8, y + 14, 2);
            }
            Glyph::BookHelp => {
                let c = rgb(0xC6, 0x42, 0x4E);
                self.fill(c, x + 1, y + 3, 6, 10);
                self.fill(c, x + 9, y + 3, 6, 10);
                self.line(c, x + 8, y + 4, x + 8, y + 13, 2);
            }
            Glyph::InfoCircle => {
                let c = rgb(0x20, 0x96, 0xE8);
                (self.x.SetForeground)(self.dpy, self.gc, c);
                (self.x.FillArc)(self.dpy, self.win, self.gc, x + 1, y + 1, 14, 14, 0, 360 * 64);
                self.line(self.white, x + 8, y + 4, x + 8, y + 5, 2);
                self.line(self.white, x + 8, y + 7, x + 8, y + 12, 2);
            }
            Glyph::ResetCycle => {
                let c = rgb(0x5C, 0x60, 0x66);
                (self.x.SetForeground)(self.dpy, self.gc, c);
                (self.x.SetLineAttributes)(self.dpy, self.gc, 2, 0, 1, 0);
                (self.x.DrawArc)(self.dpy, self.win, self.gc, x + 2, y + 2, 12, 12, 45 * 64, 280 * 64);
                (self.x.SetLineAttributes)(self.dpy, self.gc, 1, 0, 0, 0);
                self.line(c, x + 10, y + 2, x + 14, y + 5, 2);
            }
        }
    }

    unsafe fn icon_button(&self, x: c_int, y: c_int, w: c_int, h: c_int, glyph: Option<Glyph>, label: &str) {
        self.fill(self.btn_bg, x, y, w, h);
        self.rect(self.border, x, y, w, h);
        if let Some(g) = glyph {
            self.draw_glyph(g, x + 10, y + (h - 16) / 2);
            self.text_at(self.font, 0x1E1E1E, x + 32, y + h / 2 + 5, label);
        } else {
            self.text_center(self.font, 0x1E1E1E, x + w / 2, y + h / 2 + 5, label);
        }
    }

    unsafe fn paint(&mut self) {
        let s = settings::get();
        let vi = s.vietnamese_ui;
        self.fill(self.bg, 0, 0, self.width, self.height);

        // ── Nhóm "Điều khiển" ─────────────────────────────────────────
        self.group(12, 10, 372, 124, t(vi, "Điều khiển", "Control"));
        self.text_at(self.font, 0x1E1E1E, 24, 47, t(vi, "Bảng mã:", "Character set:"));
        self.combo(114, 30, 254, 24, encoding_label(s.encoding, vi));

        self.text_at(self.font, 0x1E1E1E, 24, 77, t(vi, "Kiểu gõ:", "Input method:"));
        self.combo(114, 60, 216, 24, s.method.name());
        self.icon_button(334, 60, 34, 24, None, "...");

        self.text_at(self.font, 0x1E1E1E, 24, 109, t(vi, "Phím chuyển:", "Switch key:"));
        let is_alt_z = s.switch_key == SwitchKey::AltZ;
        self.radio(114, 96, !is_alt_z);
        self.text_at(self.font, 0x1E1E1E, 134, 108, "CTRL + SHIFT");
        self.radio(244, 96, is_alt_z);
        self.text_at(self.font, 0x1E1E1E, 264, 108, "ALT + Z");

        // ── Nút cột phải ──────────────────────────────────────────────
        self.icon_button(396, 18, 108, 32, Some(Glyph::CloseCheck), t(vi, "Đóng", "Close"));
        self.icon_button(396, 58, 108, 32, Some(Glyph::ExitDoor), t(vi, "Kết thúc", "Exit"));
        self.icon_button(
            396,
            98,
            108,
            32,
            Some(if self.collapsed { Glyph::ArrowDown } else { Glyph::ArrowUp }),
            if self.collapsed {
                t(vi, "Mở rộng", "More")
            } else {
                t(vi, "Thu nhỏ", "Less")
            },
        );

        if !self.collapsed {
            // ── Nhóm "Tùy chọn khác" ──────────────────────────────────
            self.group(12, 144, 492, 144, t(vi, "Tùy chọn khác", "Other options"));

            self.check_box(24, 170, s.free_typing, true);
            self.text_at(self.font, 0x1E1E1E, 44, 182, t(vi, "Cho phép gõ tự do", "Allow free typing"));

            self.check_box(24, 200, s.tone_style == ToneStyle::Modern, true);
            self.text_at(
                self.font,
                0x1E1E1E,
                44,
                212,
                t(vi, "Đặt dấu oà, uý (thay vì òa, úy)", "Modern tone (oà, uý)"),
            );

            self.check_box(24, 230, s.clipboard_unicode, true);
            self.text_at(
                self.font,
                0x1E1E1E,
                44,
                242,
                t(vi, "Luôn sử dụng clipboard cho unicode", "Always use clipboard"),
            );

            self.check_box(264, 170, s.spell_check, true);
            self.text_at(self.font, 0x1E1E1E, 284, 182, t(vi, "Bật kiểm tra chính tả", "Enable spell checking"));

            self.check_box(264, 200, s.auto_correct, true);
            self.text_at(
                self.font,
                0x1E1E1E,
                284,
                212,
                t(vi, "Tự động khôi phục phím với từ sai", "Auto-restore wrong words"),
            );

            self.check_box(264, 230, s.notify, true);
            self.text_at(self.font, 0x1E1E1E, 284, 242, t(vi, "Hiện thông báo phản hồi", "Show notifications"));

            self.check_box(264, 260, s.warn_switch, true);
            self.text_at(self.font, 0x1E1E1E, 284, 272, t(vi, "Bật chuông khi chuyển ngôn ngữ", "Alert on switch"));

            // ── Nhóm "Tùy chọn gõ tắt" ────────────────────────────────
            self.group(12, 296, 248, 142, t(vi, "Tùy chọn gõ tắt", "Macro options"));
            self.check_box(24, 320, s.shortcuts_enabled, true);
            self.text_at(self.font, 0x1E1E1E, 44, 332, t(vi, "Cho phép gõ tắt", "Enable macro"));

            self.check_box(24, 348, s.shortcuts_when_off, s.shortcuts_enabled);
            self.text_at(
                self.font,
                if s.shortcuts_enabled { 0x1E1E1E } else { 0x888888 },
                44,
                360,
                t(vi, "Cho phép gõ tắt cả khi tắt tiếng Việt", "Macros when off"),
            );

            self.icon_button(38, 386, 196, 30, None, t(vi, "Bảng gõ tắt...", "Macro table..."));

            // ── Nhóm "Hệ thống" ───────────────────────────────────────
            self.group(268, 296, 236, 142, t(vi, "Hệ thống", "System"));
            self.check_box(280, 318, s.show_on_start, true);
            self.text_at(self.font, 0x1E1E1E, 300, 330, t(vi, "Bật hội thoại này khi khởi động", "Show on startup"));

            self.check_box(280, 341, s.autostart, true);
            self.text_at(self.font, 0x1E1E1E, 300, 353, t(vi, "Khởi động cùng hệ thống", "Start with system"));

            self.check_box(280, 364, s.per_app, true);
            self.text_at(self.font, 0x1E1E1E, 300, 376, t(vi, "Bật/Tắt theo từng ứng dụng", "Per-app input state"));

            self.check_box(280, 387, s.vietnamese_ui, true);
            self.text_at(self.font, 0x1E1E1E, 300, 399, "Vietnamese interface");

            self.check_box(280, 410, s.auto_sleep, true);
            self.text_at(self.font, 0x1E1E1E, 300, 422, t(vi, "Ngủ đông khi chơi game", "Sleep in games"));
        }

        // ── Thanh dưới cùng ───────────────────────────────────────────
        let by = if self.collapsed { 148 } else { 448 };
        self.icon_button(12, by, 106, 32, Some(Glyph::BookHelp), t(vi, "Hướng dẫn", "Help"));
        self.icon_button(126, by, 106, 32, Some(Glyph::InfoCircle), t(vi, "Thông tin", "About"));
        self.icon_button(240, by, 106, 32, Some(Glyph::ResetCycle), t(vi, "Mặc định", "Default"));

        self.text_at(self.font, 0x0066CC, 364, by + 20, "GitHub · RustKey");
        let lw = self.text_width(self.font, "GitHub · RustKey");
        self.line(rgb(0x00, 0x66, 0xCC), 364, by + 22, 364 + lw, by + 22, 1);

        // ── Lớp phủ (menu thả xuống / hộp thoại) ──────────────────────
        match self.overlay.clone() {
            Overlay::None => {}
            Overlay::Combo(ComboKind::Encoding) => {
                let items = Encoding::all();
                let x = 114;
                let y = 54;
                let w = 254;
                let h = 24 * items.len() as c_int;
                self.fill(self.white, x, y, w, h);
                self.rect(self.border, x, y, w, h);
                for (i, e) in items.iter().enumerate() {
                    let iy = y + (i as c_int) * 24;
                    if *e == s.encoding {
                        self.fill(rgb(0xE6, 0xF0, 0xFA), x + 1, iy + 1, w - 2, 22);
                    }
                    self.text_at(self.font, 0x1E1E1E, x + 8, iy + 17, encoding_label(*e, vi));
                }
            }
            Overlay::Combo(ComboKind::Method) => {
                let items = [Method::Telex, Method::Vni];
                let x = 114;
                let y = 84;
                let w = 216;
                let h = 24 * 2;
                self.fill(self.white, x, y, w, h);
                self.rect(self.border, x, y, w, h);
                for (i, m) in items.iter().enumerate() {
                    let iy = y + (i as c_int) * 24;
                    if *m == s.method {
                        self.fill(rgb(0xE6, 0xF0, 0xFA), x + 1, iy + 1, w - 2, 22);
                    }
                    self.text_at(self.font, 0x1E1E1E, x + 8, iy + 17, m.name());
                }
            }
            Overlay::Message { title, lines } => {
                let (mx, my, mw, mh) = (36, 32, self.width - 72, (self.height - 64).max(130));
                self.fill(self.white, mx, my, mw, mh);
                self.rect(self.border, mx, my, mw, mh);
                self.fill(rgb(0xEB, 0xEE, 0xF2), mx + 1, my + 1, mw - 2, 28);
                self.text_at(self.font_bold, 0x1E1E1E, mx + 12, my + 20, &title);
                for (idx, line) in lines.iter().enumerate() {
                    let ly = my + 48 + (idx as c_int) * 19;
                    if ly < my + mh - 42 {
                        self.text_at(self.font_small, 0x222222, mx + 14, ly, line);
                    }
                }
                self.icon_button(mx + mw - 96, my + mh - 36, 84, 26, None, "OK");
            }
            Overlay::Shortcuts { text } => {
                let (mx, my, mw, mh) = (28, 28, self.width - 56, self.height - 56);
                self.fill(self.white, mx, my, mw, mh);
                self.rect(self.border, mx, my, mw, mh);
                self.fill(rgb(0xEB, 0xEE, 0xF2), mx + 1, my + 1, mw - 2, 28);
                self.text_at(
                    self.font_bold,
                    0x1E1E1E,
                    mx + 12,
                    my + 20,
                    t(vi, "Bảng gõ tắt (tắt=nội dung)", "Macro table (key=text)"),
                );
                self.fill(rgb(0xFA, 0xFA, 0xFC), mx + 12, my + 38, mw - 24, mh - 86);
                self.rect(self.border, mx + 12, my + 38, mw - 24, mh - 86);
                let mut lines: Vec<&str> = text.split('\n').collect();
                if lines.len() > 14 {
                    let start = lines.len() - 14;
                    lines = lines[start..].to_vec();
                }
                for (i, line) in lines.iter().enumerate() {
                    let ly = my + 56 + (i as c_int) * 18;
                    let suffix = if i + 1 == lines.len() { "_" } else { "" };
                    self.text_at(self.font, 0x1E1E1E, mx + 18, ly, &format!("{line}{suffix}"));
                }
                self.icon_button(mx + 12, my + mh - 38, 92, 28, Some(Glyph::CloseCheck), t(vi, "Lưu", "Save"));
                self.icon_button(mx + 114, my + mh - 38, 92, 28, None, t(vi, "Huỷ", "Cancel"));
            }
        }

        (self.x.Flush)(self.dpy);
    }
}

// ─────────────────────────── tương tác ───────────────────────────

fn inside(x: c_int, y: c_int, rx: c_int, ry: c_int, rw: c_int, rh: c_int) -> bool {
    x >= rx && x < rx + rw && y >= ry && y < ry + rh
}

unsafe fn update_title(g: &Gui) {
    let s = settings::get();
    let title = format!("RustKey 1.1.1 [{}]", if s.enabled { "V" } else { "E" });
    let c = CString::new(title).unwrap();
    (g.x.StoreName)(g.dpy, g.win, c.as_ptr());
}

unsafe fn toggle_collapse(g: &mut Gui) {
    g.collapsed = !g.collapsed;
    g.height = if g.collapsed { WIN_H_COLLAPSED } else { WIN_H_EXPANDED };
    (g.x.ResizeWindow)(g.dpy, g.win, g.width as c_uint, g.height as c_uint);
    g.paint();
}

unsafe fn shortcuts_text() -> String {
    let mut text = String::new();
    for (k, v) in settings::shortcuts() {
        text.push_str(&k);
        text.push('=');
        text.push_str(&v);
        text.push('\n');
    }
    text
}

unsafe fn save_shortcuts_text(text: &str) {
    let mut list = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if !k.is_empty() {
                list.push((k.to_string(), v.trim().to_string()));
            }
        }
    }
    settings::set_shortcuts(list);
    if let Err(e) = settings::save_shortcuts() {
        eprintln!("RustKey: không lưu bảng gõ tắt: {e}");
    }
    settings::notify_changed();
}

unsafe fn handle_click(g: &mut Gui, x: c_int, y: c_int) {
    let s = settings::get();
    let vi = s.vietnamese_ui;

    // 1) Xử lý overlay đang mở
    match g.overlay.clone() {
        Overlay::Combo(ComboKind::Encoding) => {
            let items = Encoding::all();
            if inside(x, y, 114, 54, 254, 24 * items.len() as c_int) {
                let idx = ((y - 54) / 24) as usize;
                if let Some(&enc) = items.get(idx) {
                    settings::update_and_save(|st| st.encoding = enc);
                }
            }
            g.overlay = Overlay::None;
            update_title(g);
            g.paint();
            return;
        }
        Overlay::Combo(ComboKind::Method) => {
            if inside(x, y, 114, 84, 216, 48) {
                let m = if y < 108 { Method::Telex } else { Method::Vni };
                settings::update_and_save(|st| st.method = m);
            }
            g.overlay = Overlay::None;
            update_title(g);
            g.paint();
            return;
        }
        Overlay::Message { .. } => {
            let (mx, my, mw, mh) = (36, 32, g.width - 72, (g.height - 64).max(130));
            if inside(x, y, mx + mw - 96, my + mh - 36, 84, 26) || !inside(x, y, mx, my, mw, mh) {
                g.overlay = Overlay::None;
            }
            g.paint();
            return;
        }
        Overlay::Shortcuts { text } => {
            let (mx, my, mw, mh) = (28, 28, g.width - 56, g.height - 56);
            if inside(x, y, mx + 12, my + mh - 38, 92, 28) {
                save_shortcuts_text(&text);
                g.overlay = Overlay::None;
            } else if inside(x, y, mx + 114, my + mh - 38, 92, 28) || !inside(x, y, mx, my, mw, mh) {
                g.overlay = Overlay::None;
            }
            g.paint();
            return;
        }
        Overlay::None => {}
    }

    // 2) Nhóm "Điều khiển"
    if inside(x, y, 114, 30, 254, 24) {
        g.overlay = Overlay::Combo(ComboKind::Encoding);
    } else if inside(x, y, 114, 60, 216, 24) {
        g.overlay = Overlay::Combo(ComboKind::Method);
    } else if inside(x, y, 334, 60, 34, 24) {
        settings::update_and_save(|st| st.method = st.method.next());
    } else if inside(x, y, 114, 92, 120, 24) {
        settings::update_and_save(|st| st.switch_key = SwitchKey::CtrlShift);
    } else if inside(x, y, 244, 92, 104, 24) {
        settings::update_and_save(|st| st.switch_key = SwitchKey::AltZ);
    }
    // 3) Nút cột phải
    else if inside(x, y, 396, 18, 108, 32) {
        (g.x.UnmapWindow)(g.dpy, g.win);
        (g.x.Flush)(g.dpy);
        g.mapped = false;
        return;
    } else if inside(x, y, 396, 58, 108, 32) {
        std::process::exit(0);
    } else if inside(x, y, 396, 98, 108, 32) {
        toggle_collapse(g);
        return;
    }
    // 4) Các nhóm mở rộng
    else if !g.collapsed && inside(x, y, 20, 166, 236, 24) {
        settings::update_and_save(|st| st.free_typing = !st.free_typing);
    } else if !g.collapsed && inside(x, y, 20, 196, 236, 24) {
        settings::update_and_save(|st| {
            st.tone_style = if st.tone_style == ToneStyle::Modern {
                ToneStyle::Traditional
            } else {
                ToneStyle::Modern
            };
        });
    } else if !g.collapsed && inside(x, y, 20, 226, 236, 24) {
        settings::update_and_save(|st| st.clipboard_unicode = !st.clipboard_unicode);
    } else if !g.collapsed && inside(x, y, 260, 166, 236, 24) {
        settings::update_and_save(|st| st.spell_check = !st.spell_check);
    } else if !g.collapsed && inside(x, y, 260, 196, 236, 24) {
        settings::update_and_save(|st| st.auto_correct = !st.auto_correct);
    } else if !g.collapsed && inside(x, y, 260, 226, 236, 24) {
        settings::update_and_save(|st| st.notify = !st.notify);
    } else if !g.collapsed && inside(x, y, 260, 256, 236, 24) {
        settings::update_and_save(|st| st.warn_switch = !st.warn_switch);
    } else if !g.collapsed && inside(x, y, 20, 316, 230, 24) {
        settings::update_and_save(|st| st.shortcuts_enabled = !st.shortcuts_enabled);
    } else if !g.collapsed && inside(x, y, 20, 344, 230, 24) {
        if s.shortcuts_enabled {
            settings::update_and_save(|st| st.shortcuts_when_off = !st.shortcuts_when_off);
        }
    } else if !g.collapsed && inside(x, y, 38, 386, 196, 30) {
        g.overlay = Overlay::Shortcuts { text: shortcuts_text() };
    } else if !g.collapsed && inside(x, y, 276, 314, 220, 22) {
        settings::update_and_save(|st| st.show_on_start = !st.show_on_start);
    } else if !g.collapsed && inside(x, y, 276, 337, 220, 22) {
        let on = !s.autostart;
        platform::set_autostart(on);
        settings::update_and_save(|st| st.autostart = on);
    } else if !g.collapsed && inside(x, y, 276, 360, 220, 22) {
        settings::update_and_save(|st| st.per_app = !st.per_app);
    } else if !g.collapsed && inside(x, y, 276, 383, 220, 22) {
        settings::update_and_save(|st| st.vietnamese_ui = !st.vietnamese_ui);
    } else if !g.collapsed && inside(x, y, 276, 406, 220, 22) {
        settings::update_and_save(|st| st.auto_sleep = !st.auto_sleep);
    }
    // 5) Thanh dưới cùng
    else {
        let by = if g.collapsed { 148 } else { 448 };
        if inside(x, y, 12, by, 106, 32) {
            g.overlay = Overlay::Message {
                title: t(vi, "Hướng dẫn RustKey", "RustKey Help").into(),
                lines: vec![
                    format!("• {}: {}", t(vi, "Bật/tắt tiếng Việt", "Toggle Vietnamese"), s.switch_key.name()),
                    "• Telex <-> VNI: Ctrl+Alt+M".into(),
                    format!("• {}: Ctrl+Alt+G", t(vi, "Ngủ đông game", "Game sleep")),
                    format!("• {}: Ctrl+Alt+S", t(vi, "Mở lại cửa sổ", "Reopen window")),
                ],
            };
        } else if inside(x, y, 126, by, 106, 32) {
            g.overlay = Overlay::Message {
                title: t(vi, "Thông tin RustKey", "About RustKey").into(),
                lines: vec![
                    "RustKey 1.1.1 — Vietnamese Input Method".into(),
                    format!("{}: {}", t(vi, "Cấu hình", "Config"), settings::config_path().display()),
                    format!("{}: {}", t(vi, "Trang chủ", "Homepage"), REPO_URL),
                ],
            };
        } else if inside(x, y, 240, by, 106, 32) {
            if s.autostart {
                platform::set_autostart(false);
            }
            let def = Settings::default();
            settings::set(def);
            let _ = def.save();
        } else if inside(x, y, 360, by, 144, 32) {
            let _ = std::process::Command::new("xdg-open").arg(REPO_URL).spawn();
        }
    }

    update_title(g);
    g.paint();
}

unsafe fn handle_key_press(g: &mut Gui, kev: &mut XKeyEvent) {
    if let Overlay::Shortcuts { mut text } = g.overlay.clone() {
        let mut buf = [0 as c_char; 32];
        let mut keysym: KeySym = 0;
        let n = (g.x.LookupString)(kev, buf.as_mut_ptr(), buf.len() as c_int, &mut keysym, ptr::null_mut());
        match keysym {
            0xff08 /* BackSpace */ => {
                text.pop();
            }
            0xff0d /* Return */ => {
                text.push('\n');
            }
            0xff1b /* Escape */ => {
                g.overlay = Overlay::None;
                g.paint();
                return;
            }
            _ if n > 0 => {
                let bytes: Vec<u8> = buf[..n as usize].iter().map(|&c| c as u8).collect();
                if let Ok(s) = std::str::from_utf8(&bytes) {
                    for ch in s.chars() {
                        if !ch.is_control() {
                            text.push(ch);
                        }
                    }
                }
            }
            _ => {}
        }
        g.overlay = Overlay::Shortcuts { text };
        g.paint();
    } else if matches!(g.overlay, Overlay::Message { .. } | Overlay::Combo(_)) {
        let mut buf = [0 as c_char; 8];
        let mut keysym: KeySym = 0;
        let _ = (g.x.LookupString)(kev, buf.as_mut_ptr(), buf.len() as c_int, &mut keysym, ptr::null_mut());
        if keysym == 0xff1b || keysym == 0xff0d {
            g.overlay = Overlay::None;
            g.paint();
        }
    }
}

// ─────────────────────────── chạy ───────────────────────────

pub fn run() {
    unsafe {
        let x = match load_xlib() {
            Some(x) => x,
            None => {
                eprintln!("Không mở được libX11 — dùng bản console: rustkey-console");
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

        let bg = rgb(0xF0, 0xF0, 0xF0);
        let win = (x.CreateSimpleWindow)(dpy, root, 80, 80, WIN_W as c_uint, WIN_H_EXPANDED as c_uint, 0, 0, bg);
        if win == 0 {
            eprintln!("Không tạo được cửa sổ X11.");
            return;
        }

        // ExposureMask | KeyPressMask | ButtonPressMask | StructureNotifyMask
        (x.SelectInput)(dpy, win, (1 << 15) | (1 << 0) | (1 << 2) | (1 << 17));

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
            width: WIN_W,
            height: WIN_H_EXPANDED,
            draw: ptr::null_mut(),
            font: ptr::null_mut(),
            font_bold: ptr::null_mut(),
            font_small: ptr::null_mut(),
            bg,
            btn_bg: rgb(0xFA, 0xFA, 0xFA),
            accent: rgb(0x00, 0x67, 0xC0),
            white: rgb(0xFF, 0xFF, 0xFF),
            border: rgb(0xC0, 0xC0, 0xC4),
            group_border: rgb(0xD2, 0xD2, 0xD6),
            mapped: false,
            collapsed: false,
            overlay: Overlay::None,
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

        update_title(&gui);
        if settings::get().show_on_start {
            (gui.x.MapWindow)(gui.dpy, gui.win);
            (gui.x.Flush)(gui.dpy);
            gui.mapped = true;
        }

        if !platform::start_backend() {
            eprintln!("Cần quyền /dev/input + /dev/uinput: chạy bằng sudo hoặc cài udev rule (xem README).");
        }

        if gui.mapped {
            gui.paint();
        }

        loop {
            while (gui.x.Pending)(gui.dpy) > 0 {
                let mut ev: XEvent = std::mem::zeroed();
                (gui.x.NextEvent)(gui.dpy, &mut ev);
                let kind = ev.pad[0] as i32 | ((ev.pad[1] as i32) << 8) | ((ev.pad[2] as i32) << 16);
                match kind {
                    2 => {
                        // KeyPress
                        let mut k = ev.key;
                        handle_key_press(&mut gui, &mut k);
                    }
                    4 => {
                        // ButtonPress
                        let b = ev.button;
                        if b.button == 1 {
                            handle_click(&mut gui, b.x, b.y);
                        }
                    }
                    12 => {
                        // Expose
                        if gui.mapped {
                            gui.paint();
                        }
                    }
                    33 => {
                        // ClientMessage (WM_DELETE_WINDOW -> ẩn cửa sổ, giữ app chạy nền)
                        let c = ev.client;
                        if c.data[0] as c_ulong == wm_delete {
                            (gui.x.UnmapWindow)(gui.dpy, gui.win);
                            (gui.x.Flush)(gui.dpy);
                            gui.mapped = false;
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
            if flags != 0 && gui.mapped {
                update_title(&gui);
                gui.paint();
            }

            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
}
