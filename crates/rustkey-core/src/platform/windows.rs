//! Windows: low-level keyboard hook (chặn được phím) + SendInput Unicode + dò game fullscreen.

#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use crate::runtime::{Action, KeyEvent, KeyKind, Runtime, GAME_ACTIVE};

// ─────────────────────────── kiểu Win32 ───────────────────────────

type HHOOK = isize;
type HWND = isize;
type HMODULE = isize;
type HHOOKPROC = Option<unsafe extern "system" fn(i32, usize, isize) -> isize>;

const WH_KEYBOARD_LL: i32 = 13;
const LLKHF_UP: u32 = 0x80;
const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_UNICODE: u32 = 0x0004;
const MAGIC: usize = 0x5649_5445; // "VITE" — đánh dấu phím do chính ta bơm vào

const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_ESCAPE: u16 = 0x1B;
const VK_SPACE: u16 = 0x20;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_CAPITAL: i32 = 0x14;
const VK_LSHIFT: u32 = 0xA0;
const VK_RSHIFT: u32 = 0xA1;
const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LMENU: u32 = 0xA4;
const VK_RMENU: u32 = 0xA5;

#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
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
struct KBDLLHOOKSTRUCT {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KEYBDINPUT {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct HARDWAREINPUT {
    u_msg: u32,
    w_param_l: u16,
    w_param_h: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
union INPUT_UNION {
    ki: KEYBDINPUT,
    mi: MOUSEINPUT,
    hi: HARDWAREINPUT,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct INPUT {
    type_: u32,
    u: INPUT_UNION,
}

#[repr(C)]
struct MONITORINFO {
    cb_size: u32,
    rc_monitor: RECT,
    rc_work: RECT,
    dw_flags: u32,
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(idhook: i32, lpfn: HHOOKPROC, hmod: HMODULE, dwthreadid: u32) -> HHOOK;
    fn CallNextHookEx(hhk: HHOOK, ncode: i32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, wmsgfiltermin: u32, wmsgfiltermax: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn GetKeyState(vk: i32) -> i16;
    fn SendInput(cinputs: u32, pinputs: *const INPUT, cbsize: i32) -> u32;
    fn GetForegroundWindow() -> HWND;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, n: i32) -> i32;
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> isize;
    fn GetMonitorInfoW(hmon: isize, info: *mut MONITORINFO) -> i32;
    fn SetConsoleOutputCP(cp: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HMODULE;
    fn GetCurrentProcessId() -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(process: isize, flags: u32, name: *mut u16, size: *mut u32) -> i32;
    fn CloseHandle(handle: isize) -> i32;
}

/// Đường dẫn đầy đủ của tiến trình đang giữ cửa sổ foreground (nếu lấy được).
pub fn foreground_app() -> Option<String> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle == 0 {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

static RT: Mutex<Option<Runtime>> = Mutex::new(None);

// ─────────────────────────── bảng phím ───────────────────────────

/// VK -> ký tự (bàn phím US). Trả về None nếu không phải phím chữ.
fn vk_to_char(vk: u16, shift: bool) -> Option<char> {
    let c = match vk {
        0x41..=0x5A => ((vk - 0x41) as u8 + b'a') as char,
        0x30..=0x39 => {
            let d = (vk - 0x30) as u8;
            if shift {
                b")!@#$%^&*("[d as usize] as char
            } else {
                (b'0' + d) as char
            }
        }
        0xBA => {
            if shift {
                ':'
            } else {
                ';'
            }
        }
        0xBB => {
            if shift {
                '+'
            } else {
                '='
            }
        }
        0xBC => {
            if shift {
                '<'
            } else {
                ','
            }
        }
        0xBD => {
            if shift {
                '_'
            } else {
                '-'
            }
        }
        0xBE => {
            if shift {
                '>'
            } else {
                '.'
            }
        }
        0xBF => {
            if shift {
                '?'
            } else {
                '/'
            }
        }
        0xC0 => {
            if shift {
                '~'
            } else {
                '`'
            }
        }
        0xDB => {
            if shift {
                '{'
            } else {
                '['
            }
        }
        0xDC => {
            if shift {
                '|'
            } else {
                '\\'
            }
        }
        0xDD => {
            if shift {
                '}'
            } else {
                ']'
            }
        }
        0xDE => {
            if shift {
                '"'
            } else {
                '\''
            }
        }
        _ => return None,
    };
    // Chữ cái: Shift XOR CapsLock
    if vk >= 0x41 && vk <= 0x5A {
        let caps = unsafe { GetKeyState(VK_CAPITAL) & 1 != 0 };
        if shift ^ caps {
            return Some(c.to_ascii_uppercase());
        }
        return Some(c);
    }
    Some(c)
}

fn key_event_from_vk(vk: u16, ctrl: bool, alt: bool, shift: bool) -> KeyEvent {
    let named = |k: KeyKind| KeyEvent::named(k, ctrl, alt, shift);
    match vk {
        VK_BACK => named(KeyKind::Backspace),
        VK_TAB => named(KeyKind::Tab),
        VK_RETURN => named(KeyKind::Enter),
        VK_ESCAPE => named(KeyKind::Escape),
        VK_SPACE => named(KeyKind::Char(' ')),
        _ => match vk_to_char(vk, shift) {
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

// ─────────────────────────── bơm phím ───────────────────────────

fn key_input(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        type_: INPUT_KEYBOARD,
        u: INPUT_UNION {
            ki: KEYBDINPUT {
                w_vk: vk,
                w_scan: scan,
                dw_flags: flags,
                time: 0,
                dw_extra_info: MAGIC,
            },
        },
    }
}

unsafe fn send_backspace(n: usize) {
    for _ in 0..n {
        let mut inputs = [key_input(VK_BACK, 0, 0), key_input(VK_BACK, 0, KEYEVENTF_KEYUP)];
        let sent = SendInput(2, inputs.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32);
        if sent == 0 {
            let err = std::io::Error::last_os_error();
            eprintln!("RustKey: SendInput backspace thất bại: {err}");
            return;
        }
    }
}

unsafe fn send_text(text: &str) {
    for unit in text.encode_utf16() {
        let mut down = [key_input(0, unit, KEYEVENTF_UNICODE)];
        let sent = SendInput(1, down.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32);
        if sent == 0 {
            let err = std::io::Error::last_os_error();
            eprintln!("RustKey: SendInput text (down) thất bại: {err}");
            return;
        }
        let mut up = [key_input(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)];
        let sent = SendInput(1, up.as_mut_ptr(), std::mem::size_of::<INPUT>() as i32);
        if sent == 0 {
            let err = std::io::Error::last_os_error();
            eprintln!("RustKey: SendInput text (up) thất bại: {err}");
            return;
        }
    }
}

unsafe fn do_rewrite(backspaces: usize, text: &str) {
    if backspaces > 0 {
        send_backspace(backspaces);
    }
    if !text.is_empty() {
        send_text(text);
    }
}

// ─────────────────────────── hook ───────────────────────────

unsafe extern "system" fn hook_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    if code < 0 {
        return CallNextHookEx(0, code, wparam, lparam);
    }
    let kb = &*(lparam as *const KBDLLHOOKSTRUCT);

    // Bỏ qua phím do chính ta bơm vào
    if kb.dw_extra_info == MAGIC {
        return CallNextHookEx(0, code, wparam, lparam);
    }

    // Cửa sổ của chính RustKey đang foreground (bảng cài đặt / bảng gõ tắt):
    // gõ chữ thường phải đi thẳng vào control, không bị IME chuyển đổi. Nếu
    // không, chữ trong ô nhập bị sửa và bảng gõ tắt có thể bị treo.
    // Phím chuyển V/E và hotkey vẫn hoạt động bình thường.
    let own_process = {
        let fg = GetForegroundWindow();
        if fg == 0 {
            false
        } else {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            pid == GetCurrentProcessId()
        }
    };

    let is_up = (kb.flags & LLKHF_UP) != 0;
    let is_shift = matches!(kb.vk_code, 0x10 | VK_LSHIFT | VK_RSHIFT);
    let is_ctrl = matches!(kb.vk_code, 0x11 | VK_LCONTROL | VK_RCONTROL);
    let is_alt = matches!(kb.vk_code, 0x12 | VK_LMENU | VK_RMENU);

    if is_shift || is_ctrl || is_alt {
        let ctrl = if is_ctrl { !is_up } else { GetAsyncKeyState(VK_CONTROL) < 0 };
        let alt = if is_alt { !is_up } else { GetAsyncKeyState(VK_MENU) < 0 };
        let shift = if is_shift { !is_up } else { GetAsyncKeyState(VK_SHIFT) < 0 };
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some(rt) = guard.as_mut() {
            rt.on_modifier(ctrl, shift, alt);
        }
        return CallNextHookEx(0, code, wparam, lparam);
    }

    // Bỏ qua phím nhả đối với phím thường
    if is_up {
        return CallNextHookEx(0, code, wparam, lparam);
    }

    let ctrl = GetAsyncKeyState(VK_CONTROL) < 0;
    let alt = GetAsyncKeyState(VK_MENU) < 0;
    let shift = GetAsyncKeyState(VK_SHIFT) < 0;

    // Trong cửa sổ RustKey: chỉ xử lý tổ hợp Ctrl/Alt (phím chuyển, hotkey),
    // còn gõ chữ thường thì để nguyên và xoá bộ đệm IME.
    if own_process && !ctrl && !alt {
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some(rt) = guard.as_mut() {
            rt.reset_session();
        }
        return CallNextHookEx(0, code, wparam, lparam);
    }

    let ev = key_event_from_vk(kb.vk_code as u16, ctrl, alt, shift);

    let action = {
        let mut guard = match RT.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        match guard.as_mut() {
            Some(rt) => rt.on_key(ev),
            None => Action::Pass,
        }
    };

    match action {
        Action::Pass => CallNextHookEx(0, code, wparam, lparam),
        Action::Swallow => 1,
        // Không bơm chữ vào chính cửa sổ RustKey.
        Action::Rewrite { .. } if own_process => CallNextHookEx(0, code, wparam, lparam),
        Action::Rewrite { backspaces, text } => {
            do_rewrite(backspaces, &text);
            1
        }
    }
}

// ─────────────────────────── dò game fullscreen ───────────────────────────

unsafe fn is_fullscreen(hwnd: HWND) -> bool {
    if hwnd == 0 || IsWindowVisible(hwnd) == 0 {
        return false;
    }
    let mut class = [0u16; 128];
    let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    let class_name = String::from_utf16_lossy(&class[..n.max(0) as usize]);
    // Bỏ qua desktop / taskbar / shell
    if matches!(
        class_name.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
    ) {
        return false;
    }

    let mut wr = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if GetWindowRect(hwnd, &mut wr) == 0 {
        return false;
    }
    let mon = MonitorFromWindow(hwnd, 2 /* NEAREST */);
    let mut mi = MONITORINFO {
        cb_size: std::mem::size_of::<MONITORINFO>() as u32,
        rc_monitor: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rc_work: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dw_flags: 0,
    };
    if mon == 0 || GetMonitorInfoW(mon, &mut mi) == 0 {
        return false;
    }
    let m = mi.rc_monitor;
    wr.left <= m.left && wr.top <= m.top && wr.right >= m.right && wr.bottom >= m.bottom
}

fn watcher() {
    loop {
        thread::sleep(Duration::from_millis(1200));
        let fs = unsafe { is_fullscreen(GetForegroundWindow()) };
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

// ─────────────────────────── chạy ───────────────────────────

/// Bản GUI: không in ra console.
static SILENT: AtomicBool = AtomicBool::new(false);

fn install_hook() -> bool {
    unsafe {
        let hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_proc),
            GetModuleHandleW(std::ptr::null()),
            0,
        );
        hook != 0
    }
}

fn pump_messages() {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn set_runtime() {
    let mut guard = match RT.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    *guard = Some(Runtime::new());
}

/// Bản console: cài hook trên luồng hiện tại rồi chạy vòng lặp thông điệp.
pub fn run_console() {
    SILENT.store(false, Ordering::Relaxed);
    unsafe {
        SetConsoleOutputCP(65001);
    }
    set_runtime();
    println!("RustKey 1.1.1 — bộ gõ tiếng Việt");
    println!("{}", Runtime::new().status_line());
    println!("Ctrl+Alt+V bật/tắt · Ctrl+Alt+M Telex/VNI · Ctrl+Alt+G ngủ đông khi chơi game");
    println!("Bản có giao diện: chạy RustKey.exe (icon dưới khay hệ thống).\n");

    thread::spawn(watcher);
    if !install_hook() {
        eprintln!("Không cài được hook bàn phím. Hãy chạy bằng quyền Administrator.");
        return;
    }
    pump_messages();
}

/// Bản GUI: hook cần một luồng có vòng lặp thông điệp riêng, nên chạy ở luồng phụ.
/// Trả về true nếu cài được hook.
pub fn start_backend() -> bool {
    SILENT.store(true, Ordering::Relaxed);
    set_runtime();
    let (tx, rx) = std::sync::mpsc::channel::<bool>();
    thread::spawn(move || {
        let ok = install_hook();
        let _ = tx.send(ok);
        if ok {
            pump_messages();
        }
    });
    let ok = rx.recv_timeout(Duration::from_secs(5)).unwrap_or(false);
    thread::spawn(watcher);
    ok
}

// ─────────────────────────── khởi động cùng Windows ───────────────────────────

type HKEY = isize;
const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as isize;
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: HKEY,
        sub: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        sa: *const u8,
        result: *mut HKEY,
        disposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(hkey: HKEY, sub: *const u16, options: u32, sam: u32, result: *mut HKEY) -> i32;
    fn RegSetValueExW(hkey: HKEY, name: *const u16, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32;
    fn RegDeleteValueW(hkey: HKEY, name: *const u16) -> i32;
    fn RegQueryValueExW(hkey: HKEY, name: *const u16, reserved: *mut u32, ty: *mut u32, data: *mut u8, cb: *mut u32) -> i32;
    fn RegCloseKey(hkey: HKEY) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME: &str = "rustkey";

pub fn autostart_enabled() -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) != 0 {
            return false;
        }
        let name = wide(RUN_NAME);
        let r = RegQueryValueExW(hkey, name.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        RegCloseKey(hkey);
        r == 0
    }
}

pub fn set_autostart(on: bool) -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let mut hkey: HKEY = 0;
        let mut disp: u32 = 0;
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            &mut disp,
        ) != 0
        {
            return false;
        }
        let name = wide(RUN_NAME);
        let ok = if on {
            let exe = std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "rustkey-gui.exe".to_string());
            let cmd = wide(&format!("\"{}\"", exe));
            RegSetValueExW(hkey, name.as_ptr(), 0, REG_SZ, cmd.as_ptr() as *const u8, (cmd.len() * 2) as u32) == 0
        } else {
            RegDeleteValueW(hkey, name.as_ptr()) == 0 || true
        };
        RegCloseKey(hkey);
        ok
    }
}
