//! vncore — engine gõ tiếng Việt (Telex + VNI).
//!
//! Thuần Rust, không phụ thuộc crate ngoài, dùng được cho mọi nền tảng.
//!
//! Kiến trúc:
//!   * [`transform`] : hàm thuần, nhận chuỗi phím thô của MỘT từ (vd "tieengs")
//!     và trả về chữ Việt ("tiếng"). Không giữ trạng thái.
//!   * [`Session`]   : máy trạng thái cho bộ gõ thật. Nó nhớ từ đang gõ và
//!     trả về "cần xoá bao nhiêu ký tự, gõ thêm gì" để tầng hệ điều hành thi hành.

// ─────────────────────────── kiểu dữ liệu cơ bản ───────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    Telex,
    Vni,
}

impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Method::Telex => "Telex",
            Method::Vni => "VNI",
        }
    }
    pub fn next(self) -> Method {
        match self {
            Method::Telex => Method::Vni,
            Method::Vni => Method::Telex,
        }
    }
    pub fn from_name(s: &str) -> Method {
        if s.trim().eq_ignore_ascii_case("vni") {
            Method::Vni
        } else {
            Method::Telex
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Sac,
    Huyen,
    Hoi,
    Nga,
    Nang,
}

impl Tone {
    fn idx(self) -> usize {
        match self {
            Tone::Sac => 1,
            Tone::Huyen => 2,
            Tone::Hoi => 3,
            Tone::Nga => 4,
            Tone::Nang => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Plain,
    Circumflex, // â ê ô
    Breve,      // ă
    Horn,       // ơ ư
    Stroke,     // đ
}

/// Một chữ trong từ đang gõ: chữ gốc + biến thể + dấu thanh.
#[derive(Clone, Copy, Debug)]
struct L {
    base: char,
    upper: bool,
    shape: Shape,
    tone: Option<Tone>,
}

impl L {
    fn plain(c: char) -> L {
        L {
            base: c,
            upper: false,
            shape: Shape::Plain,
            tone: None,
        }
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

// ─────────────────────────── bảng dấu ───────────────────────────

fn render(l: &L) -> char {
    let i = l.tone.map(|t| t.idx()).unwrap_or(0);
    let set: [char; 6] = match (l.base, l.shape) {
        ('a', Shape::Plain) => ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
        ('a', Shape::Breve) => ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
        ('a', Shape::Circumflex) => ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
        ('e', Shape::Plain) => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
        ('e', Shape::Circumflex) => ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
        ('i', Shape::Plain) => ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
        ('o', Shape::Plain) => ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
        ('o', Shape::Circumflex) => ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
        ('o', Shape::Horn) => ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
        ('u', Shape::Plain) => ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
        ('u', Shape::Horn) => ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
        ('y', Shape::Plain) => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
        ('d', Shape::Stroke) => ['đ', 'đ', 'đ', 'đ', 'đ', 'đ'],
        _ => [l.base; 6],
    };
    let c = set[i];
    if l.upper {
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}

// ─────────────────────────── phím chức năng ───────────────────────────

fn tone_key(c: char, method: Method) -> Option<Tone> {
    match method {
        Method::Telex => match c {
            's' => Some(Tone::Sac),
            'f' => Some(Tone::Huyen),
            'r' => Some(Tone::Hoi),
            'x' => Some(Tone::Nga),
            'j' => Some(Tone::Nang),
            _ => None,
        },
        Method::Vni => match c {
            '1' => Some(Tone::Sac),
            '2' => Some(Tone::Huyen),
            '3' => Some(Tone::Hoi),
            '4' => Some(Tone::Nga),
            '5' => Some(Tone::Nang),
            _ => None,
        },
    }
}

fn tone_remove_key(c: char, method: Method) -> bool {
    match method {
        Method::Telex => c == 'z',
        Method::Vni => c == '0',
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShapeTarget {
    Circumflex,
    Breve,
    Horn,
    Stroke,
}

fn shape_modifier(c: char, method: Method) -> Option<ShapeTarget> {
    match method {
        Method::Telex => match c {
            'a' | 'e' | 'o' => Some(ShapeTarget::Circumflex),
            'w' => Some(ShapeTarget::Horn),
            'd' => Some(ShapeTarget::Stroke),
            _ => None,
        },
        Method::Vni => match c {
            '6' => Some(ShapeTarget::Circumflex),
            '8' => Some(ShapeTarget::Breve),
            '7' => Some(ShapeTarget::Horn),
            '9' => Some(ShapeTarget::Stroke),
            _ => None,
        },
    }
}

// ─────────────────────────── vị trí đặt dấu thanh ───────────────────────────

fn tone_position(ls: &[L]) -> Option<usize> {
    let mut vowels: Vec<usize> = Vec::new();
    for (i, l) in ls.iter().enumerate() {
        if !is_vowel(l.base) {
            continue;
        }
        // "qu": u sau q không tính là nguyên âm nếu phía sau còn nguyên âm (quy, quyết)
        if l.base == 'u' && i >= 1 && ls[i - 1].base == 'q' && has_vowel_after(ls, i) {
            continue;
        }
        // "gi": i sau g không tính là nguyên âm nếu phía sau còn nguyên âm (gia, già)
        if l.base == 'i' && i >= 1 && ls[i - 1].base == 'g' && has_vowel_after(ls, i) {
            continue;
        }
        vowels.push(i);
    }
    if vowels.is_empty() {
        return None;
    }
    // 1) Nguyên âm có dấu phụ (â ă ê ô ơ ư) luôn được ưu tiên, nhiều cái thì lấy cái sau
    //    (ươ → dấu nằm trên ơ).
    if let Some(&i) = vowels
        .iter()
        .rev()
        .find(|&&i| ls[i].shape != Shape::Plain)
    {
        return Some(i);
    }
    // 2) Có phụ âm cuối sau nguyên âm cuối cùng?
    let last_vowel = *vowels.last().unwrap();
    let has_final = ls.iter().skip(last_vowel + 1).any(|l| !is_vowel(l.base));

    match vowels.len() {
        1 => Some(vowels[0]),
        2 => {
            if has_final {
                Some(vowels[1]) // hoàn, toán
            } else {
                Some(vowels[0]) // hòa, khỏe, thủy, chào, tôi
            }
        }
        _ => Some(vowels[vowels.len() / 2]), // oai → oái, uyê → ê (đã xử lý ở bước 1)
    }
}

fn has_vowel_after(ls: &[L], i: usize) -> bool {
    ls.iter().skip(i + 1).any(|l| is_vowel(l.base))
}

// ─────────────────────────── hàm chính ───────────────────────────

/// Chuyển chuỗi phím thô của một từ thành chữ Việt.
///
/// ```
/// use vncore::{transform, Method};
/// assert_eq!(transform("tieengs", Method::Telex), "tiếng");
/// assert_eq!(transform("vie6t5", Method::Vni), "việt");
/// ```
pub fn transform(raw: &str, method: Method) -> String {
    let mut parsed = parse(raw, method);
    if let Some(pos) = tone_position(&parsed.letters) {
        if let Some(t) = parsed.tone {
            parsed.letters[pos].tone = Some(t);
        }
    }
    let mut out = String::with_capacity(raw.len() + 4);
    for l in &parsed.letters {
        out.push(render(l));
    }
    out
}

struct Parsed {
    letters: Vec<L>,
    tone: Option<Tone>,
}

fn parse(raw: &str, method: Method) -> Parsed {
    let mut ls: Vec<L> = Vec::new();
    let mut tone: Option<Tone> = None;

    for c in raw.chars() {
        if !c.is_ascii() {
            let mut l = L::plain(c);
            l.upper = false;
            ls.push(l);
            continue;
        }
        let lc = c.to_ascii_lowercase();
        let upper = c.is_ascii_uppercase();

        // 1) phím dấu thanh
        if let Some(t) = tone_key(lc, method) {
            if ls.iter().any(|l| is_vowel(l.base)) {
                match tone {
                    None => {
                        tone = Some(t);
                        continue;
                    }
                    Some(cur) if cur == t => {
                        // gõ lại đúng phím dấu => huỷ dấu, phím cũ thành chữ thường ("ass" → "as")
                        tone = None;
                        push_plain(&mut ls, lc, upper);
                        continue;
                    }
                    Some(_) => {
                        tone = Some(t); // dấu sau thắng
                        continue;
                    }
                }
            } else {
                push_plain(&mut ls, lc, upper);
                continue;
            }
        }

        // 2) phím xoá dấu (z / 0) — bỏ qua nếu từ đã có nguyên âm
        if tone_remove_key(lc, method) && ls.iter().any(|l| is_vowel(l.base)) {
            tone = None;
            continue;
        }

        // 3) phím dấu phụ (â ă ê ô ơ ư đ)
        if let Some(target) = shape_modifier(lc, method) {
            match apply_shape(&mut ls, target, lc, method, upper) {
                ShapeOutcome::Applied => continue,
                ShapeOutcome::Escape => {
                    // huỷ dấu phụ vừa đặt, phím vừa gõ thành chữ thường ("aaa" → "aa")
                    if let Some(last) = ls.last_mut() {
                        last.shape = Shape::Plain;
                    }
                    push_plain(&mut ls, lc, upper);
                    continue;
                }
                ShapeOutcome::Literal => { /* thêm như ký tự thường */ }
            }
        }

        push_plain(&mut ls, lc, upper);
    }

    Parsed { letters: ls, tone }
}

fn push_plain(ls: &mut Vec<L>, c: char, upper: bool) {
    let mut l = L::plain(c);
    l.upper = upper;
    ls.push(l);
}

enum ShapeOutcome {
    Applied,
    Escape,
    Literal,
}

fn apply_shape(
    ls: &mut Vec<L>,
    target: ShapeTarget,
    key: char,
    method: Method,
    upper: bool,
) -> ShapeOutcome {
    let last = match ls.last().copied() {
        Some(l) => l,
        None => {
            // "w" ở đầu từ => ư
            if target == ShapeTarget::Horn && method == Method::Telex {
                ls.push(L {
                    base: 'u',
                    upper,
                    shape: Shape::Horn,
                    tone: None,
                });
                return ShapeOutcome::Applied;
            }
            return ShapeOutcome::Literal;
        }
    };
    let n = ls.len();

    match target {
        ShapeTarget::Circumflex => {
            if !matches!(last.base, 'a' | 'e' | 'o') {
                return ShapeOutcome::Literal;
            }
            if method == Method::Telex && last.base != key {
                return ShapeOutcome::Literal; // 'a' chỉ tác động lên 'a'
            }
            if last.shape == Shape::Circumflex {
                return ShapeOutcome::Escape;
            }
            if last.shape != Shape::Plain {
                return ShapeOutcome::Literal;
            }
            ls[n - 1].shape = Shape::Circumflex;
            ls[n - 1].upper = last.upper || upper;
            ShapeOutcome::Applied
        }
        ShapeTarget::Breve => {
            if last.base != 'a' {
                return ShapeOutcome::Literal;
            }
            if last.shape == Shape::Breve {
                return ShapeOutcome::Escape;
            }
            if last.shape != Shape::Plain {
                return ShapeOutcome::Literal;
            }
            ls[n - 1].shape = Shape::Breve;
            ShapeOutcome::Applied
        }
        ShapeTarget::Horn => match (last.base, last.shape) {
            ('a', Shape::Plain) => {
                ls[n - 1].shape = Shape::Breve;
                ShapeOutcome::Applied
            }
            ('o', Shape::Plain) => {
                ls[n - 1].shape = Shape::Horn;
                if n >= 2 && ls[n - 2].base == 'u' && ls[n - 2].shape == Shape::Plain {
                    ls[n - 2].shape = Shape::Horn; // "uo" → "ươ"
                }
                ShapeOutcome::Applied
            }
            ('u', Shape::Plain) => {
                ls[n - 1].shape = Shape::Horn;
                ShapeOutcome::Applied
            }
            ('a', Shape::Breve) | ('o', Shape::Horn) | ('u', Shape::Horn) => ShapeOutcome::Escape,
            _ => {
                if method == Method::Telex && !is_vowel(last.base) {
                    // 'w' đứng sau phụ âm / đầu từ => ư
                    ls.push(L {
                        base: 'u',
                        upper,
                        shape: Shape::Horn,
                        tone: None,
                    });
                    ShapeOutcome::Applied
                } else {
                    // Telex mở rộng: 'w' sau nguyên âm không phải o/u (vd "i" trong "nguoi")
                    // quét ngược tìm nguyên âm gần nhất có thể đặt horn (o/u, chưa có dấu phụ)
                    if method == Method::Telex {
                        let mut found = None;
                        for (i, l) in ls.iter().enumerate().rev() {
                            if matches!(l.base, 'o' | 'u') && l.shape == Shape::Plain {
                                found = Some(i);
                                break;
                            }
                        }
                        if let Some(i) = found {
                            ls[i].shape = Shape::Horn;
                            // Nếu là 'o' và trước là 'u' Plain, cũng chuyển 'u' → horn ("uo" → "ươ")
                            if ls[i].base == 'o' && i >= 1 && ls[i - 1].base == 'u' && ls[i - 1].shape == Shape::Plain {
                                ls[i - 1].shape = Shape::Horn;
                            }
                            return ShapeOutcome::Applied;
                        }
                    }
                    ShapeOutcome::Literal
                }
            }
        },
        ShapeTarget::Stroke => {
            if last.base != 'd' {
                return ShapeOutcome::Literal;
            }
            if last.shape == Shape::Stroke {
                return ShapeOutcome::Escape;
            }
            ls[n - 1].shape = Shape::Stroke;
            ShapeOutcome::Applied
        }
    }
}

// ─────────────────────────── Session (máy trạng thái) ───────────────────────────

/// Kết quả xử lý một phím.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Step {
    /// Không can thiệp, để phím đi qua như bình thường.
    Pass,
    /// Xoá `backspaces` ký tự rồi gõ `text`.
    Rewrite { backspaces: usize, text: String },
}

#[derive(Clone, Debug)]
pub struct Session {
    method: Method,
    enabled: bool,
    raw: String,
    emitted: String,
}

impl Session {
    pub fn new(method: Method) -> Session {
        Session {
            method,
            enabled: true,
            raw: String::new(),
            emitted: String::new(),
        }
    }

    pub fn method(&self) -> Method {
        self.method
    }

    pub fn set_method(&mut self, m: Method) {
        self.method = m;
        self.reset();
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        self.reset();
    }

    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.reset();
        self.enabled
    }

    pub fn reset(&mut self) {
        self.raw.clear();
        self.emitted.clear();
    }

    /// Xử lý một phím ký tự.
    pub fn on_char(&mut self, c: char) -> Step {
        if !self.enabled || !c.is_ascii() || !c.is_ascii_alphanumeric() {
            self.reset();
            return Step::Pass;
        }
        if self.raw.chars().count() >= 40 {
            self.reset();
        }
        self.raw.push(c);
        let new_text = transform(&self.raw, self.method);
        // Nếu kết quả đúng bằng "những gì đang có + phím vừa gõ" thì để OS tự gõ,
        // không cần can thiệp.
        let passthrough = {
            let mut expected = self.emitted.clone();
            expected.push(c);
            expected == new_text
        };
        let step = if passthrough {
            Step::Pass
        } else {
            match diff(&self.emitted, &new_text) {
                // Phím bị engine "nuốt" mà không đổi chữ hiển thị (vd 'z' khi không
                // có dấu để xoá): phải Rewrite rỗng để chặn phím, KHÔNG để OS gõ ra.
                Step::Pass => Step::Rewrite {
                    backspaces: 0,
                    text: String::new(),
                },
                other => other,
            }
        };
        self.emitted = new_text;
        step
    }

    /// Backspace: xoá một phím thô đã gõ và trả về bước cần thi hành để màn hình
    /// khớp với trạng thái mới.
    ///
    /// Trả `Step::Pass` khi **không còn gì trong bộ đệm** — lúc đó để hệ điều hành
    /// xoá ký tự mặc định (có thể là khoảng trắng / từ trước đó).
    ///
    /// Khi vẫn còn phím thô, luôn trả `Step::Rewrite` (kể cả `{ 0, "" }` khi phím
    /// vừa xoá không làm đổi chữ hiển thị) để tầng hook chặn phím Backspace gốc và
    /// tự đồng bộ màn hình — nhờ vậy `raw`, `emitted` và màn hình không bao giờ lệch.
    pub fn on_backspace(&mut self) -> Step {
        if self.raw.pop().is_none() {
            self.reset();
            return Step::Pass;
        }
        let old = std::mem::take(&mut self.emitted);
        let new = transform(&self.raw, self.method);
        let step = diff(&old, &new);
        self.emitted = new;
        match step {
            // Phím vừa xoá không tạo ra thay đổi hiển thị: vẫn phải "nuốt" phím
            // Backspace (Rewrite rỗng) thay vì để OS xoá một ký tự thật.
            Step::Pass => Step::Rewrite {
                backspaces: 0,
                text: String::new(),
            },
            other => other,
        }
    }

    /// Trả về chuỗi keystroke thô đang đang buffered (dùng để test / debug).
    pub fn raw_buffer(&self) -> &str {
        &self.raw
    }

    /// Trả về chuỗi đã xuất (dùng cho test).
    pub fn emitted_text(&self) -> &str {
        &self.emitted
    }
}

fn diff(old: &str, new: &str) -> Step {
    let a: Vec<char> = old.chars().collect();
    let b: Vec<char> = new.chars().collect();
    let mut common = 0;
    while common < a.len() && common < b.len() && a[common] == b[common] {
        common += 1;
    }
    let backspaces = a.len() - common;
    let text: String = b[common..].iter().collect();
    if backspaces == 0 && text.is_empty() {
        Step::Pass
    } else {
        Step::Rewrite { backspaces, text }
    }
}

// ─────────────────────────── tiện ích test ───────────────────────────

/// Mô phỏng gõ lần lượt từng phím (dùng cho test và CLI --demo).
/// Ký tự `\u{8}` là Backspace. Trả về chuỗi cuối cùng trên màn hình.
pub fn simulate(keys: &str, method: Method) -> String {
    let mut s = Session::new(method);
    let mut screen = String::new();
    for c in keys.chars() {
        if c == '\u{8}' {
            match s.on_backspace() {
                // Không còn bộ đệm: hệ điều hành xoá ký tự mặc định.
                Step::Pass => {
                    screen.pop();
                }
                Step::Rewrite { backspaces, text } => {
                    for _ in 0..backspaces {
                        screen.pop();
                    }
                    screen.push_str(&text);
                }
            }
            continue;
        }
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
    screen
}
