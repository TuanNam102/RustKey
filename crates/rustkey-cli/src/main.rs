//! RustKey-cli — gõ phím thô ở stdin, nhận chữ Việt ở stdout.
//!
//!   echo "tieengs vieejt" | RustKey-cli
//!   RustKey-cli --method vni --text "vie6t5"
//!   RustKey-cli --demo

use std::io::{self, Read, Write};
use vncore::{simulate, transform, Method};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut method = Method::Telex;
    let mut text: Option<String> = None;
    let mut demo = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--method" | "-m" => {
                if let Some(v) = args.get(i + 1) {
                    method = Method::from_name(v);
                    i += 1;
                }
            }
            "--text" | "-t" => {
                if let Some(v) = args.get(i + 1) {
                    text = Some(v.clone());
                    i += 1;
                }
            }
            "--demo" => demo = true,
            "--help" | "-h" => {
                print_help();
                return;
            }
            other => {
                if !other.starts_with('-') && text.is_none() {
                    text = Some(other.to_string());
                }
            }
        }
        i += 1;
    }

    if demo {
        run_demo();
        return;
    }

    match text {
        Some(t) => println!("{}", transform(&t, method)),
        None => {
            let mut buf = String::new();
            if io::stdin().read_to_string(&mut buf).is_err() {
                std::process::exit(1);
            }
            let out = convert_text(&buf, method);
            let stdout = io::stdout();
            let mut lock = stdout.lock();
            let _ = lock.write_all(out.as_bytes());
        }
    }
}

/// Chuyển cả đoạn văn: mỗi từ được xử lý riêng, giữ nguyên dấu câu / khoảng trắng.
pub fn convert_text(input: &str, method: Method) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    let mut word = String::new();
    let mut word_out = String::new();
    let mut session = vncore::Session::new(method);

    for c in input.chars() {
        if c.is_ascii_alphanumeric() {
            if word.is_empty() {
                session = vncore::Session::new(method);
            }
            word.push(c);
            match session.on_char(c) {
                vncore::Step::Pass => word_out.push(c),
                vncore::Step::Rewrite { backspaces, text } => {
                    for _ in 0..backspaces {
                        word_out.pop();
                    }
                    word_out.push_str(&text);
                }
            }
        } else {
            out.push_str(&word_out);
            word.clear();
            word_out.clear();
            out.push(c);
        }
    }
    out.push_str(&word_out);
    out
}

fn print_help() {
    println!("RustKey-cli — engine gõ tiếng Việt (Telex + VNI)\n");
    println!("Cách dùng:");
    println!("  RustKey-cli [--method telex|vni] [--text \"chuoi phim\"]");
    println!("  ... | RustKey-cli --method vni");
    println!("  RustKey-cli --demo        # chạy bảng kiểm tra");
}

fn run_demo() {
    let cases = [
        ("tieengs", "tiếng"),
        ("vieejt", "việt"),
        ("dduwowngf", "đường"),
        ("nguyeenx", "nguyễn"),
        ("hoaf", "hòa"),
        ("hoanf", "hoàn"),
        ("thuys", "thúy"),
        ("ddi", "đi"),
        ("tooi", "tôi"),
        ("chaof", "chào"),
        ("Tieengs", "Tiếng"),
        ("ass", "as"),
    ];
    let mut ok = 0;
    println!("== TELEX ==");
    for (k, want) in cases {
        let got = simulate(k, Method::Telex);
        let pass = got == want;
        if pass {
            ok += 1;
        }
        println!(
            "  {:>10} -> {:<10} {}",
            k,
            got,
            if pass { "OK" } else { "SAI" }
        );
    }
    let vni_cases = [
        ("vie6t5", "việt"),
        ("tie6ng1", "tiếng"),
        ("d9u7o7ng2", "đường"),
        ("ngu7o72i", "người"),
        ("to6i", "tôi"),
    ];
    println!("== VNI ==");
    for (k, want) in vni_cases {
        let got = simulate(k, Method::Vni);
        let pass = got == want;
        if pass {
            ok += 1;
        }
        println!(
            "  {:>10} -> {:<10} {}",
            k,
            got,
            if pass { "OK" } else { "SAI" }
        );
    }
    let total = cases.len() + vni_cases.len();
    println!("\n{}/{} đúng", ok, total);
}
