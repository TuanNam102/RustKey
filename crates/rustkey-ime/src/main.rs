//! RustKey — bản console (dùng cho máy không cần giao diện, SSH, hoặc test nhanh).
//! Bản có giao diện nằm ở crate `rustkey-gui`.

use rustkey_core::platform;
use rustkey_core::settings::{self, Method};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut load_saved = true;
    let mut method: Option<Method> = None;
    let mut auto_sleep: Option<bool> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--method" | "-m" => {
                if let Some(v) = args.get(i + 1) {
                    method = Some(Method::from_name(v));
                    i += 1;
                }
            }
            "--telex" => method = Some(Method::Telex),
            "--vni" => method = Some(Method::Vni),
            "--no-auto-sleep" => auto_sleep = Some(false),
            "--no-config" => load_saved = false,
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--version" | "-V" => {
                println!("RustKey 1.1.0 (engine vncore {})", env!("CARGO_PKG_VERSION"));
                return;
            }
            _ => {}
        }
        i += 1;
    }

    let mut s = if load_saved {
        settings::Settings::load_into_global()
    } else {
        settings::get()
    };
    if let Some(m) = method {
        s.method = m;
    }
    if let Some(a) = auto_sleep {
        s.auto_sleep = a;
    }
    settings::set(s);

    platform::run_console();
}

fn print_help() {
    println!("RustKey — bộ gõ tiếng Việt, bản console (Telex + VNI)\n");
    println!("Cách dùng:");
    println!("  rustkey-console                  # dùng cấu hình đã lưu");
    println!("  rustkey-console --method vni     # ép kiểu gõ VNI");
    println!("  rustkey-console --no-auto-sleep  # không tự ngủ đông khi chơi game");
    println!("  rustkey-console --no-config      # bỏ qua config.ini\n");
    println!("Bản có giao diện (icon khay + bảng cài đặt): chạy `rustkey`");
    println!("\nPhím tắt:");
    println!("  Ctrl + Alt + V   bật / tắt bộ gõ");
    println!("  Ctrl + Alt + M   đổi Telex <-> VNI");
    println!("  Ctrl + Alt + G   bật / tắt tự ngủ đông khi chơi game");
    println!("  Ctrl + Alt + S   mở bảng cài đặt (bản GUI)");
}
