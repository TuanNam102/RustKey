//! RustKey GUI — bản Windows: icon dưới khay hệ thống + bảng cài đặt kiểu UniKey/EVKey.
//!
//! Toàn bộ dùng Win32 trực tiếp, không thư viện ngoài, không cửa sổ console.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::c_void;
use std::sync::Mutex;

use rustkey_core::platform;
use rustkey_core::settings::{self, Method, Settings};

// ─────────────────────────── kiểu Win32 ───────────────────────────

type HWND = isize;
type HICON = isize;
type HFONT = isize;
type HBRUSH = isize;
type HMENU = isize;
type HDC = isize;
type HMODULE = isize;
type HCURSOR = isize;
type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>;

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    _pad: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
    l_private: u32,
}

#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfn_wnd_proc: WNDPROC,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HMODULE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct GUID {
    data: [u32; 4],
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    hwnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: GUID,
    h_balloon_icon: HICON,
}

#[repr(C)]
struct ICONINFO {
    f_icon: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    hbm_mask: isize,
    hbm_color: isize,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels: i32,
    bi_y_pels: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [u32; 1],
}

// ─────────────────────────── hằng số ───────────────────────────

const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 1;
const WM_SHOW_WINDOW: u32 = WM_APP + 2;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_SETICON: u32 = 0x0080;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_GROUP: u32 = 0x0002_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

const BS_PUSHBUTTON: u32 = 0x0000;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_GROUPBOX: u32 = 0x0007;
const BS_AUTORADIOBUTTON: u32 = 0x0009;
const SS_LEFT: u32 = 0x0000;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;

const BM_SETCHECK: u32 = 0x00F1;
const BST_CHECKED: usize = 1;
const BST_UNCHECKED: usize = 0;

const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const MF_CHECKED: u32 = 0x0008;

const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;

const COLOR_BTNFACE: i32 = 15;
const TRANSPARENT: i32 = 1;
const DEFAULT_CHARSET: u32 = 1;
const CLEARTYPE_QUALITY: u32 = 5;
const FW_NORMAL: i32 = 400;
const FW_BOLD: i32 = 700;

// Kích thước vùng nội dung của bảng cài đặt (đơn vị 96 DPI, sẽ được scale).
const CLIENT_W: i32 = 360;
const CLIENT_H: i32 = 292;

// Màu thương hiệu (RGB)
const BRAND_R: u8 = 0xF2;
const BRAND_G: u8 = 0x50;
const BRAND_B: u8 = 0x2C;
const BRAND2_R: u8 = 0xC8;
const BRAND2_G: u8 = 0x1E;
const BRAND2_B: u8 = 0x3C;

const ID_CHK_ENABLED: usize = 1001;
const ID_RAD_TELEX: usize = 1002;
const ID_RAD_VNI: usize = 1003;
const ID_CHK_SLEEP: usize = 1004;
const ID_CHK_AUTOSTART: usize = 1005;
const ID_BTN_HIDE: usize = 1006;
const ID_BTN_QUIT: usize = 1007;

const CMD_TOGGLE: usize = 1;
const CMD_TELEX: usize = 2;
const CMD_VNI: usize = 3;
const CMD_SLEEP: usize = 4;
const CMD_OPEN: usize = 5;
const CMD_AUTOSTART: usize = 6;
const CMD_QUIT: usize = 7;

// ─────────────────────────── API ───────────────────────────

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HMODULE,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> i32;
    fn SendMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn AdjustWindowRect(rect: *mut RECT, style: u32, menu: i32) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, ms: u32, func: *const c_void) -> usize;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn LoadCursorW(instance: HMODULE, name: *const u16) -> HCURSOR;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, dc: HDC) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn FillRect(dc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
    fn GetSysColorBrush(index: i32) -> HBRUSH;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const RECT) -> i32;
    fn DestroyMenu(menu: HMENU) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    fn LoadIconW(instance: HMODULE, name: *const u16) -> HICON;
    fn CreateIconIndirect(info: *const ICONINFO) -> HICON;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn SetBkMode(dc: HDC, mode: i32) -> i32;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HFONT;
    fn DeleteObject(obj: isize) -> i32;
    fn GetDeviceCaps(dc: HDC, index: i32) -> i32;
    fn CreateCompatibleDC(dc: HDC) -> HDC;
    fn DeleteDC(dc: HDC) -> i32;
    fn CreateDIBSection(dc: HDC, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> isize;
    fn CreateBitmap(w: i32, h: i32, planes: u32, bit_count: u32, bits: *const c_void) -> isize;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HMODULE;
    fn CreateMutexW(attr: *const c_void, owner: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
}

const ERROR_ALREADY_EXISTS: u32 = 183;

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    reserved: [u8; 32],
}

// ─────────────────────────── tiện ích ───────────────────────────

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct Ui {
    hwnd: HWND,
    chk_enabled: HWND,
    rad_telex: HWND,
    rad_vni: HWND,
    chk_sleep: HWND,
    chk_autostart: HWND,
    lbl_status: HWND,
    icon_on: HICON,
    icon_off: HICON,
    current_icon_on: bool,
    tray_added: bool,
    quitting: bool,
}

static UI: Mutex<Option<Box<Ui>>> = Mutex::new(None);

fn with_ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let mut guard = match UI.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    guard.as_mut().map(|u| f(u))
}

fn class_name() -> Vec<u16> {
    wide("RustKeyGuiWindow")
}

// ─────────────────────────── icon tự vẽ ───────────────────────────

fn sd_round_rect(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> f32 {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hw = (x1 - x0) * 0.5 - r;
    let hh = (y1 - y0) * 0.5 - r;
    let qx = (px - cx).abs() - hw;
    let qy = (py - cy).abs() - hh;
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn dist_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (vx, vy) = (bx - ax, by - ay);
    let (wx, wy) = (px - ax, py - ay);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 0.0 { ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (dx, dy) = (wx - vx * t, wy - vy * t);
    (dx * dx + dy * dy).sqrt()
}

/// Vẽ icon "V" nền đỏ gradient, viền bo góc — trả về RGBA (thẳng hàng B,G,R,A).
fn render_icon(size: usize, enabled: bool) -> Vec<u8> {
    let n = size as f32;
    let mut out = vec![0u8; size * size * 4];
    let inset = n * 0.045;
    let radius = n * 0.26;
    let stroke = n * 0.072;
    for y in 0..size {
        for x in 0..size {
            let mut cov = 0.0f32;
            let mut vcov = 0.0f32;
            const SS: i32 = 4;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let d = sd_round_rect(px, py, inset, inset, n - inset, n - inset, radius);
                    if d <= 0.0 {
                        cov += 1.0;
                        let d1 = dist_seg(px, py, n * 0.31, n * 0.29, n * 0.50, n * 0.72) - stroke;
                        let d2 = dist_seg(px, py, n * 0.50, n * 0.72, n * 0.69, n * 0.29) - stroke;
                        if d1.min(d2) <= 0.0 {
                            vcov += 1.0;
                        }
                    }
                }
            }
            let total = (SS * SS) as f32;
            let a = cov / total;
            let va = vcov / total;
            let t = y as f32 / n;
            let mut r = BRAND_R as f32 * (1.0 - t) + BRAND2_R as f32 * t;
            let mut g = BRAND_G as f32 * (1.0 - t) + BRAND2_G as f32 * t;
            let mut b = BRAND_B as f32 * (1.0 - t) + BRAND2_B as f32 * t;
            if !enabled {
                let lum = 0.3 * r + 0.59 * g + 0.11 * b;
                r = lum * 0.65 + 30.0;
                g = lum * 0.65 + 30.0;
                b = lum * 0.65 + 34.0;
            }
            let white = if enabled { 255.0 } else { 210.0 };
            r = r * (1.0 - va) + white * va;
            g = g * (1.0 - va) + white * va;
            b = b * (1.0 - va) + white * va;
            let i = (y * size + x) * 4;
            out[i] = b as u8;
            out[i + 1] = g as u8;
            out[i + 2] = r as u8;
            out[i + 3] = (a * 255.0) as u8;
        }
    }
    out
}

unsafe fn make_icon(px: i32, enabled: bool) -> HICON {
    let size = px as usize;
    let pixels = render_icon(size, enabled);

    let bmi = BITMAPINFO {
        bmi_header: BITMAPINFOHEADER {
            bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: px,
            bi_height: -px,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels: 0,
            bi_y_pels: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0],
    };
    let screen = GetDC(0);
    let dc = CreateCompatibleDC(screen);
    let mut bits: *mut c_void = std::ptr::null_mut();
    let color = CreateDIBSection(dc, &bmi, 0, &mut bits, 0, 0);
    if color == 0 || bits.is_null() {
        DeleteDC(dc);
        ReleaseDC(0, screen);
        return LoadIconW(0, 32516u16 as usize as *const u16);
    }
    std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());

    let mask_bits = vec![0u8; ((px * px) as usize) / 8 + 8];
    let mask = CreateBitmap(px, px, 1, 1, mask_bits.as_ptr() as *const c_void);

    let info = ICONINFO {
        f_icon: 1,
        x_hotspot: 0,
        y_hotspot: 0,
        hbm_mask: mask,
        hbm_color: color,
    };
    let icon = CreateIconIndirect(&info);
    DeleteObject(color);
    DeleteObject(mask);
    DeleteDC(dc);
    ReleaseDC(0, screen);
    icon
}

// ─────────────────────────── khay hệ thống ───────────────────────────

unsafe fn tray_data(u: &Ui, tip: &str) -> NOTIFYICONDATAW {
    let mut d: NOTIFYICONDATAW = std::mem::zeroed();
    d.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    d.hwnd = u.hwnd;
    d.u_id = 1;
    d.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    d.u_callback_message = WM_TRAY;
    d.h_icon = if u.current_icon_on { u.icon_on } else { u.icon_off };
    let t: Vec<u16> = tip.encode_utf16().take(127).collect();
    d.sz_tip[..t.len()].copy_from_slice(&t);
    d
}

fn tip_text(s: &Settings, sleeping: bool) -> String {
    if !s.enabled {
        format!("RustKey · {} — đang TẮT", s.method.name())
    } else if sleeping {
        format!("RustKey · {} — ngủ đông (game)", s.method.name())
    } else {
        format!("RustKey · {} — đang BẬT", s.method.name())
    }
}

unsafe fn add_tray(u: &mut Ui) {
    if u.tray_added {
        return;
    }
    let s = settings::get();
    u.current_icon_on = s.enabled;
    let d = tray_data(u, &tip_text(&s, false));
    if Shell_NotifyIconW(NIM_ADD, &d) != 0 {
        u.tray_added = true;
    }
}

unsafe fn refresh_tray(u: &mut Ui) {
    if !u.tray_added {
        return;
    }
    let s = settings::get();
    let on = s.enabled;
    if on != u.current_icon_on {
        u.current_icon_on = on;
        SendMessageW(u.hwnd, WM_SETICON, 1, if on { u.icon_on } else { u.icon_off });
    }
    let tip = tip_text(&s, false);
    let d = tray_data(u, &tip);
    let d = NOTIFYICONDATAW {
        u_flags: NIF_ICON | NIF_TIP,
        ..d
    };
    Shell_NotifyIconW(NIM_MODIFY, &d);
}

// ─────────────────────────── bảng cài đặt ───────────────────────────

unsafe fn make_font(dpi: i32, pt: i32, bold: bool) -> HFONT {
    let height = -(pt * dpi) / 72;
    let face = wide("Segoe UI");
    CreateFontW(
        height,
        0,
        0,
        0,
        if bold { FW_BOLD } else { FW_NORMAL },
        0,
        0,
        0,
        DEFAULT_CHARSET,
        0,
        0,
        CLEARTYPE_QUALITY,
        0,
        face.as_ptr(),
    )
}

unsafe fn add_control(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    font: HFONT,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    let hwnd = CreateWindowExW(
        0,
        cls.as_ptr(),
        txt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null_mut(),
    );
    if font != 0 {
        SendMessageW(hwnd, 0x0030 /* WM_SETFONT */, font as usize, 1);
    }
    hwnd
}

unsafe fn build_ui(hwnd: HWND) -> Box<Ui> {
    let screen = GetDC(0);
    let dpi = GetDeviceCaps(screen, 88 /* LOGPIXELSX */).max(96);
    ReleaseDC(0, screen);
    let sc = |v: i32| (v * dpi + 48) / 96;

    let font = make_font(dpi, 9, false);
    let font_bold = make_font(dpi, 9, true);

    let icon_on = make_icon(sc(32), true);
    let icon_off = make_icon(sc(32), false);
    let s = settings::get();

    let cw = sc(CLIENT_W);

    let chk_enabled = add_control(
        hwnd,
        "BUTTON",
        "Bật bộ gõ tiếng Việt   (Ctrl + Alt + V)",
        BS_AUTOCHECKBOX | WS_TABSTOP,
        sc(16),
        sc(14),
        cw - sc(32),
        sc(24),
        ID_CHK_ENABLED,
        font_bold,
    );
    add_control(hwnd, "BUTTON", "Kiểu gõ", BS_GROUPBOX, sc(12), sc(46), cw - sc(24), sc(84), 0, font);
    let rad_telex = add_control(
        hwnd,
        "BUTTON",
        "Telex",
        BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
        sc(28),
        sc(68),
        cw - sc(56),
        sc(24),
        ID_RAD_TELEX,
        font,
    );
    let rad_vni = add_control(
        hwnd,
        "BUTTON",
        "VNI",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        sc(28),
        sc(96),
        cw - sc(56),
        sc(24),
        ID_RAD_VNI,
        font,
    );

    add_control(hwnd, "BUTTON", "Tuỳ chọn", BS_GROUPBOX, sc(12), sc(138), cw - sc(24), sc(84), 0, font);
    let chk_sleep = add_control(
        hwnd,
        "BUTTON",
        "Ngủ đông khi chơi game   (Ctrl + Alt + G)",
        BS_AUTOCHECKBOX | WS_TABSTOP,
        sc(28),
        sc(160),
        cw - sc(56),
        sc(24),
        ID_CHK_SLEEP,
        font,
    );
    let chk_autostart = add_control(
        hwnd,
        "BUTTON",
        "Khởi động cùng máy",
        BS_AUTOCHECKBOX | WS_TABSTOP,
        sc(28),
        sc(188),
        cw - sc(56),
        sc(24),
        ID_CHK_AUTOSTART,
        font,
    );

    let lbl_status = add_control(hwnd, "STATIC", "", SS_LEFT, sc(16), sc(228), cw - sc(32), sc(20), 0, font);

    add_control(
        hwnd,
        "BUTTON",
        "Thoát",
        BS_PUSHBUTTON | WS_TABSTOP,
        sc(16),
        sc(252),
        sc(96),
        sc(28),
        ID_BTN_QUIT,
        font,
    );
    add_control(
        hwnd,
        "BUTTON",
        "Ẩn xuống khay",
        BS_PUSHBUTTON | WS_TABSTOP,
        cw - sc(16) - sc(150),
        sc(252),
        sc(150),
        sc(28),
        ID_BTN_HIDE,
        font_bold,
    );

    let mut ui = Box::new(Ui {
        hwnd,
        chk_enabled,
        rad_telex,
        rad_vni,
        chk_sleep,
        chk_autostart,
        lbl_status,
        icon_on,
        icon_off,
        current_icon_on: s.enabled,
        tray_added: false,
        quitting: false,
    });

    // Trạng thái ban đầu
    let check = |on: bool| if on { BST_CHECKED } else { BST_UNCHECKED };
    SendMessageW(chk_enabled, BM_SETCHECK, check(s.enabled), 0);
    SendMessageW(chk_sleep, BM_SETCHECK, check(s.auto_sleep), 0);
    SendMessageW(chk_autostart, BM_SETCHECK, check(s.autostart), 0);
    SendMessageW(rad_telex, BM_SETCHECK, check(s.method == Method::Telex), 0);
    SendMessageW(rad_vni, BM_SETCHECK, check(s.method == Method::Vni), 0);
    update_status_label(&mut ui);

    SendMessageW(hwnd, WM_SETICON, 1, icon_on);
    SendMessageW(hwnd, WM_SETICON, 0, icon_on);
    ui
}

fn update_status_label(u: &mut Ui) {
    let s = settings::get();
    let text = format!(
        "Trạng thái: {} · Kiểu gõ {}",
        if s.enabled { "đang bật" } else { "đang tắt" },
        s.method.name()
    );
    unsafe {
        let w = wide(&text);
        SetWindowTextW(u.lbl_status, w.as_ptr());
    }
}

fn sync_controls(u: &mut Ui) {
    let s = settings::get();
    unsafe {
        let check = |on: bool| if on { BST_CHECKED } else { BST_UNCHECKED };
        SendMessageW(u.chk_enabled, BM_SETCHECK, check(s.enabled), 0);
        SendMessageW(u.chk_sleep, BM_SETCHECK, check(s.auto_sleep), 0);
        SendMessageW(u.chk_autostart, BM_SETCHECK, check(s.autostart), 0);
        SendMessageW(u.rad_telex, BM_SETCHECK, check(s.method == Method::Telex), 0);
        SendMessageW(u.rad_vni, BM_SETCHECK, check(s.method == Method::Vni), 0);
    }
    update_status_label(u);
    unsafe { refresh_tray(u) };
}

/// Đọc trạng thái các ô điều khiển → lưu cấu hình.
unsafe fn apply_from_controls(u: &mut Ui) {
    let checked = |h: HWND| SendMessageW(h, BM_GETCHECK_SAFE, 0, 0) == BST_CHECKED as isize;
    let enabled = checked(u.chk_enabled);
    let telex = checked(u.rad_telex);
    let sleep = checked(u.chk_sleep);
    let autostart = checked(u.chk_autostart);

    let old = settings::get();
    if autostart != old.autostart {
        platform::set_autostart(autostart);
    }
    let new = Settings {
        enabled,
        method: if telex { Method::Telex } else { Method::Vni },
        auto_sleep: sleep,
        autostart,
    };
    if new != old {
        settings::set(new);
        if let Err(e) = new.save() {
            eprintln!("RustKey: không lưu cấu hình: {e}");
        }
    }
    update_status_label(u);
    refresh_tray(u);
}

const BM_GETCHECK_SAFE: u32 = 0x00F0;

unsafe fn show_window(u: &mut Ui) {
    ShowWindow(u.hwnd, SW_SHOW);
    ShowWindow(u.hwnd, SW_RESTORE);
    SetForegroundWindow(u.hwnd);
    sync_controls(u);
}

unsafe fn hide_window(u: &mut Ui) {
    ShowWindow(u.hwnd, SW_HIDE);
}

unsafe fn toggle_window(u: &mut Ui) {
    if IsWindowVisible(u.hwnd) != 0 {
        hide_window(u);
    } else {
        show_window(u);
    }
}

// ─────────────────────────── menu khay ───────────────────────────

unsafe fn show_tray_menu(u: &mut Ui) {
    let s = settings::get();
    let menu = CreatePopupMenu();
    let chk = |on: bool| if on { MF_CHECKED } else { 0 };
    AppendMenuW(menu, MF_STRING | chk(s.enabled), CMD_TOGGLE, wide(&format!("Bật bộ gõ (Ctrl+Alt+V)")).as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(menu, MF_STRING | chk(s.method == Method::Telex), CMD_TELEX, wide("Kiểu gõ Telex").as_ptr());
    AppendMenuW(menu, MF_STRING | chk(s.method == Method::Vni), CMD_VNI, wide("Kiểu gõ VNI").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(menu, MF_STRING | chk(s.auto_sleep), CMD_SLEEP, wide("Ngủ đông khi chơi game").as_ptr());
    AppendMenuW(menu, MF_STRING | chk(s.autostart), CMD_AUTOSTART, wide("Khởi động cùng Windows").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(menu, MF_STRING, CMD_OPEN, wide("Cài đặt…").as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_QUIT, wide("Thoát RustKey").as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(u.hwnd);
    let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, 0, u.hwnd, std::ptr::null());
    DestroyMenu(menu);

    match cmd as usize {
        CMD_TOGGLE => {
            settings::update_and_save(|s| s.enabled = !s.enabled);
        }
        CMD_TELEX => {
            settings::update_and_save(|s| s.method = Method::Telex);
        }
        CMD_VNI => {
            settings::update_and_save(|s| s.method = Method::Vni);
        }
        CMD_SLEEP => {
            settings::update_and_save(|s| s.auto_sleep = !s.auto_sleep);
        }
        CMD_AUTOSTART => {
            let on = !settings::get().autostart;
            platform::set_autostart(on);
            settings::update_and_save(|s| s.autostart = on);
        }
        CMD_OPEN => show_window(u),
        CMD_QUIT => {
            u.quitting = true;
            PostMessageW(u.hwnd, WM_CLOSE, 0, 0);
        }
        _ => {}
    }
    sync_controls(u);
}

// ─────────────────────────── vẽ ───────────────────────────

unsafe fn paint(u: &Ui, hdc: HDC) {
    // Giao diện phẳng kiểu UniKey/EVKey: chỉ tô nền, phần còn lại là control native.
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(u.hwnd, &mut rc);
    let bg = GetSysColorBrush(COLOR_BTNFACE);
    FillRect(hdc, &rc, bg);
}

// ─────────────────────────── window proc ───────────────────────────

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            with_ui(|u| unsafe { paint(u, hdc) });
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wp as HDC;
            SetBkMode(hdc, TRANSPARENT);
            GetSysColorBrush(COLOR_BTNFACE) as isize
        }
        WM_COMMAND => {
            let id = wp & 0xFFFF;
            let code = (wp >> 16) & 0xFFFF;
            with_ui(|u| unsafe {
                match id {
                    ID_BTN_QUIT => {
                        u.quitting = true;
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                    ID_BTN_HIDE => hide_window(u),
                    ID_CHK_ENABLED | ID_RAD_TELEX | ID_RAD_VNI | ID_CHK_SLEEP | ID_CHK_AUTOSTART => {
                        // BN_CLICKED = 0
                        if code == 0 {
                            apply_from_controls(u);
                        }
                    }
                    _ => {}
                }
            });
            0
        }
        WM_TIMER => {
            let flags = settings::take_pending();
            with_ui(|u| unsafe {
                if flags & settings::FLAG_OPEN != 0 {
                    show_window(u);
                } else if flags & settings::FLAG_CHANGED != 0 {
                    sync_controls(u);
                }
                update_status_label(u);
            });
            0
        }
        WM_TRAY => {
            let event = (lp & 0xFFFF) as usize;
            const WM_LBUTTONUP: usize = 0x0202;
            const WM_LBUTTONDBLCLK: usize = 0x0203;
            const WM_RBUTTONUP: usize = 0x0205;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    with_ui(|u| unsafe { toggle_window(u) });
                }
                WM_RBUTTONUP => {
                    with_ui(|u| unsafe { show_tray_menu(u) });
                }
                _ => {}
            };
            0
        }
        WM_SHOW_WINDOW => {
            with_ui(|u| unsafe { show_window(u) });
            0
        }
        WM_CLOSE => {
            let quitting = with_ui(|u| u.quitting).unwrap_or(true);
            if quitting {
                DestroyWindow(hwnd);
            } else {
                with_ui(|u| unsafe { hide_window(u) });
            }
            0
        }
        WM_DESTROY => {
            with_ui(|u| unsafe {
                if u.tray_added {
                    let d = tray_data(u, "");
                    Shell_NotifyIconW(NIM_DELETE, &d);
                    u.tray_added = false;
                }
            });
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ─────────────────────────── chạy ───────────────────────────

pub fn run() {
    unsafe {
        SetProcessDPIAware();
        // Chỉ một bản chạy: bản thứ hai sẽ gọi bản đầu hiện bảng cài đặt.
        let guard_name = wide("RustKey_SingleInstance_Mutex");
        CreateMutexW(std::ptr::null(), 0, guard_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let cls = class_name();
            let existing = FindWindowW(cls.as_ptr(), std::ptr::null());
            if existing != 0 {
                PostMessageW(existing, WM_SHOW_WINDOW, 0, 0);
            }
            return;
        }

        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = class_name();
        let wc = WNDCLASSW {
            style: 0x0002 | 0x0001, // CS_HREDRAW | CS_VREDRAW
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, 32512u16 as usize as *const u16), // IDC_ARROW
            hbr_background: GetSysColorBrush(COLOR_BTNFACE),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
        };
        RegisterClassW(&wc);

        let dpi = {
            let dc = GetDC(0);
            let d = GetDeviceCaps(dc, 88).max(96);
            ReleaseDC(0, dc);
            d
        };
        let sc = |v: i32| (v * dpi + 48) / 96;

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

        // Vùng nội dung cố định; quy đổi ra kích thước cửa sổ (gồm viền + tiêu đề).
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: sc(CLIENT_W),
            bottom: sc(CLIENT_H),
        };
        AdjustWindowRect(&mut wr, style, 0);
        let win_w = wr.right - wr.left;
        let win_h = wr.bottom - wr.top;

        let title = wide("RustKey — Bộ gõ tiếng Việt");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            // giữa màn hình
            {
                let dc = GetDC(0);
                let sw = GetDeviceCaps(dc, 8 /* HORZRES */);
                ReleaseDC(0, dc);
                ((sw - win_w) / 2).max(0)
            },
            sc(140),
            win_w,
            win_h,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            MessageBoxW(
                0,
                wide("Không tạo được cửa sổ.").as_ptr(),
                wide("RustKey").as_ptr(),
                0x10,
            );
            return;
        }

        let ui = build_ui(hwnd);
        {
            let mut guard = match UI.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            *guard = Some(ui);
        }

        if !platform::start_backend() {
            MessageBoxW(
                hwnd,
                wide("Không cài được hook bàn phím.\nHãy chạy RustKey bằng quyền Administrator để gõ được trong mọi ứng dụng.")
                    .as_ptr(),
                wide("RustKey").as_ptr(),
                0x30,
            );
        }

        with_ui(|u| {
            add_tray(u);
            sync_controls(u);
        });

        SetTimer(hwnd, 1, 400, std::ptr::null());
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
