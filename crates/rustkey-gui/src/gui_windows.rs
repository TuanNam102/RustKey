//! RustKey GUI — bản Windows: icon dưới khay hệ thống + bảng cài đặt kiểu UniKey 4.6.
//!
//! Toàn bộ dùng Win32 trực tiếp, không thư viện ngoài, không cửa sổ console.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::ffi::c_void;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::Instant;

use rustkey_core::platform;
use rustkey_core::runtime::GAME_ACTIVE;
use rustkey_core::settings::{self, Encoding, Method, Settings, SwitchKey, ToneStyle};

// ─────────────────────────── kiểu Win32 ───────────────────────────

type HWND = isize;
type HICON = isize;
type HFONT = isize;
type HBRUSH = isize;
type HPEN = isize;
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
#[derive(Clone, Copy)]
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

#[repr(C)]
struct DRAWITEMSTRUCT {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: HWND,
    hdc: HDC,
    rc_item: RECT,
    item_data: usize,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    reserved: [u8; 32],
}

// ─────────────────────────── hằng số ───────────────────────────

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_DRAWITEM: u32 = 0x002B;
const WM_SETFONT: u32 = 0x0030;
const WM_SETICON: u32 = 0x0080;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 1;
const WM_SHOW_WINDOW: u32 = WM_APP + 2;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_GROUP: u32 = 0x0002_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;

const BS_PUSHBUTTON: u32 = 0x0000;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_GROUPBOX: u32 = 0x0007;
const BS_AUTORADIOBUTTON: u32 = 0x0009;
const BS_OWNERDRAW: u32 = 0x000B;
const SS_LEFT: u32 = 0x0000;
const SS_NOTIFY: u32 = 0x0100;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;

const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_CHECKED: usize = 1;
const BST_UNCHECKED: usize = 0;

const CBS_DROPDOWNLIST: u32 = 0x0000_0003;
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_RESETCONTENT: u32 = 0x014B;
const CB_SETCURSEL: u32 = 0x014E;

const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_WANTRETURN: u32 = 0x1000;

const WM_GETTEXT: u32 = 0x000D;
const WM_GETTEXTLENGTH: u32 = 0x000E;

const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const MF_CHECKED: u32 = 0x0008;

const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;
const NIF_INFO: u32 = 0x10;
const NIIF_INFO: u32 = 0x01;
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;

const COLOR_BTNFACE: i32 = 15;
const TRANSPARENT: i32 = 1;
const DEFAULT_CHARSET: u32 = 1;
const CLEARTYPE_QUALITY: u32 = 5;
const FW_NORMAL: i32 = 400;
const FW_BOLD: i32 = 700;
const MB_ICONINFORMATION: u32 = 0x0000_0040;
const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;

const ODS_SELECTED: u32 = 0x0001;
const ODS_FOCUS: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_VCENTER: u32 = 0x0004;
const DT_LEFT: u32 = 0x0000;
const DI_NORMAL: u32 = 0x0003;

// Kích thước vùng nội dung (96 DPI, sẽ được scale theo DPI màn hình).
const CLIENT_W: i32 = 516;
const CLIENT_H_EXPANDED: i32 = 492;
const CLIENT_H_COLLAPSED: i32 = 192;

const REPO_URL: &str = "https://github.com/TuanNam102/RustKey";

// Màu thương hiệu (RGB) cho icon khay hệ thống V/E
const BRAND_R: u8 = 0xF2;
const BRAND_G: u8 = 0x50;
const BRAND_B: u8 = 0x2C;
const BRAND2_R: u8 = 0xC8;
const BRAND2_G: u8 = 0x1E;
const BRAND2_B: u8 = 0x3C;

// ID điều khiển — nhóm "Điều khiển"
const ID_CMB_ENCODING: usize = 1001;
const ID_CMB_METHOD: usize = 1002;
const ID_BTN_METHOD_OPTS: usize = 1003;
const ID_RAD_CTRL_SHIFT: usize = 1004;
const ID_RAD_ALT_Z: usize = 1005;

// Nút bên phải nhóm Điều khiển
const ID_BTN_CLOSE: usize = 1006;
const ID_BTN_EXIT: usize = 1007;
const ID_BTN_COLLAPSE: usize = 1008;

// Nhóm "Tùy chọn khác"
const ID_CHK_FREE: usize = 1010;
const ID_CHK_TONE_MODERN: usize = 1011;
const ID_CHK_CLIPBOARD: usize = 1012;
const ID_CHK_SPELL: usize = 1013;
const ID_CHK_AUTOCORRECT: usize = 1014;
const ID_CHK_NOTIFY: usize = 1015;
const ID_CHK_WARN: usize = 1016;

// Nhóm "Tùy chọn gõ tắt"
const ID_CHK_SHORTCUTS: usize = 1020;
const ID_CHK_SHORTCUTS_OFF: usize = 1021;
const ID_BTN_SHORTCUTS: usize = 1022;

// Nhóm "Hệ thống"
const ID_CHK_START: usize = 1030;
const ID_CHK_AUTOSTART: usize = 1031;
const ID_CHK_PERAPP: usize = 1032;
const ID_CHK_VI: usize = 1033;
const ID_CHK_SLEEP: usize = 1034;

// Thanh dưới cùng
const ID_BTN_HELP: usize = 1040;
const ID_BTN_ABOUT: usize = 1041;
const ID_BTN_DEFAULTS: usize = 1042;
const ID_LNK_HOME: usize = 1043;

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

// ─────────────────────────── Win32 FFI ───────────────────────────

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
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
    fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn AdjustWindowRect(rect: *mut RECT, style: u32, menu: i32) -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: i32) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, ms: u32, func: *const c_void) -> usize;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn LoadCursorW(instance: HMODULE, name: *const u16) -> HCURSOR;
    fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, dc: HDC) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn FillRect(dc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
    fn DrawFocusRect(dc: HDC, rect: *const RECT) -> i32;
    fn DrawTextW(dc: HDC, text: *const u16, count: i32, rect: *mut RECT, format: u32) -> i32;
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
    fn DrawIconEx(dc: HDC, x: i32, y: i32, icon: HICON, w: i32, h: i32, step: u32, brush: HBRUSH, flags: u32) -> i32;
    fn DestroyIcon(icon: HICON) -> i32;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
    fn MessageBeep(kind: u32) -> i32;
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
    fn SetTextColor(dc: HDC, color: u32) -> u32;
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
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(style: i32, width: i32, color: u32) -> HPEN;
    fn SelectObject(dc: HDC, obj: isize) -> isize;
    fn RoundRect(dc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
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
    fn ShellExecuteW(hwnd: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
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

// ─────────────────────────── tiện ích ───────────────────────────

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn log_ui(msg: &str) {
    use std::io::Write;
    let dir = settings::config_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ui.log"))
    {
        let _ = writeln!(f, "{msg}");
    }
}

#[derive(Clone, Copy)]
enum GlyphKind {
    CloseCheck,
    ExitDoor,
    ArrowUp,
    ArrowDown,
    BookHelp,
    InfoCircle,
    ResetCycle,
}

struct Ui {
    hwnd: HWND,
    dpi: i32,
    collapsed: bool,

    // Nhóm "Điều khiển"
    grp_control: HWND,
    lbl_encoding: HWND,
    cmb_encoding: HWND,
    lbl_method: HWND,
    cmb_method: HWND,
    _btn_method_opts: HWND,
    lbl_switch: HWND,
    rad_ctrl_shift: HWND,
    rad_alt_z: HWND,

    // Nút bên phải nhóm Điều khiển
    btn_close: HWND,
    btn_exit: HWND,
    btn_collapse: HWND,

    // Nhóm "Tùy chọn khác"
    grp_other: HWND,
    chk_free: HWND,
    chk_tone_modern: HWND,
    chk_clipboard: HWND,
    chk_spell: HWND,
    chk_autocorrect: HWND,
    chk_notify: HWND,
    chk_warn: HWND,

    // Nhóm "Tùy chọn gõ tắt"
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

    // Thanh dưới cùng
    btn_help: HWND,
    btn_about: HWND,
    btn_defaults: HWND,
    lnk_home: HWND,

    // Tài nguyên icon & font
    font: HFONT,
    font_link: HFONT,
    icon_on: HICON,
    icon_off: HICON,
    gly_close: HICON,
    gly_exit: HICON,
    gly_up: HICON,
    gly_down: HICON,
    gly_help: HICON,
    gly_about: HICON,
    gly_reset: HICON,

    current_icon_on: bool,
    tray_added: bool,
    quitting: bool,
    last_tray_click: Option<Instant>,
    clip_seq: u32,
}

static UI: Mutex<Option<Box<Ui>>> = Mutex::new(None);

struct ScDialog {
    hwnd: HWND,
    edit: HWND,
}

static SC: Mutex<Option<ScDialog>> = Mutex::new(None);

std::thread_local! {
    static UI_BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct UiBusyGuard;
impl Drop for UiBusyGuard {
    fn drop(&mut self) {
        UI_BUSY.with(|c| c.set(false));
    }
}

fn with_ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    // Chốt an toàn: không bao giờ khoá `UI` lồng nhau trên cùng thread (điều
    // này sẽ deadlock vì `std::sync::Mutex` không tái nhập). Bình thường các
    // handler nặng đã chạy ngoài khoá, nên nhánh này chỉ là lưới đỡ.
    if UI_BUSY.with(|c| c.replace(true)) {
        log_ui("with_ui: reentrant call skipped");
        return None;
    }
    let _busy = UiBusyGuard;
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

// ─────────────────────────── icon tự vẽ (RGBA → HICON) ───────────────────────────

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

fn render_tray_icon(size: usize, enabled: bool) -> Vec<u8> {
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
                            let d1 = dist_seg(px, py, n * 0.31, n * 0.29, n * 0.50, n * 0.72) - stroke;
                            let d2 = dist_seg(px, py, n * 0.50, n * 0.72, n * 0.69, n * 0.29) - stroke;
                            d1.min(d2)
                        } else {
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

fn render_glyph(size: usize, kind: GlyphKind) -> Vec<u8> {
    let n = size as f32;
    let mut out = vec![0u8; size * size * 4];
    const SS: i32 = 4;
    for y in 0..size {
        for x in 0..size {
            let mut sum_r = 0.0f32;
            let mut sum_g = 0.0f32;
            let mut sum_b = 0.0f32;
            let mut sum_a = 0.0f32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / n;
                    let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / n;
                    let sample: Option<(u8, u8, u8)> = match kind {
                        GlyphKind::CloseCheck => {
                            let d1 = dist_seg(u, v, 0.18, 0.54, 0.40, 0.76);
                            let d2 = dist_seg(u, v, 0.40, 0.76, 0.84, 0.24);
                            if d1.min(d2) <= 0.10 {
                                Some((124, 196, 48))
                            } else {
                                None
                            }
                        }
                        GlyphKind::ExitDoor => {
                            let frame = sd_round_rect(u, v, 0.16, 0.14, 0.62, 0.86, 0.06);
                            let inner = sd_round_rect(u, v, 0.25, 0.23, 0.53, 0.77, 0.03);
                            let arrow = dist_seg(u, v, 0.44, 0.50, 0.86, 0.50)
                                .min(dist_seg(u, v, 0.70, 0.34, 0.86, 0.50))
                                .min(dist_seg(u, v, 0.70, 0.66, 0.86, 0.50));
                            if arrow <= 0.075 || (frame <= 0.0 && inner > 0.0) {
                                Some((208, 60, 60))
                            } else {
                                None
                            }
                        }
                        GlyphKind::ArrowUp => {
                            let stem = (u - 0.50).abs() <= 0.10 && v >= 0.42 && v <= 0.84;
                            let head = v >= 0.16 && v <= 0.48 && (u - 0.50).abs() <= (v - 0.14) * 1.1;
                            if stem || head {
                                Some((38, 152, 224))
                            } else {
                                None
                            }
                        }
                        GlyphKind::ArrowDown => {
                            let stem = (u - 0.50).abs() <= 0.10 && v >= 0.16 && v <= 0.58;
                            let head = v >= 0.52 && v <= 0.84 && (u - 0.50).abs() <= (0.86 - v) * 1.1;
                            if stem || head {
                                Some((38, 152, 224))
                            } else {
                                None
                            }
                        }
                        GlyphKind::BookHelp => {
                            let left = sd_round_rect(u, v, 0.12, 0.22, 0.48, 0.78, 0.05) <= 0.0;
                            let right = sd_round_rect(u, v, 0.52, 0.22, 0.88, 0.78, 0.05) <= 0.0;
                            let spine = (u - 0.50).abs() <= 0.04 && v >= 0.26 && v <= 0.82;
                            if left || right || spine {
                                Some((198, 66, 78))
                            } else {
                                None
                            }
                        }
                        GlyphKind::InfoCircle => {
                            let dx = u - 0.50;
                            let dy = v - 0.50;
                            let dist = (dx * dx + dy * dy).sqrt();
                            if dist <= 0.40 {
                                let dot = (u - 0.50).abs() <= 0.065 && (v - 0.30).abs() <= 0.065;
                                let bar = (u - 0.50).abs() <= 0.065 && v >= 0.44 && v <= 0.74;
                                if dot || bar {
                                    Some((255, 255, 255))
                                } else {
                                    Some((32, 150, 232))
                                }
                            } else {
                                None
                            }
                        }
                        GlyphKind::ResetCycle => {
                            let dx = u - 0.50;
                            let dy = v - 0.50;
                            let dist = (dx * dx + dy * dy).sqrt();
                            let ring = dist >= 0.22 && dist <= 0.38 && !(u > 0.50 && v < 0.44);
                            let head = dist_seg(u, v, 0.50, 0.16, 0.68, 0.30) <= 0.07
                                || dist_seg(u, v, 0.68, 0.30, 0.50, 0.42) <= 0.07;
                            if ring || head {
                                Some((92, 96, 102))
                            } else {
                                None
                            }
                        }
                    };
                    if let Some((r, g, b)) = sample {
                        sum_r += r as f32;
                        sum_g += g as f32;
                        sum_b += b as f32;
                        sum_a += 1.0;
                    }
                }
            }
            let total = (SS * SS) as f32;
            let i = (y * size + x) * 4;
            if sum_a > 0.0 {
                let a = sum_a / total;
                out[i] = (sum_b / sum_a) as u8;
                out[i + 1] = (sum_g / sum_a) as u8;
                out[i + 2] = (sum_r / sum_a) as u8;
                out[i + 3] = (a * 255.0) as u8;
            }
        }
    }
    out
}

unsafe fn pixels_to_hicon(px: i32, pixels: &[u8]) -> HICON {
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

unsafe fn make_tray_icon(px: i32, enabled: bool) -> HICON {
    let pixels = render_tray_icon(px as usize, enabled);
    pixels_to_hicon(px, &pixels)
}

unsafe fn make_glyph_icon(px: i32, kind: GlyphKind) -> HICON {
    let pixels = render_glyph(px as usize, kind);
    pixels_to_hicon(px, &pixels)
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
    let sleeping = s.auto_sleep && GAME_ACTIVE.load(Ordering::Relaxed);
    let d = tray_data(u, &tip_text(&s, sleeping));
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
        SendMessageW(u.hwnd, WM_SETICON, 0, if on { u.icon_on } else { u.icon_off });
    }
    let sleeping = s.auto_sleep && GAME_ACTIVE.load(Ordering::Relaxed);
    let tip = tip_text(&s, sleeping);
    let d = tray_data(u, &tip);
    let d = NOTIFYICONDATAW {
        u_flags: NIF_ICON | NIF_TIP,
        ..d
    };
    Shell_NotifyIconW(NIM_MODIFY, &d);
}

// ─────────────────────────── điều khiển & bố cục ───────────────────────────

unsafe fn make_font(dpi: i32, pt: i32, bold: bool, underline: bool) -> HFONT {
    let height = -(pt * dpi) / 72;
    let face = wide("Segoe UI");
    CreateFontW(
        height,
        0,
        0,
        0,
        if bold { FW_BOLD } else { FW_NORMAL },
        0,
        if underline { 1 } else { 0 },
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
        SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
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

unsafe fn build_ui(hwnd: HWND, dpi: i32) -> Box<Ui> {
    let sc = |v: i32| (v * dpi + 48) / 96;
    let font = make_font(dpi, 9, false, false);
    let font_link = make_font(dpi, 9, false, true);
    let icon_px = sc(32);
    let glyph_px = sc(16);

    let s = settings::get();
    let vi = s.vietnamese_ui;

    let add = |class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, id: usize, f: HFONT| -> HWND {
        unsafe { add_control(hwnd, class, text, style, sc(x), sc(y), sc(w), sc(h), id, f) }
    };

    // ── Nhóm "Điều khiển" ─────────────────────────────────────────────
    let grp_control = add("BUTTON", t(vi, "Điều khiển", "Control"), BS_GROUPBOX, 12, 10, 372, 124, 0, font);
    let lbl_encoding = add("STATIC", t(vi, "Bảng mã:", "Character set:"), SS_LEFT, 24, 34, 86, 18, 0, font);
    let cmb_encoding = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        114,
        30,
        254,
        160,
        ID_CMB_ENCODING,
        font,
    );
    let lbl_method = add("STATIC", t(vi, "Kiểu gõ:", "Input method:"), SS_LEFT, 24, 64, 86, 18, 0, font);
    let cmb_method = add(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
        114,
        60,
        216,
        160,
        ID_CMB_METHOD,
        font,
    );
    let btn_method_opts = add("BUTTON", "...", BS_PUSHBUTTON | WS_TABSTOP, 334, 60, 34, 24, ID_BTN_METHOD_OPTS, font);
    let lbl_switch = add("STATIC", t(vi, "Phím chuyển:", "Switch key:"), SS_LEFT, 24, 96, 86, 18, 0, font);
    let rad_ctrl_shift = add(
        "BUTTON",
        "CTRL + SHIFT",
        BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
        114,
        95,
        120,
        20,
        ID_RAD_CTRL_SHIFT,
        font,
    );
    let rad_alt_z = add(
        "BUTTON",
        "ALT + Z",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        244,
        95,
        104,
        20,
        ID_RAD_ALT_Z,
        font,
    );

    // ── Nút cột phải: Đóng / Kết thúc / Thu nhỏ ────────────────────────
    let btn_close = add("BUTTON", t(vi, "Đóng", "Close"), BS_OWNERDRAW | WS_TABSTOP, 396, 18, 108, 32, ID_BTN_CLOSE, font);
    let btn_exit = add("BUTTON", t(vi, "Kết thúc", "Exit"), BS_OWNERDRAW | WS_TABSTOP, 396, 58, 108, 32, ID_BTN_EXIT, font);
    let btn_collapse = add("BUTTON", t(vi, "Thu nhỏ", "Less"), BS_OWNERDRAW | WS_TABSTOP, 396, 98, 108, 32, ID_BTN_COLLAPSE, font);

    // ── Nhóm "Tùy chọn khác" ──────────────────────────────────────────
    let grp_other = add("BUTTON", t(vi, "Tùy chọn khác", "Other options"), BS_GROUPBOX, 12, 144, 492, 144, 0, font);
    let chk_free = add(
        "BUTTON",
        t(vi, "Cho phép gõ tự do", "Allow free typing"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        168,
        234,
        20,
        ID_CHK_FREE,
        font,
    );
    let chk_tone_modern = add(
        "BUTTON",
        t(vi, "Đặt dấu oà, uý (thay vì òa, úy)", "Modern tone (oà, uý instead of òa, úy)"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        198,
        234,
        20,
        ID_CHK_TONE_MODERN,
        font,
    );
    let chk_clipboard = add(
        "BUTTON",
        t(vi, "Luôn sử dụng clipboard cho unicode", "Always use clipboard for Unicode"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        228,
        234,
        20,
        ID_CHK_CLIPBOARD,
        font,
    );
    let chk_spell = add(
        "BUTTON",
        t(vi, "Bật kiểm tra chính tả", "Enable spell checking"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        264,
        168,
        234,
        20,
        ID_CHK_SPELL,
        font,
    );
    let chk_autocorrect = add(
        "BUTTON",
        t(vi, "Tự động khôi phục phím với từ sai", "Auto-restore keys for wrong words"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        264,
        198,
        234,
        20,
        ID_CHK_AUTOCORRECT,
        font,
    );
    let chk_notify = add(
        "BUTTON",
        t(vi, "Hiện thông báo phản hồi", "Show feedback notifications"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        264,
        228,
        234,
        20,
        ID_CHK_NOTIFY,
        font,
    );
    let chk_warn = add(
        "BUTTON",
        t(vi, "Bật chuông khi chuyển ngôn ngữ", "Beep on language switch"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        264,
        258,
        234,
        20,
        ID_CHK_WARN,
        font,
    );

    // ── Nhóm "Tùy chọn gõ tắt" ────────────────────────────────────────
    let grp_shortcuts = add("BUTTON", t(vi, "Tùy chọn gõ tắt", "Macro options"), BS_GROUPBOX, 12, 296, 248, 142, 0, font);
    let chk_shortcuts = add(
        "BUTTON",
        t(vi, "Cho phép gõ tắt", "Enable macro"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        318,
        228,
        20,
        ID_CHK_SHORTCUTS,
        font,
    );
    let chk_shortcuts_off = add(
        "BUTTON",
        t(vi, "Cho phép gõ tắt cả khi tắt tiếng Việt", "Allow macros when Vietnamese is off"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        24,
        346,
        228,
        20,
        ID_CHK_SHORTCUTS_OFF,
        font,
    );
    let btn_shortcuts = add(
        "BUTTON",
        t(vi, "Bảng gõ tắt...", "Macro table..."),
        BS_PUSHBUTTON | WS_TABSTOP,
        38,
        386,
        196,
        30,
        ID_BTN_SHORTCUTS,
        font,
    );

    // ── Nhóm "Hệ thống" ───────────────────────────────────────────────
    let grp_system = add("BUTTON", t(vi, "Hệ thống", "System"), BS_GROUPBOX, 268, 296, 236, 142, 0, font);
    let chk_start = add(
        "BUTTON",
        t(vi, "Bật hội thoại này khi khởi động", "Show this dialog on startup"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        280,
        316,
        216,
        20,
        ID_CHK_START,
        font,
    );
    let chk_autostart = add(
        "BUTTON",
        t(vi, "Khởi động cùng Windows", "Start with Windows"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        280,
        339,
        216,
        20,
        ID_CHK_AUTOSTART,
        font,
    );
    let chk_perapp = add(
        "BUTTON",
        t(vi, "Bật/Tắt theo từng ứng dụng", "Per-application input state"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        280,
        362,
        216,
        20,
        ID_CHK_PERAPP,
        font,
    );
    let chk_vi = add(
        "BUTTON",
        "Vietnamese interface",
        BS_AUTOCHECKBOX | WS_TABSTOP,
        280,
        385,
        216,
        20,
        ID_CHK_VI,
        font,
    );
    let chk_sleep = add(
        "BUTTON",
        t(vi, "Ngủ đông khi chơi game", "Sleep in fullscreen games"),
        BS_AUTOCHECKBOX | WS_TABSTOP,
        280,
        408,
        216,
        20,
        ID_CHK_SLEEP,
        font,
    );

    // ── Thanh dưới cùng ───────────────────────────────────────────────
    let btn_help = add("BUTTON", t(vi, "Hướng dẫn", "Help"), BS_OWNERDRAW | WS_TABSTOP, 12, 448, 106, 32, ID_BTN_HELP, font);
    let btn_about = add("BUTTON", t(vi, "Thông tin", "About"), BS_OWNERDRAW | WS_TABSTOP, 126, 448, 106, 32, ID_BTN_ABOUT, font);
    let btn_defaults = add("BUTTON", t(vi, "Mặc định", "Default"), BS_OWNERDRAW | WS_TABSTOP, 240, 448, 106, 32, ID_BTN_DEFAULTS, font);
    let lnk_home = add("STATIC", "GitHub · RustKey", SS_LEFT | SS_NOTIFY, 360, 456, 144, 20, ID_LNK_HOME, font_link);

    let icon_on = make_tray_icon(icon_px, true);
    let icon_off = make_tray_icon(icon_px, false);

    let mut ui = Box::new(Ui {
        hwnd,
        dpi,
        collapsed: false,
        grp_control,
        lbl_encoding,
        cmb_encoding,
        lbl_method,
        cmb_method,
        _btn_method_opts: btn_method_opts,
        lbl_switch,
        rad_ctrl_shift,
        rad_alt_z,
        btn_close,
        btn_exit,
        btn_collapse,
        grp_other,
        chk_free,
        chk_tone_modern,
        chk_clipboard,
        chk_spell,
        chk_autocorrect,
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
        btn_help,
        btn_about,
        btn_defaults,
        lnk_home,
        font,
        font_link,
        icon_on,
        icon_off,
        gly_close: make_glyph_icon(glyph_px, GlyphKind::CloseCheck),
        gly_exit: make_glyph_icon(glyph_px, GlyphKind::ExitDoor),
        gly_up: make_glyph_icon(glyph_px, GlyphKind::ArrowUp),
        gly_down: make_glyph_icon(glyph_px, GlyphKind::ArrowDown),
        gly_help: make_glyph_icon(glyph_px, GlyphKind::BookHelp),
        gly_about: make_glyph_icon(glyph_px, GlyphKind::InfoCircle),
        gly_reset: make_glyph_icon(glyph_px, GlyphKind::ResetCycle),
        current_icon_on: s.enabled,
        tray_added: false,
        quitting: false,
        last_tray_click: None,
        clip_seq: GetClipboardSequenceNumber(),
    });

    sync_controls(&mut ui);
    let initial_icon = if s.enabled { icon_on } else { icon_off };
    SendMessageW(hwnd, WM_SETICON, 1, initial_icon);
    SendMessageW(hwnd, WM_SETICON, 0, initial_icon);
    ui
}

/// Ảnh chụp các handle cần cho việc thu nhỏ/mở rộng. Nhờ chụp lại rồi nhả
/// khoá `UI` trước khi gọi Win32, ta tránh được deadlock khi `SetWindowPos`
/// phát sinh `WM_DRAWITEM` đồng bộ (handler đó cũng cần khoá `UI`).
#[derive(Clone, Copy)]
struct CollapseLayout {
    hwnd: HWND,
    dpi: i32,
    collapsed: bool,
    vi: bool,
    btn_collapse: HWND,
    btn_help: HWND,
    btn_about: HWND,
    btn_defaults: HWND,
    lnk_home: HWND,
    sections: [HWND; 18],
}

fn collapse_layout(u: &Ui, collapsed: bool) -> CollapseLayout {
    CollapseLayout {
        hwnd: u.hwnd,
        dpi: u.dpi,
        collapsed,
        vi: settings::get().vietnamese_ui,
        btn_collapse: u.btn_collapse,
        btn_help: u.btn_help,
        btn_about: u.btn_about,
        btn_defaults: u.btn_defaults,
        lnk_home: u.lnk_home,
        sections: [
            u.grp_other,
            u.chk_free,
            u.chk_tone_modern,
            u.chk_clipboard,
            u.chk_spell,
            u.chk_autocorrect,
            u.chk_notify,
            u.chk_warn,
            u.grp_shortcuts,
            u.chk_shortcuts,
            u.chk_shortcuts_off,
            u.btn_shortcuts,
            u.grp_system,
            u.chk_start,
            u.chk_autostart,
            u.chk_perapp,
            u.chk_vi,
            u.chk_sleep,
        ],
    }
}

/// Áp dụng bố cục thu nhỏ/mở rộng. Hàm này KHÔNG được gọi khi đang giữ khoá
/// `UI`: `SetWindowPos`/`ShowWindow` có thể gửi `WM_DRAWITEM`/`WM_CTLCOLOR*`
/// đồng bộ tới cùng window proc, và các handler đó sẽ khoá `UI` lần nữa
/// (cùng thread) → deadlock.
unsafe fn apply_collapse(l: CollapseLayout) {
    let sc = |v: i32| (v * l.dpi + 48) / 96;
    let vis = if l.collapsed { SW_HIDE } else { SW_SHOW };
    for h in l.sections {
        ShowWindow(h, vis);
    }

    let bottom_y = if l.collapsed { 148 } else { 448 };
    SetWindowPos(l.btn_help, 0, sc(12), sc(bottom_y), sc(106), sc(32), SWP_NOZORDER);
    SetWindowPos(l.btn_about, 0, sc(126), sc(bottom_y), sc(106), sc(32), SWP_NOZORDER);
    SetWindowPos(l.btn_defaults, 0, sc(240), sc(bottom_y), sc(106), sc(32), SWP_NOZORDER);
    SetWindowPos(l.lnk_home, 0, sc(360), sc(bottom_y + 8), sc(144), sc(20), SWP_NOZORDER);

    set_text(
        l.btn_collapse,
        if l.collapsed {
            t(l.vi, "Mở rộng", "More")
        } else {
            t(l.vi, "Thu nhỏ", "Less")
        },
    );
    InvalidateRect(l.btn_collapse, std::ptr::null(), 1);

    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let client_h = if l.collapsed { CLIENT_H_COLLAPSED } else { CLIENT_H_EXPANDED };
    let mut wr = RECT {
        left: 0,
        top: 0,
        right: sc(CLIENT_W),
        bottom: sc(client_h),
    };
    AdjustWindowRect(&mut wr, style, 0);
    SetWindowPos(
        l.hwnd,
        0,
        0,
        0,
        wr.right - wr.left,
        wr.bottom - wr.top,
        SWP_NOMOVE | SWP_NOZORDER,
    );
}

/// Đổi trạng thái thu nhỏ/mở rộng an toàn: cập nhật cờ + chụp handle khi đang
/// giữ khoá UI, rồi nhả khoá và mới thực hiện thay đổi cửa sổ.
unsafe fn toggle_collapsed() {
    let layout = with_ui(|u| {
        u.collapsed = !u.collapsed;
        collapse_layout(u, u.collapsed)
    });
    if let Some(l) = layout {
        apply_collapse(l);
    }
}

unsafe fn update_dependent(u: &Ui, s: Settings) {
    EnableWindow(u.chk_shortcuts_off, if s.shortcuts_enabled { 1 } else { 0 });
}

unsafe fn sync_controls(u: &mut Ui) {
    let s = settings::get();
    let vi = s.vietnamese_ui;

    let title = format!(
        "RustKey 1.1.2 [{}]{}",
        if s.enabled { "V" } else { "E" },
        if s.enabled {
            ""
        } else {
            t(vi, " — tiếng Anh", " — English")
        }
    );
    set_text(u.hwnd, &title);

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

    let is_alt_z = s.switch_key == SwitchKey::AltZ;
    set_check(u.rad_ctrl_shift, !is_alt_z);
    set_check(u.rad_alt_z, is_alt_z);

    set_check(u.chk_free, s.free_typing);
    set_check(u.chk_tone_modern, s.tone_style == ToneStyle::Modern);
    set_check(u.chk_clipboard, s.clipboard_unicode);
    set_check(u.chk_spell, s.spell_check);
    set_check(u.chk_autocorrect, s.auto_correct);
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
    set_text(u.grp_control, t(vi, "Điều khiển", "Control"));
    set_text(u.lbl_encoding, t(vi, "Bảng mã:", "Character set:"));
    set_text(u.lbl_method, t(vi, "Kiểu gõ:", "Input method:"));
    set_text(u.lbl_switch, t(vi, "Phím chuyển:", "Switch key:"));

    set_text(u.btn_close, t(vi, "Đóng", "Close"));
    set_text(u.btn_exit, t(vi, "Kết thúc", "Exit"));
    set_text(
        u.btn_collapse,
        if u.collapsed {
            t(vi, "Mở rộng", "More")
        } else {
            t(vi, "Thu nhỏ", "Less")
        },
    );

    set_text(u.grp_other, t(vi, "Tùy chọn khác", "Other options"));
    set_text(u.chk_free, t(vi, "Cho phép gõ tự do", "Allow free typing"));
    set_text(
        u.chk_tone_modern,
        t(vi, "Đặt dấu oà, uý (thay vì òa, úy)", "Modern tone (oà, uý instead of òa, úy)"),
    );
    set_text(
        u.chk_clipboard,
        t(vi, "Luôn sử dụng clipboard cho unicode", "Always use clipboard for Unicode"),
    );
    set_text(u.chk_spell, t(vi, "Bật kiểm tra chính tả", "Enable spell checking"));
    set_text(
        u.chk_autocorrect,
        t(vi, "Tự động khôi phục phím với từ sai", "Auto-restore keys for wrong words"),
    );
    set_text(u.chk_notify, t(vi, "Hiện thông báo phản hồi", "Show feedback notifications"));
    set_text(u.chk_warn, t(vi, "Bật chuông khi chuyển ngôn ngữ", "Beep on language switch"));

    set_text(u.grp_shortcuts, t(vi, "Tùy chọn gõ tắt", "Macro options"));
    set_text(u.chk_shortcuts, t(vi, "Cho phép gõ tắt", "Enable macro"));
    set_text(
        u.chk_shortcuts_off,
        t(vi, "Cho phép gõ tắt cả khi tắt tiếng Việt", "Allow macros when Vietnamese is off"),
    );
    set_text(u.btn_shortcuts, t(vi, "Bảng gõ tắt...", "Macro table..."));

    set_text(u.grp_system, t(vi, "Hệ thống", "System"));
    set_text(u.chk_start, t(vi, "Bật hội thoại này khi khởi động", "Show this dialog on startup"));
    set_text(u.chk_autostart, t(vi, "Khởi động cùng Windows", "Start with Windows"));
    set_text(u.chk_perapp, t(vi, "Bật/Tắt theo từng ứng dụng", "Per-application input state"));
    set_text(u.chk_sleep, t(vi, "Ngủ đông khi chơi game", "Sleep in fullscreen games"));

    set_text(u.btn_help, t(vi, "Hướng dẫn", "Help"));
    set_text(u.btn_about, t(vi, "Thông tin", "About"));
    set_text(u.btn_defaults, t(vi, "Mặc định", "Default"));

    sync_controls(u);
    for b in [u.btn_close, u.btn_exit, u.btn_collapse, u.btn_help, u.btn_about, u.btn_defaults] {
        InvalidateRect(b, std::ptr::null(), 1);
    }
}

unsafe fn apply_from_controls(u: &mut Ui) {
    let old = settings::get();
    let mut s = old;

    s.encoding = *Encoding::all()
        .get(combo_idx(u.cmb_encoding))
        .unwrap_or(&Encoding::Unicode);
    s.method = if combo_idx(u.cmb_method) == 1 {
        Method::Vni
    } else {
        Method::Telex
    };
    s.switch_key = if is_checked(u.rad_alt_z) {
        SwitchKey::AltZ
    } else {
        SwitchKey::CtrlShift
    };

    s.free_typing = is_checked(u.chk_free);
    s.tone_style = if is_checked(u.chk_tone_modern) {
        ToneStyle::Modern
    } else {
        ToneStyle::Traditional
    };
    s.clipboard_unicode = is_checked(u.chk_clipboard);
    s.spell_check = is_checked(u.chk_spell);
    s.auto_correct = is_checked(u.chk_autocorrect);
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
            "RustKey — hướng dẫn nhanh\r\n\r\n\
             • Bật/tắt tiếng Việt: {}\r\n\
             • Đổi Telex/VNI: Ctrl+Alt+M\r\n\
             • Ngủ đông khi chơi game: Ctrl+Alt+G\r\n\
             • Mở bảng điều khiển: Ctrl+Alt+S\r\n\
             • Nháy chuột trái vào biểu tượng khay: chuyển V/E; chuột phải để mở menu.\r\n\r\n\
             Bảng mã:\r\n\
             • Unicode — dùng cho hầu hết ứng dụng hiện đại.\r\n\
             • Unicode tổ hợp — cho phần mềm cũ cần dấu rời.\r\n\
             • VIQR — dạng gõ ASCII.\r\n\r\n\
             Gõ tắt: bật “Cho phép gõ tắt”, mở “Bảng gõ tắt...”, mỗi dòng nhập:\r\n\
             \x20   tắt=nội dung (ví dụ: vn=Việt Nam)",
            s.switch_key.name()
        )
    } else {
        format!(
            "RustKey — quick help\r\n\r\n\
             • Toggle Vietnamese: {}\r\n\
             • Switch Telex/VNI: Ctrl+Alt+M\r\n\
             • Toggle game sleep: Ctrl+Alt+G\r\n\
             • Open settings: Ctrl+Alt+S\r\n\
             • Left-click the tray icon to switch V/E; right-click for the menu.\r\n\r\n\
             Encodings:\r\n\
             • Unicode — for modern applications.\r\n\
             • Unicode Compound — for legacy software.\r\n\
             • VIQR — plain ASCII input.\r\n\r\n\
             Macros: enable “Enable macro”, open “Macro table...”, one per line:\r\n\
             \x20   key=text (e.g. vn=Viet Nam)",
            s.switch_key.name()
        )
    };
    MessageBoxW(
        hwnd,
        wide(&text).as_ptr(),
        wide(t(vi, "Hướng dẫn RustKey", "RustKey Help")).as_ptr(),
        MB_ICONINFORMATION,
    );
}

unsafe fn show_about(hwnd: HWND) {
    let s = settings::get();
    let vi = s.vietnamese_ui;
    let text = if vi {
        format!(
            "RustKey 1.1.2\r\n\
             Bộ gõ tiếng Việt mã nguồn mở viết bằng Rust.\r\n\r\n\
             • Engine Telex/VNI dùng chung vncore.\r\n\
             • Giao diện native Win32, không phụ thuộc thư viện ngoài.\r\n\
             • Cấu hình: {}\r\n\
             • Trang chủ: {}",
            settings::config_path().display(),
            REPO_URL
        )
    } else {
        format!(
            "RustKey 1.1.2\r\n\
             Open-source Vietnamese input method written in Rust.\r\n\r\n\
             • Shared Telex/VNI engine (vncore).\r\n\
             • Native Win32 interface with zero external UI dependencies.\r\n\
             • Config: {}\r\n\
             • Homepage: {}",
            settings::config_path().display(),
            REPO_URL
        )
    };
    MessageBoxW(
        hwnd,
        wide(&text).as_ptr(),
        wide(t(vi, "Thông tin RustKey", "About RustKey")).as_ptr(),
        MB_ICONINFORMATION,
    );
}

// ─────────────────────────── vẽ nút có icon ───────────────────────────

unsafe fn draw_icon_button(u: &Ui, dis: &DRAWITEMSTRUCT) {
    let dc = dis.hdc;
    let rc = dis.rc_item;
    let pressed = (dis.item_state & ODS_SELECTED) != 0;
    let focused = (dis.item_state & ODS_FOCUS) != 0;

    let bg_color: u32 = if pressed { 0x00E4_E4E4 } else { 0x00FA_FAFA };
    let border_color: u32 = if focused { 0x00D7_7800 } else { 0x00C8_C8C8 };
    let bg_brush = CreateSolidBrush(bg_color);
    let pen = CreatePen(0, 1, border_color);

    let parent_brush = GetSysColorBrush(COLOR_BTNFACE);
    FillRect(dc, &rc, parent_brush);

    let old_brush = SelectObject(dc, bg_brush);
    let old_pen = SelectObject(dc, pen);
    let r_rad = (6 * u.dpi + 48) / 96;
    RoundRect(dc, rc.left, rc.top, rc.right, rc.bottom, r_rad, r_rad);
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    DeleteObject(bg_brush);
    DeleteObject(pen);

    let icon = match dis.ctl_id as usize {
        ID_BTN_CLOSE => u.gly_close,
        ID_BTN_EXIT => u.gly_exit,
        ID_BTN_COLLAPSE => {
            if u.collapsed {
                u.gly_down
            } else {
                u.gly_up
            }
        }
        ID_BTN_HELP => u.gly_help,
        ID_BTN_ABOUT => u.gly_about,
        ID_BTN_DEFAULTS => u.gly_reset,
        _ => 0,
    };

    let sc = |v: i32| (v * u.dpi + 48) / 96;
    let icon_sz = sc(16);
    let pad_x = sc(10);
    let off = if pressed { 1 } else { 0 };
    if icon != 0 {
        let iy = rc.top + ((rc.bottom - rc.top) - icon_sz) / 2 + off;
        DrawIconEx(dc, rc.left + pad_x + off, iy, icon, icon_sz, icon_sz, 0, 0, DI_NORMAL);
    }

    let len = GetWindowTextLengthW(dis.hwnd_item).max(0) as usize;
    let mut buf = vec![0u16; len + 1];
    let got = GetWindowTextW(dis.hwnd_item, buf.as_mut_ptr(), (len + 1) as i32);
    let mut tr = RECT {
        left: rc.left + pad_x + icon_sz + sc(8) + off,
        top: rc.top + off,
        right: rc.right - sc(6),
        bottom: rc.bottom + off,
    };
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, 0x001E_1E1E);
    let old_font = SelectObject(dc, u.font);
    DrawTextW(dc, buf.as_ptr(), got, &mut tr, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
    SelectObject(dc, old_font);

    if focused {
        let fr = RECT {
            left: rc.left + 3,
            top: rc.top + 3,
            right: rc.right - 3,
            bottom: rc.bottom - 3,
        };
        DrawFocusRect(dc, &fr);
    }
}

// ─────────────────────────── bảng gõ tắt ───────────────────────────

unsafe fn shortcut_class_name() -> Vec<u16> {
    wide("RustKeyShortcutsWindow")
}

unsafe fn open_shortcuts_dialog(parent: HWND) {
    log_ui("shortcuts: open");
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
    let title = wide(t(vi, "Bảng gõ tắt — RustKey", "Macro table — RustKey"));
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

    let font = make_font(dpi, 9, false, false);
    let font_bold = make_font(dpi, 9, true, false);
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
        WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_AUTOHSCROLL | ES_WANTRETURN | WS_TABSTOP,
        sc(12),
        sc(48),
        sc(436),
        sc(240),
        ID_EDIT_SHORTCUTS,
        font,
    );
    add_control(hwnd, "BUTTON", t(vi, "Lưu", "Save"), BS_PUSHBUTTON | WS_TABSTOP, sc(12), sc(300), sc(100), sc(28), ID_BTN_SAVE_SC, font_bold);
    add_control(hwnd, "BUTTON", t(vi, "Huỷ", "Cancel"), BS_PUSHBUTTON | WS_TABSTOP, sc(124), sc(300), sc(100), sc(28), ID_BTN_CANCEL_SC, font);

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
    log_ui("shortcuts: shown");
    let _ = parent;
}

unsafe fn save_shortcuts_dialog(hwnd: HWND, edit: HWND) {
    log_ui("shortcuts: save");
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
    log_ui("shortcuts: saved");
    DestroyWindow(hwnd);
}

unsafe extern "system" fn sc_wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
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
                    log_ui("shortcuts: cancel");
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
    let normalized = settings::normalize_unicode(&text);
    if normalized == text {
        return true;
    }
    write_clipboard(hwnd, &normalized)
}

unsafe fn show_balloon(u: &mut Ui, msg: &str) {
    if !u.tray_added {
        return;
    }
    let s = settings::get();
    let sleeping = s.auto_sleep && GAME_ACTIVE.load(Ordering::Relaxed);
    let mut d = tray_data(u, &tip_text(&s, sleeping));
    d.u_flags = NIF_INFO;
    d.dw_info_flags = NIIF_INFO;
    let title = wide("RustKey");
    let n = title.len().saturating_sub(1).min(d.sz_info_title.len());
    d.sz_info_title[..n].copy_from_slice(&title[..n]);
    let info: Vec<u16> = msg.encode_utf16().take(d.sz_info.len().saturating_sub(1)).collect();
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

/// Nháy chuột trái vào biểu tượng khay: chuyển ngay V ↔ E.
unsafe fn tray_toggle_language(u: &mut Ui) {
    let now = Instant::now();
    if let Some(prev) = u.last_tray_click {
        if now.duration_since(prev).as_millis() < 400 {
            u.last_tray_click = Some(now);
            return;
        }
    }
    u.last_tray_click = Some(now);

    let s = settings::update_and_save(|s| s.enabled = !s.enabled);
    let vi = s.vietnamese_ui;
    let msg = if s.enabled {
        t(vi, "Bật bộ gõ tiếng Việt [V]", "Vietnamese input on [V]")
    } else {
        t(vi, "Tắt bộ gõ tiếng Việt [E] — gõ tiếng Anh", "Vietnamese input off [E] — English typing")
    };
    if s.warn_switch {
        MessageBeep(0xFFFF_FFFF);
    }
    if s.notify {
        settings::notify(msg);
    }
    sync_controls(u);
}

// ─────────────────────────── menu khay ───────────────────────────

unsafe fn show_tray_menu(hwnd: HWND) {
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
            if s.enabled {
                t(vi, "Bật bộ gõ tiếng Việt [V]", "Vietnamese input on [V]")
            } else {
                t(vi, "Tắt — gõ tiếng Anh [E]", "Off — English typing [E]")
            },
            s.switch_key.name()
        ))
        .as_ptr(),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(menu, MF_STRING | chk(s.method == Method::Telex), CMD_TELEX, wide("Telex").as_ptr());
    AppendMenuW(menu, MF_STRING | chk(s.method == Method::Vni), CMD_VNI, wide("VNI").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(
        menu,
        MF_STRING | chk(s.auto_sleep),
        CMD_SLEEP,
        wide(t(vi, "Ngủ đông khi chơi game", "Sleep in fullscreen games")).as_ptr(),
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
        wide(t(vi, "Chuẩn hoá Clipboard → Unicode", "Normalize clipboard → Unicode")).as_ptr(),
    );
    AppendMenuW(menu, MF_STRING, CMD_OPEN, wide(t(vi, "Cài đặt…", "Settings…")).as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_QUIT, wide(t(vi, "Kết thúc", "Exit")).as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, std::ptr::null());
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
            let ok = normalize_clipboard(hwnd);
            let msg = if ok {
                t(vi, "Đã chuẩn hoá Clipboard sang Unicode", "Clipboard normalized to Unicode").to_string()
            } else {
                t(vi, "Không đọc được Clipboard", "Could not read the clipboard").to_string()
            };
            settings::notify(msg);
        }
        CMD_OPEN => {
            with_ui(|u| show_window(u));
        }
        CMD_QUIT => {
            with_ui(|u| u.quitting = true);
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        _ => {}
    }
}

// ─────────────────────────── window proc ───────────────────────────

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, GetSysColorBrush(COLOR_BTNFACE));
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wp as HDC;
            let ctrl = lp as HWND;
            SetBkMode(hdc, TRANSPARENT);
            let is_link = with_ui(|u| ctrl == u.lnk_home).unwrap_or(false);
            if is_link {
                SetTextColor(hdc, 0x00CC_6600); // RGB(0, 102, 204)
            } else {
                SetTextColor(hdc, 0x001E_1E1E);
            }
            GetSysColorBrush(COLOR_BTNFACE) as isize
        }
        WM_SETCURSOR => {
            let ctrl = wp as HWND;
            let is_link = with_ui(|u| ctrl == u.lnk_home).unwrap_or(false);
            if is_link {
                SetCursor(LoadCursorW(0, 32649u16 as usize as *const u16)); // IDC_HAND
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_DRAWITEM => {
            if lp != 0 {
                let dis = &*(lp as *const DRAWITEMSTRUCT);
                with_ui(|u| unsafe { draw_icon_button(u, dis) });
                return 1;
            }
            0
        }
        WM_COMMAND => {
            let id = wp & 0xFFFF;
            log_ui(&format!("WM_COMMAND id={id}"));
            // Các lệnh mở hộp thoại/menu hoặc ShellExecute được xử lý ngoài
            // khoá UI: chúng có thể chạy vòng lặp message lồng nhau, và nếu
            // giữ khoá UI ở đây thì WM_TIMER sẽ tự khoá chính nó (treo app).
            match id {
                ID_BTN_HELP => {
                    unsafe { show_help(hwnd) };
                    return 0;
                }
                ID_BTN_ABOUT => {
                    unsafe { show_about(hwnd) };
                    return 0;
                }
                ID_BTN_SHORTCUTS => {
                    unsafe { open_shortcuts_dialog(hwnd) };
                    return 0;
                }
                ID_BTN_COLLAPSE => {
                    // Resize/ShowWindow phát sinh WM_DRAWITEM đồng bộ; phải
                    // chạy ngoài khoá UI để tránh tự deadlock.
                    unsafe { toggle_collapsed() };
                    return 0;
                }
                ID_LNK_HOME => {
                    unsafe {
                        ShellExecuteW(
                            hwnd,
                            wide("open").as_ptr(),
                            wide(REPO_URL).as_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            SW_SHOW,
                        );
                    }
                    return 0;
                }
                _ => {}
            }
            with_ui(|u| unsafe {
                match id {
                    ID_BTN_DEFAULTS => reset_defaults(u),
                    ID_BTN_METHOD_OPTS => {
                        let s = settings::update_and_save(|s| s.method = s.method.next());
                        sync_controls(u);
                        if s.notify {
                            show_balloon(u, &format!("Kiểu gõ: {}", s.method.name()));
                        }
                    }
                    ID_BTN_CLOSE => hide_window(u),
                    ID_BTN_EXIT => {
                        u.quitting = true;
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    }
                    ID_RAD_CTRL_SHIFT
                    | ID_RAD_ALT_Z
                    | ID_CHK_FREE
                    | ID_CHK_TONE_MODERN
                    | ID_CHK_CLIPBOARD
                    | ID_CHK_SPELL
                    | ID_CHK_AUTOCORRECT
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
                    | ID_CMB_METHOD => apply_from_controls(u),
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
                    if settings::get().warn_switch {
                        MessageBeep(0xFFFF_FFFF);
                    }
                    if settings::get().notify {
                        show_balloon(u, &message);
                    }
                }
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
            const WM_RBUTTONUP: usize = 0x0205;
            match event {
                WM_LBUTTONUP => {
                    with_ui(|u| unsafe { tray_toggle_language(u) });
                }
                WM_RBUTTONUP => {
                    // Menu khay chạy vòng lặp message lồng nhau: không giữ khoá UI.
                    let hwnd = with_ui(|u| u.hwnd);
                    if let Some(hwnd) = hwnd {
                        show_tray_menu(hwnd);
                        with_ui(|u| unsafe { sync_controls(u) });
                    }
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
                for ic in [
                    u.icon_on,
                    u.icon_off,
                    u.gly_close,
                    u.gly_exit,
                    u.gly_up,
                    u.gly_down,
                    u.gly_help,
                    u.gly_about,
                    u.gly_reset,
                ] {
                    if ic != 0 {
                        DestroyIcon(ic);
                    }
                }
                if u.font != 0 {
                    DeleteObject(u.font);
                }
                if u.font_link != 0 {
                    DeleteObject(u.font_link);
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

        let _ = std::fs::remove_file(settings::config_dir().join("ui.log"));
        log_ui(&format!("start pid={}", std::process::id()));

        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = class_name();
        let wc = WNDCLASSW {
            style: 0x0002 | 0x0001,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, 32512u16 as usize as *const u16),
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

        let mut wr = RECT {
            left: 0,
            top: 0,
            right: sc(CLIENT_W),
            bottom: sc(CLIENT_H_EXPANDED),
        };
        AdjustWindowRect(&mut wr, style, 0);
        let win_w = wr.right - wr.left;
        let win_h = wr.bottom - wr.top;

        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            cls.as_ptr(),
            wide("RustKey 1.1.2").as_ptr(),
            style,
            {
                let dc = GetDC(0);
                let sw = GetDeviceCaps(dc, 8);
                ReleaseDC(0, dc);
                ((sw - win_w) / 2).max(0)
            },
            sc(70),
            win_w,
            win_h,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            MessageBoxW(0, wide("Không tạo được cửa sổ.").as_ptr(), wide("RustKey").as_ptr(), 0x10);
            return;
        }

        let ui = build_ui(hwnd, dpi);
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
