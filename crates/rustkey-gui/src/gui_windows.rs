//! RustKey GUI — bản Windows: icon dưới khay hệ thống + bảng cài đặt kiểu UniKey/EVKey.
//!
//! Toàn bộ dùng Win32 trực tiếp, không thư viện ngoài, không cửa sổ console.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::c_void;
use std::sync::Mutex;

use rustkey_core::platform;
use rustkey_core::settings::{self, Encoding, Method, Settings, SwitchKey, ToneStyle};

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
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

const BS_PUSHBUTTON: u32 = 0x0000;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_GROUPBOX: u32 = 0x0007;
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
const CLIENT_W: i32 = 520;
const CLIENT_H: i32 = 424;

// Màu thương hiệu (RGB)
const BRAND_R: u8 = 0xF2;
const BRAND_G: u8 = 0x50;
const BRAND_B: u8 = 0x2C;
const BRAND2_R: u8 = 0xC8;
const BRAND2_G: u8 = 0x1E;
const BRAND2_B: u8 = 0x3C;

// ID điều khiển — nhóm "Bộ gõ"
const ID_CHK_ENABLED: usize = 1000;
const ID_CMB_ENCODING: usize = 1001;
const ID_CMB_METHOD: usize = 1002;
const ID_CMB_SWITCH: usize = 1003;
const ID_CMB_TONE: usize = 1004;

// Nhóm "Tuỳ chọn khác"
const ID_CHK_FREE: usize = 1010;
const ID_CHK_SPELL: usize = 1011;
const ID_CHK_AUTOCORRECT: usize = 1012;
const ID_CHK_CLIPBOARD: usize = 1013;
const ID_CHK_NOTIFY: usize = 1014;
const ID_CHK_WARN: usize = 1015;

// Nhóm "Gõ tắt"
const ID_CHK_SHORTCUTS: usize = 1020;
const ID_CHK_SHORTCUTS_OFF: usize = 1021;
const ID_BTN_SHORTCUTS: usize = 1022;

// Nhóm "Hệ thống"
const ID_CHK_START: usize = 1030;
const ID_CHK_AUTOSTART: usize = 1031;
const ID_CHK_PERAPP: usize = 1032;
const ID_CHK_VI: usize = 1033;
const ID_CHK_SLEEP: usize = 1034;

// Nút dưới cùng
const ID_BTN_HELP: usize = 1040;
const ID_BTN_ABOUT: usize = 1041;
const ID_BTN_DEFAULTS: usize = 1042;
const ID_BTN_MIN: usize = 1043;
const ID_BTN_CLOSE: usize = 1044;
const ID_BTN_EXIT: usize = 1045;

// Hộp thoại bảng gõ tắt
const ID_EDIT_SHORTCUTS: usize = 1050;
const ID_BTN_SAVE_SC: usize = 1051;
const ID_BTN_CANCEL_SC: usize = 1052;

// Lệnh menu khay
const CMD_TOGGLE: usize = 1;
const CMD_TELEX: usize = 2;
const CMD_VNI: usize = 3;
const CMD_SLEEP: usize = 4;
const CMD_OPEN: usize = 5;
const CMD_AUTOSTART: usize = 6;
const CMD_QUIT: usize = 7;
const CMD_CLIPBOARD: usize = 8;

const WS_VSCROLL: u32 = 0x0020_0000;
const WS_BORDER: u32 = 0x0080_0000;
const CBS_DROPDOWNLIST: u32 = 0x0000_0003;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const CB_RESETCONTENT: u32 = 0x014B;
const BM_GETCHECK: u32 = 0x00F0;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_WANTRETURN: u32 = 0x1000;
const SW_MINIMIZE: i32 = 6;
const WM_GETTEXT: u32 = 0x000D;
const WM_GETTEXTLENGTH: u32 = 0x000E;
const MB_ICONINFORMATION: u32 = 0x0000_0040;

const NIF_INFO: u32 = 0x10;
const NIIF_INFO: u32 = 0x1;
const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;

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
    fn SetFocus(hwnd: HWND) -> HWND;
    fn EnableWindow(hwnd: HWND, enable: i32) -> i32;
    fn OpenClipboard(hwnd: HWND) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(format: u32) -> isize;
    fn SetClipboardData(format: u32, mem: isize) -> isize;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
    fn GetClipboardSequenceNumber() -> u32;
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
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(mem: isize) -> *mut c_void;
    fn GlobalUnlock(mem: isize) -> i32;
    fn GlobalFree(mem: isize) -> isize;
    fn lstrlenW(text: *const u16) -> i32;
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

    // Nhóm "Bộ gõ"
    grp_controls: HWND,
    chk_enabled: HWND,
    lbl_encoding: HWND,
    lbl_method: HWND,
    lbl_switch: HWND,
    cmb_encoding: HWND,
    cmb_method: HWND,
    cmb_switch: HWND,

    // Nhóm "Tuỳ chọn khác"
    grp_other: HWND,
    lbl_tone: HWND,
    cmb_tone: HWND,
    chk_free: HWND,
    chk_spell: HWND,
    chk_autocorrect: HWND,
    chk_clipboard: HWND,
    chk_notify: HWND,
    chk_warn: HWND,

    // Nhóm "Gõ tắt"
    grp_shortcuts: HWND,
    chk_shortcuts: HWND,
    chk_shortcuts_off: HWND,
    btn_shortcuts: HWND,

    // Nhóm "Hệ thống"
    grp_system: HWND,
    chk_start: HWND,
    chk_autostart: HWND,
    chk_perapp: HWND,
    chk_vi: HWND,
    chk_sleep: HWND,
    lbl_note: HWND,

    // Nút
    btn_help: HWND,
    btn_about: HWND,
    btn_defaults: HWND,
    btn_min: HWND,
    btn_close: HWND,
    btn_exit: HWND,

    icon_on: HICON,
    icon_off: HICON,
    current_icon_on: bool,
    tray_added: bool,
    quitting: bool,
    /// Số thứ tự clipboard lần trước (để tự chuẩn hoá khi bật tuỳ chọn).
    clip_seq: u32,
}

static UI: Mutex<Option<Box<Ui>>> = Mutex::new(None);

struct ScDialog {
    hwnd: HWND,
    edit: HWND,
}

static SC: Mutex<Option<ScDialog>> = Mutex::new(None);

fn with_ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let mut guard = match UI.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    guard.as_mut().map(|u| f(u))
}

fn with_sc<R>(f: impl FnOnce(&mut ScDialog) -> R) -> Option<R> {
    let mut guard = match SC.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    guard.as_mut().map(|d| f(d))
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
                        let glyph_d = if enabled {
                            // V
                            let d1 = dist_seg(px, py, n * 0.31, n * 0.29, n * 0.50, n * 0.72) - stroke;
                            let d2 = dist_seg(px, py, n * 0.50, n * 0.72, n * 0.69, n * 0.29) - stroke;
                            d1.min(d2)
                        } else {
                            // E
                            let d1 = dist_seg(px, py, n * 0.33, n * 0.28, n * 0.33, n * 0.72) - stroke;
                            let d2 = dist_seg(px, py, n * 0.33, n * 0.28, n * 0.67, n * 0.28) - stroke;
                            let d3 = dist_seg(px, py, n * 0.33, n * 0.50, n * 0.60, n * 0.50) - stroke;
                            let d4 = dist_seg(px, py, n * 0.33, n * 0.72, n * 0.67, n * 0.72) - stroke;
                            d1.min(d2).min(d3).min(d4)
                        };
                        if glyph_d <= 0.0 {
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
        format!("RustKey · E · {} — đang TẮT (tiếng Anh)", s.method.name())
    } else if sleeping {
        format!("RustKey · V · {} — ngủ đông (game)", s.method.name())
    } else {
        format!("RustKey · V · {} — đang BẬT (tiếng Việt)", s.method.name())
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

fn t(vi: bool, vi_text: &'static str, en_text: &'static str) -> &'static str {
    if vi {
        vi_text
    } else {
        en_text
    }
}

unsafe fn set_text(hwnd: HWND, text: &str) {
    if hwnd == 0 {
        return;
    }
    let w = wide(text);
    SetWindowTextW(hwnd, w.as_ptr());
}

unsafe fn set_check(hwnd: HWND, on: bool) {
    SendMessageW(
        hwnd,
        BM_SETCHECK,
        if on { BST_CHECKED } else { BST_UNCHECKED },
        0,
    );
}

unsafe fn is_checked(hwnd: HWND) -> bool {
    SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as isize
}

unsafe fn fill_combo(hwnd: HWND, items: &[&str], selected: usize) {
    SendMessageW(hwnd, CB_RESETCONTENT, 0, 0);
    for item in items {
        let w = wide(item);
        SendMessageW(hwnd, CB_ADDSTRING, 0, w.as_ptr() as isize);
    }
    let selected = if selected < items.len() { selected } else { 0 };
    SendMessageW(hwnd, CB_SETCURSEL, selected, 0);
}

unsafe fn combo_idx(hwnd: HWND) -> usize {
    let index = SendMessageW(hwnd, CB_GETCURSEL, 0, 0);
    if index < 0 {
        0
    } else {
        index as usize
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
    let vi = s.vietnamese_ui;

    let add = |class: &str,
               text: &str,
               style: u32,
               x: i32,
               y: i32,
               w: i32,
               h: i32,
               id: usize,
               f: HFONT|
     -> HWND {
        unsafe { add_control(hwnd, class, text, style, sc(x), sc(y), sc(w), sc(h), id, f) }
    };

    // ── Cột trái: Bộ gõ ────────────────────────────────────────────────
    let grp_controls = add(
        "BUTTON",
        t(vi, "Bộ gõ", "Input"),
        BS_GROUPBOX,
        12,
        12,
        244,
        148,
        0,
        font_bold,
    );
    let chk_enabled = add(
        "BUTTON",
        t(vi, "Bật bộ gõ tiếng Việt", "Enable Vietnamese input"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        26,
        220,
        20,
        ID_CHK_ENABLED,
        font,
    );
    let lbl_encoding = add(
        "STATIC",
        t(vi, "Bảng mã:", "Encoding:"),
        SS_LEFT,
        24,
        54,
        80,
        18,
        0,
        font,
    );
    let cmb_encoding = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        106,
        51,
        138,
        160,
        ID_CMB_ENCODING,
        font,
    );
    let lbl_method = add(
        "STATIC",
        t(vi, "Kiểu gõ:", "Method:"),
        SS_LEFT,
        24,
        82,
        80,
        18,
        0,
        font,
    );
    let cmb_method = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        106,
        79,
        138,
        160,
        ID_CMB_METHOD,
        font,
    );
    let lbl_switch = add(
        "STATIC",
        t(vi, "Phím chuyển:", "Switch key:"),
        SS_LEFT,
        24,
        110,
        80,
        18,
        0,
        font,
    );
    let cmb_switch = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        106,
        107,
        138,
        160,
        ID_CMB_SWITCH,
        font,
    );

    // ── Cột trái: Tuỳ chọn khác ───────────────────────────────────────
    let grp_other = add(
        "BUTTON",
        t(vi, "Tuỳ chọn khác", "Other options"),
        BS_GROUPBOX,
        12,
        168,
        244,
        204,
        0,
        font_bold,
    );
    let lbl_tone = add(
        "STATIC",
        t(vi, "Đặt dấu thanh:", "Tone placement:"),
        SS_LEFT,
        24,
        190,
        100,
        18,
        0,
        font,
    );
    let cmb_tone = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        126,
        187,
        118,
        140,
        ID_CMB_TONE,
        font,
    );
    let chk_free = add(
        "BUTTON",
        t(vi, "Cho phép gõ tự do", "Allow free typing"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        216,
        220,
        20,
        ID_CHK_FREE,
        font,
    );
    let chk_spell = add(
        "BUTTON",
        t(vi, "Kiểm tra chính tả", "Check spelling"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        242,
        220,
        20,
        ID_CHK_SPELL,
        font,
    );
    let chk_autocorrect = add(
        "BUTTON",
        t(vi, "Tự động sửa lỗi gõ", "Auto-fix typos"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        268,
        220,
        20,
        ID_CHK_AUTOCORRECT,
        font,
    );
    let chk_clipboard = add(
        "BUTTON",
        t(vi, "Chuyển Clipboard sang Unicode", "Convert clipboard to Unicode"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        294,
        220,
        20,
        ID_CHK_CLIPBOARD,
        font,
    );
    let chk_notify = add(
        "BUTTON",
        t(vi, "Hiện thông báo khi đổi chế độ", "Show mode notifications"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        320,
        220,
        20,
        ID_CHK_NOTIFY,
        font,
    );
    let chk_warn = add(
        "BUTTON",
        t(vi, "Cảnh báo khi chuyển ngôn ngữ", "Warn on language switch"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        346,
        220,
        20,
        ID_CHK_WARN,
        font,
    );

    // ── Cột phải: Gõ tắt ──────────────────────────────────────────────
    let grp_shortcuts = add(
        "BUTTON",
        t(vi, "Gõ tắt", "Text shortcuts"),
        BS_GROUPBOX,
        264,
        12,
        244,
        110,
        0,
        font_bold,
    );
    let chk_shortcuts = add(
        "BUTTON",
        t(vi, "Cho phép gõ tắt", "Enable text shortcuts"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        32,
        220,
        20,
        ID_CHK_SHORTCUTS,
        font,
    );
    let chk_shortcuts_off = add(
        "BUTTON",
        t(
            vi,
            "Gõ tắt cả khi tắt tiếng Việt",
            "Shortcuts even when Vietnamese is off",
        ),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        58,
        220,
        20,
        ID_CHK_SHORTCUTS_OFF,
        font,
    );
    let btn_shortcuts = add(
        "BUTTON",
        t(vi, "Bảng gõ tắt…", "Shortcut table…"),
        BS_PUSHBUTTON | WS_TABSTOP,
        276,
        84,
        130,
        24,
        ID_BTN_SHORTCUTS,
        font,
    );

    // ── Cột phải: Hệ thống ────────────────────────────────────────────
    let grp_system = add(
        "BUTTON",
        t(vi, "Hệ thống", "System"),
        BS_GROUPBOX,
        264,
        130,
        244,
        242,
        0,
        font_bold,
    );
    let chk_start = add(
        "BUTTON",
        t(vi, "Hiện hội thoại khi khởi động", "Show dialog on startup"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        150,
        220,
        20,
        ID_CHK_START,
        font,
    );
    let chk_autostart = add(
        "BUTTON",
        t(vi, "Khởi động cùng Windows", "Start with Windows"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        176,
        220,
        20,
        ID_CHK_AUTOSTART,
        font,
    );
    let chk_perapp = add(
        "BUTTON",
        t(vi, "Ghi nhớ theo ứng dụng", "Remember per application"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        202,
        220,
        20,
        ID_CHK_PERAPP,
        font,
    );
    let chk_vi = add(
        "BUTTON",
        t(vi, "Giao diện tiếng Việt", "Vietnamese interface"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        228,
        220,
        20,
        ID_CHK_VI,
        font,
    );
    let chk_sleep = add(
        "BUTTON",
        t(
            vi,
            "Ngủ đông khi chơi game",
            "Sleep when a game is fullscreen",
        ),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        276,
        254,
        220,
        20,
        ID_CHK_SLEEP,
        font,
    );
    let note_vi = "Phím tắt:\r\nCtrl+Alt+M — đổi Telex/VNI\r\nCtrl+Alt+G — ngủ đông khi chơi game\r\nCtrl+Alt+S — mở bảng cài đặt";
    let note_en = "Hotkeys:\r\nCtrl+Alt+M — Telex/VNI\r\nCtrl+Alt+G — game sleep\r\nCtrl+Alt+S — open settings";
    let lbl_note = add(
        "STATIC",
        t(vi, note_vi, note_en),
        SS_LEFT,
        276,
        286,
        220,
        74,
        0,
        font,
    );

    // ── Nút dưới cùng ─────────────────────────────────────────────────
    let btn_help = add(
        "BUTTON",
        t(vi, "Trợ giúp", "Help"),
        BS_PUSHBUTTON | WS_TABSTOP,
        12,
        384,
        72,
        28,
        ID_BTN_HELP,
        font,
    );
    let btn_about = add(
        "BUTTON",
        t(vi, "Giới thiệu", "About"),
        BS_PUSHBUTTON | WS_TABSTOP,
        90,
        384,
        84,
        28,
        ID_BTN_ABOUT,
        font,
    );
    let btn_defaults = add(
        "BUTTON",
        t(vi, "Mặc định", "Defaults"),
        BS_PUSHBUTTON | WS_TABSTOP,
        180,
        384,
        80,
        28,
        ID_BTN_DEFAULTS,
        font,
    );
    let btn_min = add(
        "BUTTON",
        t(vi, "Thu nhỏ", "Minimize"),
        BS_PUSHBUTTON | WS_TABSTOP,
        264,
        384,
        84,
        28,
        ID_BTN_MIN,
        font,
    );
    let btn_close = add(
        "BUTTON",
        t(vi, "Đóng", "Close"),
        BS_PUSHBUTTON | WS_TABSTOP,
        354,
        384,
        76,
        28,
        ID_BTN_CLOSE,
        font,
    );
    let btn_exit = add(
        "BUTTON",
        t(vi, "Thoát", "Exit"),
        BS_PUSHBUTTON | WS_TABSTOP,
        436,
        384,
        72,
        28,
        ID_BTN_EXIT,
        font_bold,
    );

    let mut ui = Box::new(Ui {
        hwnd,
        grp_controls,
        chk_enabled,
        lbl_encoding,
        lbl_method,
        lbl_switch,
        cmb_encoding,
        cmb_method,
        cmb_switch,
        grp_other,
        lbl_tone,
        cmb_tone,
        chk_free,
        chk_spell,
        chk_autocorrect,
        chk_clipboard,
        chk_notify,
        chk_warn,
        grp_shortcuts,
        chk_shortcuts,
        chk_shortcuts_off,
        btn_shortcuts,
        grp_system,
        chk_start,
        chk_autostart,
        chk_perapp,
        chk_vi,
        chk_sleep,
        lbl_note,
        btn_help,
        btn_about,
        btn_defaults,
        btn_min,
        btn_close,
        btn_exit,
        icon_on,
        icon_off,
        current_icon_on: s.enabled,
        tray_added: false,
        quitting: false,
        clip_seq: GetClipboardSequenceNumber(),
    });

    sync_controls(&mut ui);
    let initial_icon = if s.enabled { icon_on } else { icon_off };
    SendMessageW(hwnd, WM_SETICON, 1, initial_icon);
    SendMessageW(hwnd, WM_SETICON, 0, initial_icon);
    ui
}

unsafe fn update_dependent(u: &Ui, s: Settings) {
    EnableWindow(u.chk_shortcuts_off, if s.shortcuts_enabled { 1 } else { 0 });
}

unsafe fn sync_controls(u: &mut Ui) {
    let s = settings::get();
    let vi = s.vietnamese_ui;

    set_check(u.chk_enabled, s.enabled);

    let encodings = [
        encoding_label(Encoding::Unicode, vi),
        encoding_label(Encoding::UnicodeCompound, vi),
        encoding_label(Encoding::Viqr, vi),
    ];
    let enc_sel = Encoding::all()
        .iter()
        .position(|&e| e == s.encoding)
        .unwrap_or(0);
    fill_combo(u.cmb_encoding, &encodings, enc_sel);

    let methods = [Method::Telex.name(), Method::Vni.name()];
    let method_sel = if s.method == Method::Vni { 1 } else { 0 };
    fill_combo(u.cmb_method, &methods, method_sel);

    let switches = [
        SwitchKey::CtrlAltV.name(),
        SwitchKey::CtrlAltSpace.name(),
        SwitchKey::AltZ.name(),
    ];
    let switch_sel = SwitchKey::all()
        .iter()
        .position(|&k| k == s.switch_key)
        .unwrap_or(0);
    fill_combo(u.cmb_switch, &switches, switch_sel);

    let tones = [
        tone_label(ToneStyle::Traditional, vi),
        tone_label(ToneStyle::Modern, vi),
    ];
    let tone_sel = if s.tone_style == ToneStyle::Modern { 1 } else { 0 };
    fill_combo(u.cmb_tone, &tones, tone_sel);

    set_check(u.chk_free, s.free_typing);
    set_check(u.chk_spell, s.spell_check);
    set_check(u.chk_autocorrect, s.auto_correct);
    set_check(u.chk_clipboard, s.clipboard_unicode);
    set_check(u.chk_notify, s.notify);
    set_check(u.chk_warn, s.warn_switch);

    set_check(u.chk_shortcuts, s.shortcuts_enabled);
    set_check(u.chk_shortcuts_off, s.shortcuts_when_off);

    set_check(u.chk_start, s.show_on_start);
    set_check(u.chk_autostart, s.autostart);
    set_check(u.chk_perapp, s.per_app);
    set_check(u.chk_vi, s.vietnamese_ui);
    set_check(u.chk_sleep, s.auto_sleep);

    update_dependent(u, s);
    refresh_tray(u);
}

unsafe fn retranslate(u: &mut Ui, vi: bool) {
    set_text(
        u.hwnd,
        t(
            vi,
            "RustKey — Bộ gõ tiếng Việt",
            "RustKey — Vietnamese Input Method",
        ),
    );
    set_text(u.grp_controls, t(vi, "Bộ gõ", "Input"));
    set_text(
        u.chk_enabled,
        t(vi, "Bật bộ gõ tiếng Việt", "Enable Vietnamese input"),
    );
    set_text(u.lbl_encoding, t(vi, "Bảng mã:", "Encoding:"));
    set_text(u.lbl_method, t(vi, "Kiểu gõ:", "Method:"));
    set_text(u.lbl_switch, t(vi, "Phím chuyển:", "Switch key:"));

    set_text(u.grp_other, t(vi, "Tuỳ chọn khác", "Other options"));
    set_text(u.lbl_tone, t(vi, "Đặt dấu thanh:", "Tone placement:"));
    set_text(u.chk_free, t(vi, "Cho phép gõ tự do", "Allow free typing"));
    set_text(u.chk_spell, t(vi, "Kiểm tra chính tả", "Check spelling"));
    set_text(u.chk_autocorrect, t(vi, "Tự động sửa lỗi gõ", "Auto-fix typos"));
    set_text(
        u.chk_clipboard,
        t(
            vi,
            "Chuyển Clipboard sang Unicode",
            "Convert clipboard to Unicode",
        ),
    );
    set_text(
        u.chk_notify,
        t(
            vi,
            "Hiện thông báo khi đổi chế độ",
            "Show mode notifications",
        ),
    );
    set_text(
        u.chk_warn,
        t(
            vi,
            "Cảnh báo khi chuyển ngôn ngữ",
            "Warn on language switch",
        ),
    );

    set_text(u.grp_shortcuts, t(vi, "Gõ tắt", "Text shortcuts"));
    set_text(
        u.chk_shortcuts,
        t(vi, "Cho phép gõ tắt", "Enable text shortcuts"),
    );
    set_text(
        u.chk_shortcuts_off,
        t(
            vi,
            "Gõ tắt cả khi tắt tiếng Việt",
            "Shortcuts even when Vietnamese is off",
        ),
    );
    set_text(u.btn_shortcuts, t(vi, "Bảng gõ tắt…", "Shortcut table…"));

    set_text(u.grp_system, t(vi, "Hệ thống", "System"));
    set_text(
        u.chk_start,
        t(vi, "Hiện hội thoại khi khởi động", "Show dialog on startup"),
    );
    set_text(
        u.chk_autostart,
        t(vi, "Khởi động cùng Windows", "Start with Windows"),
    );
    set_text(
        u.chk_perapp,
        t(vi, "Ghi nhớ theo ứng dụng", "Remember per application"),
    );
    set_text(
        u.chk_vi,
        t(vi, "Giao diện tiếng Việt", "Vietnamese interface"),
    );
    set_text(
        u.chk_sleep,
        t(
            vi,
            "Ngủ đông khi chơi game",
            "Sleep when a game is fullscreen",
        ),
    );
    set_text(
        u.lbl_note,
        t(
            vi,
            "Phím tắt:\r\nCtrl+Alt+M — đổi Telex/VNI\r\nCtrl+Alt+G — ngủ đông khi chơi game\r\nCtrl+Alt+S — mở bảng cài đặt",
            "Hotkeys:\r\nCtrl+Alt+M — Telex/VNI\r\nCtrl+Alt+G — game sleep\r\nCtrl+Alt+S — open settings",
        ),
    );

    set_text(u.btn_help, t(vi, "Trợ giúp", "Help"));
    set_text(u.btn_about, t(vi, "Giới thiệu", "About"));
    set_text(u.btn_defaults, t(vi, "Mặc định", "Defaults"));
    set_text(u.btn_min, t(vi, "Thu nhỏ", "Minimize"));
    set_text(u.btn_close, t(vi, "Đóng", "Close"));
    set_text(u.btn_exit, t(vi, "Thoát", "Exit"));

    sync_controls(u);
}

unsafe fn apply_from_controls(u: &mut Ui) {
    let old = settings::get();
    let mut s = old;

    s.enabled = is_checked(u.chk_enabled);
    s.encoding = *Encoding::all()
        .get(combo_idx(u.cmb_encoding))
        .unwrap_or(&Encoding::Unicode);
    s.method = if combo_idx(u.cmb_method) == 1 {
        Method::Vni
    } else {
        Method::Telex
    };
    s.switch_key = *SwitchKey::all()
        .get(combo_idx(u.cmb_switch))
        .unwrap_or(&SwitchKey::CtrlAltV);
    s.tone_style = if combo_idx(u.cmb_tone) == 1 {
        ToneStyle::Modern
    } else {
        ToneStyle::Traditional
    };

    s.free_typing = is_checked(u.chk_free);
    s.spell_check = is_checked(u.chk_spell);
    s.auto_correct = is_checked(u.chk_autocorrect);
    s.clipboard_unicode = is_checked(u.chk_clipboard);
    s.notify = is_checked(u.chk_notify);
    s.warn_switch = is_checked(u.chk_warn);

    s.shortcuts_enabled = is_checked(u.chk_shortcuts);
    s.shortcuts_when_off = is_checked(u.chk_shortcuts_off);

    s.show_on_start = is_checked(u.chk_start);
    s.autostart = is_checked(u.chk_autostart);
    s.per_app = is_checked(u.chk_perapp);
    s.vietnamese_ui = is_checked(u.chk_vi);
    s.auto_sleep = is_checked(u.chk_sleep);

    if s.autostart != old.autostart {
        platform::set_autostart(s.autostart);
    }
    if s != old {
        settings::set(s);
        if let Err(e) = s.save() {
            eprintln!("RustKey: không lưu cấu hình: {e}");
        }
        if s.vietnamese_ui != old.vietnamese_ui {
            retranslate(u, s.vietnamese_ui);
            return;
        }
    }
    update_dependent(u, s);
    refresh_tray(u);
}

unsafe fn reset_defaults(u: &mut Ui) {
    let old = settings::get();
    let s = Settings::default();
    if old.autostart {
        platform::set_autostart(false);
    }
    settings::set(s);
    if let Err(e) = s.save() {
        eprintln!("RustKey: không lưu cấu hình: {e}");
    }
    retranslate(u, s.vietnamese_ui);
}

unsafe fn show_help(hwnd: HWND) {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let text = if vi {
        format!(
            "RustKey — trợ giúp nhanh\r\n\r\n\
             • Bật/tắt tiếng Việt: {}\r\n\
             • Đổi Telex/VNI: Ctrl+Alt+M\r\n\
             • Bật/tắt ngủ đông khi chơi game: Ctrl+Alt+G\r\n\
             • Mở bảng cài đặt: Ctrl+Alt+S\r\n\
             • Nháy đúp biểu tượng khay để mở bảng; nháy chuột phải để mở menu nhanh.\r\n\r\n\
             Bảng mã:\r\n\
             • Unicode — dùng cho hầu hết ứng dụng hiện đại.\r\n\
             • Unicode tổ hợp — cho phần mềm cũ cần dấu rời.\r\n\
             • VIQR — dạng gõ ASCII.\r\n\r\n\
             Gõ tắt: bật “Cho phép gõ tắt”, mở “Bảng gõ tắt…”, mỗi dòng nhập dạng:\r\n\
             \x20   tắt=nội dung\r\n\
             Ví dụ: vn=Việt Nam",
            s.switch_key.name()
        )
    } else {
        format!(
            "RustKey — quick help\r\n\r\n\
             • Toggle Vietnamese: {}\r\n\
             • Switch Telex/VNI: Ctrl+Alt+M\r\n\
             • Toggle game sleep: Ctrl+Alt+G\r\n\
             • Open settings: Ctrl+Alt+S\r\n\
             • Double-click the tray icon to open the panel; right-click for the quick menu.\r\n\r\n\
             Encodings:\r\n\
             • Unicode — for modern applications.\r\n\
             • Unicode Compound — for legacy software that expects separate marks.\r\n\
             • VIQR — plain ASCII input.\r\n\r\n\
             Text shortcuts: enable “Enable text shortcuts”, open “Shortcut table…”, one entry per line:\r\n\
             \x20   key=text\r\n\
             Example: vn=Viet Nam",
            s.switch_key.name()
        )
    };
    MessageBoxW(
        hwnd,
        wide(&text).as_ptr(),
        wide(t(vi, "Trợ giúp RustKey", "RustKey Help")).as_ptr(),
        MB_ICONINFORMATION,
    );
}

unsafe fn show_about(hwnd: HWND) {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let text = if vi {
        format!(
            "RustKey 1.1.0\r\n\
             Bộ gõ tiếng Việt mã nguồn mở, viết bằng Rust.\r\n\r\n\
             • Engine Telex/VNI dùng chung vncore.\r\n\
             • Giao diện native Win32, không phụ thuộc thư viện ngoài.\r\n\
             • Bảng mã: Unicode, Unicode tổ hợp, VIQR.\r\n\
             • Cấu hình: {}\r\n\r\n\
             Phím tắt: {} · Ctrl+Alt+M · Ctrl+Alt+G · Ctrl+Alt+S",
            settings::config_path().display(),
            s.switch_key.name()
        )
    } else {
        format!(
            "RustKey 1.1.0\r\n\
             Open-source Vietnamese input method written in Rust.\r\n\r\n\
             • Shared Telex/VNI engine (vncore).\r\n\
             • Native Win32 interface with no external UI dependencies.\r\n\
             • Encodings: Unicode, Unicode Compound, VIQR.\r\n\
             • Configuration: {}\r\n\r\n\
             Hotkeys: {} · Ctrl+Alt+M · Ctrl+Alt+G · Ctrl+Alt+S",
            settings::config_path().display(),
            s.switch_key.name()
        )
    };
    MessageBoxW(
        hwnd,
        wide(&text).as_ptr(),
        wide(t(vi, "Giới thiệu RustKey", "About RustKey")).as_ptr(),
        MB_ICONINFORMATION,
    );
}

// ─────────────────────────── bảng gõ tắt ───────────────────────────

unsafe fn shortcut_class_name() -> Vec<u16> {
    wide("RustKeyShortcutsWindow")
}

unsafe fn open_shortcuts_dialog(parent: HWND) {
    let existing = match SC.lock() {
        Ok(g) => g.as_ref().map(|d| d.hwnd),
        Err(p) => p.into_inner().as_ref().map(|d| d.hwnd),
    };
    if let Some(hwnd) = existing {
        ShowWindow(hwnd, SW_SHOW);
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
        return;
    }

    let s = settings::get();
    let vi = s.vietnamese_ui;
    let screen = GetDC(0);
    let dpi = GetDeviceCaps(screen, 88).max(96);
    ReleaseDC(0, screen);
    let sc = |v: i32| (v * dpi + 48) / 96;

    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let mut wr = RECT {
        left: 0,
        top: 0,
        right: sc(460),
        bottom: sc(344),
    };
    AdjustWindowRect(&mut wr, style, 0);
    let win_w = wr.right - wr.left;
    let win_h = wr.bottom - wr.top;
    let dc = GetDC(0);
    let sw = GetDeviceCaps(dc, 8);
    let sh = GetDeviceCaps(dc, 10);
    ReleaseDC(0, dc);
    let x = ((sw - win_w) / 2).max(0);
    let y = ((sh - win_h) / 2).max(0);

    let cls = shortcut_class_name();
    let title = wide(t(vi, "Bảng gõ tắt — RustKey", "Text shortcuts — RustKey"));
    let hwnd = CreateWindowExW(
        0,
        cls.as_ptr(),
        title.as_ptr(),
        style,
        x,
        y,
        win_w,
        win_h,
        0,
        0,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null_mut(),
    );
    if hwnd == 0 {
        return;
    }

    let font = make_font(dpi, 9, false);
    let font_bold = make_font(dpi, 9, true);
    add_control(
        hwnd,
        "STATIC",
        t(
            vi,
            "Mỗi dòng nhập dạng: từ-không-dấu=nội dung. Ví dụ: vn=Việt Nam",
            "One entry per line: key=text. Example: vn=Viet Nam",
        ),
        SS_LEFT,
        sc(12),
        sc(10),
        sc(436),
        sc(34),
        0,
        font,
    );
    let edit = add_control(
        hwnd,
        "EDIT",
        "",
        WS_BORDER
            | WS_VSCROLL
            | ES_MULTILINE
            | ES_AUTOVSCROLL
            | ES_AUTOHSCROLL
            | ES_WANTRETURN
            | WS_TABSTOP,
        sc(12),
        sc(48),
        sc(436),
        sc(240),
        ID_EDIT_SHORTCUTS,
        font,
    );
    add_control(
        hwnd,
        "BUTTON",
        t(vi, "Lưu", "Save"),
        BS_PUSHBUTTON | WS_TABSTOP,
        sc(12),
        sc(300),
        sc(100),
        sc(28),
        ID_BTN_SAVE_SC,
        font_bold,
    );
    add_control(
        hwnd,
        "BUTTON",
        t(vi, "Huỷ", "Cancel"),
        BS_PUSHBUTTON | WS_TABSTOP,
        sc(124),
        sc(300),
        sc(100),
        sc(28),
        ID_BTN_CANCEL_SC,
        font,
    );

    let mut text = String::new();
    for (key, value) in settings::shortcuts() {
        text.push_str(&key);
        text.push('=');
        text.push_str(&value);
        text.push_str("\r\n");
    }
    let wtext = wide(&text);
    SetWindowTextW(edit, wtext.as_ptr());

    let dialog = ScDialog { hwnd, edit };
    match SC.lock() {
        Ok(mut g) => *g = Some(dialog),
        Err(p) => *p.into_inner() = Some(dialog),
    }

    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(edit);
    let _ = parent;
}

unsafe fn save_shortcuts_dialog(hwnd: HWND, edit: HWND) {
    let len = SendMessageW(edit, WM_GETTEXTLENGTH, 0, 0).max(0) as usize;
    let mut buf = vec![0u16; len + 1];
    SendMessageW(edit, WM_GETTEXT, len + 1, buf.as_mut_ptr() as isize);
    let text = String::from_utf16_lossy(&buf[..len]);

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
    DestroyWindow(hwnd);
}

unsafe extern "system" fn sc_wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, GetSysColorBrush(COLOR_BTNFACE));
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
            match id {
                ID_BTN_SAVE_SC => {
                    if let Some(edit) = with_sc(|d| d.edit) {
                        save_shortcuts_dialog(hwnd, edit);
                    }
                }
                ID_BTN_CANCEL_SC => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            match SC.lock() {
                Ok(mut g) => {
                    if g.as_ref().map(|d| d.hwnd) == Some(hwnd) {
                        *g = None;
                    }
                }
                Err(p) => {
                    let mut g = p.into_inner();
                    if g.as_ref().map(|d| d.hwnd) == Some(hwnd) {
                        *g = None;
                    }
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ─────────────────────────── clipboard → Unicode dựng sẵn ───────────────────────────

// Bảng 6 thanh điệu: không, sắc, huyền, hỏi, ngã, nặng.
const VOWEL_A: [char; 6] = ['a', 'á', 'à', 'ả', 'ã', 'ạ'];
const VOWEL_A_BREVE: [char; 6] = ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'];
const VOWEL_A_CIRC: [char; 6] = ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'];
const VOWEL_E: [char; 6] = ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'];
const VOWEL_E_CIRC: [char; 6] = ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'];
const VOWEL_I: [char; 6] = ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'];
const VOWEL_O: [char; 6] = ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'];
const VOWEL_O_CIRC: [char; 6] = ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'];
const VOWEL_O_HORN: [char; 6] = ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'];
const VOWEL_U: [char; 6] = ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'];
const VOWEL_U_HORN: [char; 6] = ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'];
const VOWEL_Y: [char; 6] = ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'];

fn tone_index(tone: Option<char>) -> Option<usize> {
    match tone {
        None => Some(0),
        Some('\u{0301}') => Some(1), // sắc
        Some('\u{0300}') => Some(2), // huyền
        Some('\u{0309}') => Some(3), // hỏi
        Some('\u{0303}') => Some(4), // ngã
        Some('\u{0323}') => Some(5), // nặng
        _ => None,
    }
}

fn compose_vowel(base: char, shape: Option<char>, tone: Option<char>) -> Option<char> {
    let table: &[char; 6] = match (base.to_ascii_lowercase(), shape) {
        ('a', None) => &VOWEL_A,
        ('a', Some('\u{0306}')) => &VOWEL_A_BREVE,
        ('a', Some('\u{0302}')) => &VOWEL_A_CIRC,
        ('e', None) => &VOWEL_E,
        ('e', Some('\u{0302}')) => &VOWEL_E_CIRC,
        ('i', None) => &VOWEL_I,
        ('o', None) => &VOWEL_O,
        ('o', Some('\u{0302}')) => &VOWEL_O_CIRC,
        ('o', Some('\u{031B}')) => &VOWEL_O_HORN,
        ('u', None) => &VOWEL_U,
        ('u', Some('\u{031B}')) => &VOWEL_U_HORN,
        ('y', None) => &VOWEL_Y,
        _ => return None,
    };
    let index = tone_index(tone)?;
    let composed = table[index];
    Some(if base.is_ascii_uppercase() {
        composed.to_uppercase().next().unwrap_or(composed)
    } else {
        composed
    })
}

/// Gộp các dấu tổ hợp Unicode (NFD) thành chữ Việt dựng sẵn (NFC).
fn normalize_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let base = chars[i];
        if base.is_ascii_alphabetic() {
            let mut shape = None;
            let mut tone = None;
            let mut j = i + 1;
            while j < chars.len() {
                match chars[j] {
                    '\u{0302}' | '\u{0306}' | '\u{031B}' => {
                        shape = Some(chars[j]);
                        j += 1;
                    }
                    '\u{0300}' | '\u{0301}' | '\u{0303}' | '\u{0309}' | '\u{0323}' => {
                        tone = Some(chars[j]);
                        j += 1;
                    }
                    _ => break,
                }
            }
            if j > i + 1 {
                if let Some(composed) = compose_vowel(base, shape, tone) {
                    out.push(composed);
                } else {
                    out.push(base);
                    for &mark in &chars[i + 1..j] {
                        out.push(mark);
                    }
                }
                i = j;
                continue;
            }
        }
        out.push(base);
        i += 1;
    }
    out
}

unsafe fn read_clipboard(hwnd: HWND) -> Option<String> {
    if OpenClipboard(hwnd) == 0 {
        return None;
    }
    let mut out = None;
    let handle = GetClipboardData(CF_UNICODETEXT);
    if handle != 0 {
        let ptr = GlobalLock(handle);
        if !ptr.is_null() {
            let len = lstrlenW(ptr as *const u16);
            if len > 0 {
                let slice = std::slice::from_raw_parts(ptr as *const u16, len as usize);
                out = Some(String::from_utf16_lossy(slice));
            } else {
                out = Some(String::new());
            }
            GlobalUnlock(handle);
        }
    }
    CloseClipboard();
    out
}

unsafe fn write_clipboard(hwnd: HWND, text: &str) -> bool {
    if OpenClipboard(hwnd) == 0 {
        return false;
    }
    let mut ok = false;
    if EmptyClipboard() != 0 {
        let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let mem = GlobalAlloc(GMEM_MOVEABLE, utf16.len() * 2);
        if mem != 0 {
            let dst = GlobalLock(mem);
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst as *mut u16, utf16.len());
                GlobalUnlock(mem);
                if SetClipboardData(CF_UNICODETEXT, mem) != 0 {
                    ok = true;
                }
            }
            if !ok {
                GlobalFree(mem);
            }
        }
    }
    CloseClipboard();
    ok
}

unsafe fn normalize_clipboard(hwnd: HWND) -> bool {
    if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 {
        return false;
    }
    let text = match read_clipboard(hwnd) {
        Some(t) => t,
        None => return false,
    };
    let normalized = normalize_text(&text);
    if normalized == text {
        return true;
    }
    write_clipboard(hwnd, &normalized)
}

unsafe fn show_balloon(u: &mut Ui, msg: &str) {
    if !u.tray_added {
        return;
    }
    let mut d = tray_data(u, &tip_text(&settings::get(), false));
    d.u_flags = NIF_INFO;
    d.dw_info_flags = NIIF_INFO;
    let title = wide("RustKey");
    let n = title.len().saturating_sub(1).min(d.sz_info_title.len());
    d.sz_info_title[..n].copy_from_slice(&title[..n]);
    let info: Vec<u16> = msg
        .encode_utf16()
        .take(d.sz_info.len().saturating_sub(1))
        .collect();
    d.sz_info[..info.len()].copy_from_slice(&info);
    Shell_NotifyIconW(NIM_MODIFY, &d);
}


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
    let vi = s.vietnamese_ui;
    let menu = CreatePopupMenu();
    let chk = |on: bool| if on { MF_CHECKED } else { 0 };
    AppendMenuW(
        menu,
        MF_STRING | chk(s.enabled),
        CMD_TOGGLE,
        wide(&format!(
            "{} ({})",
            t(vi, "Bật bộ gõ", "Enable input"),
            s.switch_key.name()
        ))
        .as_ptr(),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(
        menu,
        MF_STRING | chk(s.method == Method::Telex),
        CMD_TELEX,
        wide("Telex").as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING | chk(s.method == Method::Vni),
        CMD_VNI,
        wide("VNI").as_ptr(),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(
        menu,
        MF_STRING | chk(s.auto_sleep),
        CMD_SLEEP,
        wide(t(
            vi,
            "Ngủ đông khi chơi game",
            "Sleep when a game is fullscreen",
        ))
        .as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING | chk(s.autostart),
        CMD_AUTOSTART,
        wide(t(vi, "Khởi động cùng Windows", "Start with Windows")).as_ptr(),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(
        menu,
        MF_STRING,
        CMD_CLIPBOARD,
        wide(t(
            vi,
            "Chuẩn hoá Clipboard → Unicode",
            "Normalize clipboard → Unicode",
        ))
        .as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING,
        CMD_OPEN,
        wide(t(vi, "Cài đặt…", "Settings…")).as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING,
        CMD_QUIT,
        wide(t(vi, "Thoát RustKey", "Quit RustKey")).as_ptr(),
    );

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(u.hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        u.hwnd,
        std::ptr::null(),
    );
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
        CMD_CLIPBOARD => {
            let ok = normalize_clipboard(u.hwnd);
            let msg = if ok {
                t(
                    vi,
                    "Đã chuẩn hoá Clipboard sang Unicode",
                    "Clipboard normalized to Unicode",
                )
                .to_string()
            } else {
                t(
                    vi,
                    "Không đọc được Clipboard",
                    "Could not read the clipboard",
                )
                .to_string()
            };
            settings::notify(msg.clone());
            show_balloon(u, &msg);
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
            with_ui(|u| unsafe {
                match id {
                    ID_BTN_HELP => show_help(hwnd),
                    ID_BTN_ABOUT => show_about(hwnd),
                    ID_BTN_DEFAULTS => reset_defaults(u),
                    ID_BTN_SHORTCUTS => open_shortcuts_dialog(hwnd),
                    ID_BTN_MIN => {
                        ShowWindow(hwnd, SW_MINIMIZE);
                    }
                    ID_BTN_CLOSE => hide_window(u),
                    ID_BTN_EXIT => {
                        u.quitting = true;
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                    ID_CHK_ENABLED
                    | ID_CHK_FREE
                    | ID_CHK_SPELL
                    | ID_CHK_AUTOCORRECT
                    | ID_CHK_CLIPBOARD
                    | ID_CHK_NOTIFY
                    | ID_CHK_WARN
                    | ID_CHK_SHORTCUTS
                    | ID_CHK_SHORTCUTS_OFF
                    | ID_CHK_START
                    | ID_CHK_AUTOSTART
                    | ID_CHK_PERAPP
                    | ID_CHK_VI
                    | ID_CHK_SLEEP
                    | ID_CMB_ENCODING
                    | ID_CMB_METHOD
                    | ID_CMB_SWITCH
                    | ID_CMB_TONE => apply_from_controls(u),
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
                if let Some(message) = settings::take_notification() {
                    show_balloon(u, &message);
                }
                // Tự chuẩn hoá clipboard khi người dùng bật tuỳ chọn.
                let seq = GetClipboardSequenceNumber();
                if u.clip_seq == 0 {
                    u.clip_seq = seq;
                } else if seq != u.clip_seq {
                    u.clip_seq = seq;
                    if settings::get().clipboard_unicode {
                        normalize_clipboard(u.hwnd);
                    }
                }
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

        let sc_cls = shortcut_class_name();
        let sc_wc = WNDCLASSW {
            style: 0x0002 | 0x0001,
            lpfn_wnd_proc: Some(sc_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, 32512u16 as usize as *const u16),
            hbr_background: GetSysColorBrush(COLOR_BTNFACE),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: sc_cls.as_ptr(),
        };
        RegisterClassW(&sc_wc);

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

        let s = settings::get();
        let title = wide(t(
            s.vietnamese_ui,
            "RustKey — Bộ gõ tiếng Việt",
            "RustKey — Vietnamese Input Method",
        ));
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
            sc(90),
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
        if settings::get().show_on_start {
            ShowWindow(hwnd, SW_SHOW);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
