use vncore::{simulate, transform, Method, Session, Step};

fn telex(s: &str) -> String {
    transform(s, Method::Telex)
}
fn vni(s: &str) -> String {
    transform(s, Method::Vni)
}

#[test]
fn telex_co_ban() {
    assert_eq!(telex("tieengs"), "tiếng");
    assert_eq!(telex("vieejt"), "việt");
    assert_eq!(telex("ddi"), "đi");
    assert_eq!(telex("tooi"), "tôi");
    assert_eq!(telex("chaof"), "chào");
    assert_eq!(telex("ddaay"), "đây");
    assert_eq!(telex("nguowif"), "người");
    assert_eq!(telex("ddwowngf"), "đường");
    assert_eq!(telex("muoons"), "muốn");
    assert_eq!(telex("bawn"), "băn");
}

#[test]
fn telex_dau_thanh() {
    assert_eq!(telex("as"), "á");
    assert_eq!(telex("af"), "à");
    assert_eq!(telex("ar"), "ả");
    assert_eq!(telex("ax"), "ã");
    assert_eq!(telex("aj"), "ạ");
    assert_eq!(telex("az"), "a");
}

#[test]
fn telex_vi_tri_dau() {
    // không có phụ âm cuối -> dấu trên nguyên âm đầu (kiểu mới)
    assert_eq!(telex("hoaf"), "hòa");
    assert_eq!(telex("khoer"), "khỏe");
    assert_eq!(telex("thuys"), "thúy");
    assert_eq!(telex("tuis"), "túi");
    // có phụ âm cuối -> dấu trên nguyên âm sau
    assert_eq!(telex("hoanf"), "hoàn");
    assert_eq!(telex("toans"), "toán");
    // nguyên âm có dấu phụ được ưu tiên
    assert_eq!(telex("nguyeenx"), "nguyễn");
    assert_eq!(telex("quyeets"), "quyết");
    assert_eq!(telex("gias"), "giá");
    assert_eq!(telex("quoocs"), "quốc");
    // 3 nguyên âm -> giữa
    assert_eq!(telex("khoais"), "khoái");
}

#[test]
fn telex_chu_hoa() {
    assert_eq!(telex("Tieengs"), "Tiếng");
    assert_eq!(telex("DDaay"), "Đây");
    assert_eq!(telex("Hoaf"), "Hòa");
}

#[test]
fn telex_huy_dau() {
    // gõ lại phím dấu => trả về chữ thô
    assert_eq!(telex("ass"), "as");
    assert_eq!(telex("aff"), "af");
    // z xoá dấu
    assert_eq!(telex("tieengsz"), "tiêng");
}

#[test]
fn telex_w() {
    assert_eq!(telex("w"), "ư");
    assert_eq!(telex("tw"), "tư");
    assert_eq!(telex("aw"), "ă");
    assert_eq!(telex("ow"), "ơ");
    assert_eq!(telex("uw"), "ư");
    assert_eq!(telex("uow"), "ươ");
    assert_eq!(telex("dduwowngf"), "đường");
}

/// `w` gõ sau phụ âm cuối phải áp dấu phụ lên nguyên âm sẵn có, không tạo "ư" mới:
/// "tatw" → "tăt" và "tatws" → "tắt" (lỗi cũ cho ra "tatư"/"tatứ").
#[test]
fn telex_w_sau_phu_am_cuoi() {
    assert_eq!(telex("tatw"), "tăt");
    assert_eq!(telex("tatws"), "tắt");
    assert_eq!(telex("banw"), "băn");
    // Muốn "ư" thật thì gõ rõ "u" + "w".
    assert_eq!(telex("tatuw"), "tatư");
    assert_eq!(simulate("tatws", Method::Telex), "tắt");
}

#[test]
fn vni_co_ban() {
    assert_eq!(vni("vie6t5"), "việt");
    assert_eq!(vni("tie6ng1"), "tiếng");
    assert_eq!(vni("d9i"), "đi");
    assert_eq!(vni("to6i"), "tôi");
    assert_eq!(vni("cha2o"), "chào");
    assert_eq!(vni("d9a6y"), "đây");
    assert_eq!(vni("ngu7o72i"), "người");
    assert_eq!(vni("d9u7o7ng2"), "đường");
    assert_eq!(vni("ho2a"), "hòa");
    assert_eq!(vni("hoa2n"), "hoàn");
}

#[test]
fn vni_xoa_dau() {
    assert_eq!(vni("tie6ng10"), "tiêng");
}

#[test]
fn tu_khong_dau_giu_nguyen() {
    // từ không dùng phím chức năng thì giữ nguyên
    assert_eq!(telex("hello"), "hello");
    assert_eq!(telex("abc"), "abc");
    assert_eq!(telex("123"), "123");
    // đúng chuẩn Telex: w -> ư, r/f/s/x/j là phím dấu
    assert_eq!(telex("w"), "ư");
    assert_eq!(telex("rust"), "rút");
}

#[test]
fn session_thu_tu_go() {
    let mut s = Session::new(Method::Telex);
    let mut screen = String::new();
    for c in "tieengs".chars() {
        match s.on_char(c) {
            Step::Pass => screen.push(c),
            Step::Rewrite { backspaces, text } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
        }
    }
    assert_eq!(screen, "tiếng");
}

#[test]
fn simulate_co_backspace() {
    // Xoá 's' (phím dấu sắc) → "tieeng" → "tiêng": IME tái tính từ phím thô,
    // nên mất dấu sắc nhưng vẫn còn dấu mũ. Màn hình phải khớp emitted.
    assert_eq!(simulate("tieengs\u{8}", Method::Telex), "tiêng");
    // Gõ tiếp sau backspace không được lệch trạng thái (lỗi cũ cho ra "tễng").
    assert_eq!(simulate("tieengs\u{8}x", Method::Telex), "tiễng");
    // Backspace khi đã hết bộ đệm vẫn xoá ký tự trước đó bình thường.
    assert_eq!(simulate("tooi \u{8}laf", Method::Telex), "tôilà");
}

/// Phím chức năng bị engine "nuốt" mà không đổi chữ (vd 'z' khi không có dấu)
/// không được hiện ra màn hình, và Backspace sau đó vẫn xoá đúng.
#[test]
fn phim_bi_nuot_khong_hien_ra() {
    assert_eq!(simulate("az", Method::Telex), "a");
    assert_eq!(simulate("az\u{8}", Method::Telex), "a");
    assert_eq!(simulate("az\u{8}\u{8}", Method::Telex), "");
    assert_eq!(simulate("a0", Method::Vni), "a");
}

#[test]
fn chi_go_1_tu() {
    assert_eq!(simulate("tooi laf ", Method::Telex), "tôi là ");
    assert_eq!(simulate("anh ye6u em", Method::Vni), "anh yêu em");
}

#[test]
fn tat_bo_go() {
    let mut s = Session::new(Method::Telex);
    s.set_enabled(false);
    assert_eq!(s.on_char('a'), Step::Pass);
    s.set_enabled(true);
    assert_eq!(s.on_char('a'), Step::Pass);
    match s.on_char('s') {
        Step::Rewrite { backspaces, text } => {
            assert_eq!(backspaces, 1);
            assert_eq!(text, "á");
        }
        _ => panic!("phải rewrite"),
    }
}

#[test]
fn doi_kieu_go() {
    let mut s = Session::new(Method::Telex);
    s.set_method(Method::Vni);
    assert_eq!(s.method(), Method::Vni);
    assert_eq!(s.on_char('a'), Step::Pass);
    match s.on_char('1') {
        Step::Rewrite { backspaces, text } => {
            assert_eq!(backspaces, 1);
            assert_eq!(text, "á");
        }
        _ => panic!("phải rewrite"),
    }
}

/// Backspace phải giữ `raw`, `emitted` và màn hình luôn khớp nhau.
#[test]
fn backspace_dong_bo() {
    let mut s = Session::new(Method::Telex);
    let mut screen = String::new();
    // Gõ "tiếng" = t-i-e-e-n-g-s
    for c in "tieengs".chars() {
        match s.on_char(c) {
            Step::Pass => screen.push(c),
            Step::Rewrite { backspaces, text } => {
                for _ in 0..backspaces { screen.pop(); }
                screen.push_str(&text);
            }
        }
    }
    assert_eq!(screen, "tiếng");
    assert_eq!(s.raw_buffer(), "tieengs");

    // Backspace 1: xoá 's' (phím dấu) → "tieeng" → "tiêng" (mất dấu sắc, còn dấu mũ)
    match s.on_backspace() {
        Step::Rewrite { backspaces, text } => {
            for _ in 0..backspaces { screen.pop(); }
            screen.push_str(&text);
        }
        Step::Pass => panic!("còn bộ đệm thì không được Pass"),
    }
    assert_eq!(s.raw_buffer(), "tieeng");
    assert_eq!(s.emitted_text(), "tiêng");
    assert_eq!(screen, s.emitted_text());

    // Backspace 2: xoá 'g' → "tieen" → "tiên"
    match s.on_backspace() {
        Step::Rewrite { backspaces, text } => {
            for _ in 0..backspaces { screen.pop(); }
            screen.push_str(&text);
        }
        Step::Pass => panic!("còn bộ đệm thì không được Pass"),
    }
    assert_eq!(s.raw_buffer(), "tieen");
    assert_eq!(s.emitted_text(), "tiên");
    assert_eq!(screen, s.emitted_text());

    // Backspace hết: màn hình phải luôn khớp emitted sau mỗi lần xoá.
    for _ in 0..5 {
        match s.on_backspace() {
            Step::Rewrite { backspaces, text } => {
                for _ in 0..backspaces { screen.pop(); }
                screen.push_str(&text);
            }
            Step::Pass => {}
        }
        assert_eq!(screen, s.emitted_text());
    }
    assert_eq!(s.raw_buffer(), "");
    assert_eq!(s.emitted_text(), "");
    assert_eq!(screen, "");

    // Đã hết bộ đệm thì Backspace tiếp theo trả Pass để OS tự xoá ký tự trước.
    assert_eq!(s.on_backspace(), Step::Pass);
}

/// Telex mở rộng: "nguoiwf" → "người" (w quét ngược tìm 'o' để đặt horn)
#[test]
fn telex_mo_rong_nguoiwf() {
    assert_eq!(transform("nguoiwf", Method::Telex), "người");
    // "nguowf" không có 'i' nên chỉ ra "ngườ" (muốn "người" phải gõ "nguowif")
    assert_eq!(transform("nguowf", Method::Telex), "ngườ");
    assert_eq!(transform("nguowif", Method::Telex), "người");
}

/// Telex mở rộng: backspace sau extended telex
#[test]
fn backspace_sau_telex_mo_rong() {
    let mut s = Session::new(Method::Telex);
    for c in "nguoiwf".chars() {
        match s.on_char(c) {
            Step::Pass => {}
            Step::Rewrite { backspaces, text } => {
                for _ in 0..backspaces { }
                let _ = text;
            }
        }
    }
    assert_eq!(s.emitted_text(), "người");
    s.on_backspace();
    // Xoá 'f' (dấu) → "nguoiw" → transform = "nguoiw" (w áp horn lên o → "ngươi", không có dấu)
    assert_eq!(s.raw_buffer(), "nguoiw");
    assert_eq!(s.emitted_text(), "ngươi");
}
