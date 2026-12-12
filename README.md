# RustKey 1.1.3 — bộ gõ tiếng Việt viết bằng Rust

Bộ gõ **Telex + VNI** cho **Windows / Linux / macOS**, một codebase Rust.
Gõ được trong **mọi ứng dụng** (Chrome, Word, Telegram, Zalo, game…), có **tự ngủ đông khi chơi game**.

Bản 1.1 bỏ hẳn cửa sổ console: mở app là ra **bảng cài đặt** có icon **dưới khay hệ thống**, giống UniKey / EVKey.

---

## 1. Cài đặt nhanh — Linux & macOS

Dùng **cùng một lệnh** cho cả Linux và macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh
```

Script sẽ:

1. Nhận diện hệ điều hành (Linux / macOS) và CPU (`x64` / `arm64`).
2. Tải đúng gói từ GitHub Releases và **kiểm tra SHA-256** trước khi giải nén.
3. Linux: cài vào `~/.local` (hoặc `/usr/local` khi chạy root), tạo lệnh `rustkey`, thêm mục **Applications → RustKey**, cài udev rule để đọc bàn phím, và thêm `~/.local/bin` vào PATH.
4. macOS: cài **RustKey.app** vào `/Applications` (tự chuyển sang `~/Applications` nếu không có quyền), đăng ký với Finder / Launchpad / Spotlight.
5. Hỏi có muốn **khởi động cùng hệ thống** hay không, rồi mở RustKey.

Sau khi cài:

- Linux: mở terminal mới và chạy `rustkey`, hoặc bấm **Applications → RustKey**.
- macOS: mở bằng `open -a RustKey`, Launchpad, Spotlight, hoặc Finder → Applications.

### Cập nhật

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- update
```

Cập nhật chỉ thay binary/app. Cấu hình trong `~/.config/rustkey` (Linux) hoặc `~/Library/Application Support/rustkey` (macOS) được giữ nguyên.

### Gỡ cài đặt

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- uninstall
```

Mặc định giữ lại cấu hình. Thêm `--purge` nếu muốn xoá cả `config.ini` và `shortcuts.ini`:

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- uninstall --purge
```

### Tuỳ chọn hữu ích

| Tuỳ chọn | Tác dụng |
|---|---|
| `--autostart` / `--no-autostart` | Bật / tắt khởi động cùng hệ thống, không hỏi |
| `--system` | Cài system-wide (`/usr/local`, `/Applications`; có thể dùng `sudo`) |
| `--prefix DIR` | Linux: đổi thư mục cài; macOS: thư mục cha của `RustKey.app` |
| `--app-dir DIR` | macOS: cài `RustKey.app` vào thư mục chỉ định |
| `--release v1.1.3` | Cài đúng phiên bản thay vì bản mới nhất |
| `--no-desktop` | Linux: không tạo mục trong Applications |
| `--no-path` | Linux: không sửa file profile để thêm PATH |
| `--no-udev` | Linux: không cài udev rule (chạy bằng `sudo` nếu cần) |
| `--no-launch` | Không tự mở app sau khi cài |
| `--open-permissions` | macOS: mở thẳng trang Accessibility sau khi cài |
| `--yes` / `-y` | Không hỏi, dùng mặc định |
| `--dry-run` | Chỉ tải và kiểm tra checksum, không thay đổi gì |
| `--help` | Xem toàn bộ tuỳ chọn |

Ví dụ cài không tương tác, bật autostart:

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh -s -- --yes --autostart
```

### Kiểm tra checksum thủ công

Mọi release đều có file `SHA256SUMS`. Có thể tải gói và kiểm tra trước khi cài:

```bash
# Linux
curl -fsSLO https://github.com/TuanNam102/RustKey/releases/latest/download/RustKey-linux-x64.tar.gz
curl -fsSLO https://github.com/TuanNam102/RustKey/releases/latest/download/SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing

# macOS
shasum -a 256 -c SHA256SUMS
```

---

## 2. Windows

Tải `RustKey.exe` (hoặc `RustKey-windows-x64.zip` nếu cần cả console/CLI) trong mục **Releases** rồi chạy trực tiếp, không cần cài.

1. Chạy `RustKey.exe` → bảng cài đặt hiện ra, icon **V/E** nằm ở khay hệ thống (góc phải, có thể phải bấm mũi tên `^` để thấy): **V** = tiếng Việt, **E** = tiếng Anh. **Nháy chuột trái** vào icon để chuyển V ↔ E; **chuột phải** để mở menu nhanh (có mục Cài đặt).
2. Bấm **Ẩn xuống khay** (hoặc nút X) là cửa sổ ẩn đi, bộ gõ vẫn chạy.
3. Mở Chrome / Word / Zalo gõ thử: `tieengs` → tiếng.

Lưu ý:
- Nếu app/game bạn gõ chạy **quyền Administrator**, RustKey cũng phải chạy Administrator (chuột phải → Run as administrator), nếu không hook sẽ không thấy phím.
- Cấu hình: `%APPDATA%\rustkey\config.ini`
- Gỡ "khởi động cùng Windows": bỏ tick trong bảng cài đặt, hoặc xoá giá trị `RustKey` trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

---

## 3. Linux (X11)

### Cài bằng một lệnh

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh
```

Installer cài cho user hiện tại vào `~/.local`:

| Thành phần | Vị trí |
|---|---|
| Lệnh `rustkey`, `rustkey-console`, `rustkey-cli` | `~/.local/bin/` |
| Mục Applications | `~/.local/share/applications/rustkey.desktop` |
| Icon | `~/.local/share/icons/hicolor/scalable/apps/rustkey.svg` |
| Autostart (tuỳ chọn) | `~/.config/autostart/rustkey.desktop` |
| Udev rule | `/etc/udev/rules.d/60-rustkey.rules` |
| Cấu hình | `~/.config/rustkey/config.ini` |

Cài system-wide (thường cần `sudo`):

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sudo sh -s -- --system
```

### Quyền bàn phím

RustKey cần đọc thiết bị bàn phím và tạo `uinput`. Installer tự cài udev rule và thêm user vào nhóm `input`. **Đăng xuất rồi đăng nhập lại** (hoặc reboot) để nhóm có hiệu lực.

Nếu không muốn cài udev rule, chạy bằng `sudo`:

```bash
sudo rustkey
```

Cài thủ công:

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/packaging/60-rustkey.rules \
  | sudo tee /etc/udev/rules.d/60-rustkey.rules >/dev/null
sudo udevadm control --reload-rules && sudo udevadm trigger
sudo usermod -aG input "$USER"   # rồi logout / login lại
```

### Lưu ý

- Chỉ chạy trên **phiên X11**. Wayland thuần chưa hỗ trợ; XWayland có thể dùng được nhưng không được bảo đảm.
- Gói phát hành build trên Ubuntu 22.04, cần **glibc 2.35+** và các thư viện `libX11`, `libXtst`, `libXft`.
- Cửa sổ cài đặt giống bản Windows. Bấm **Ẩn cửa sổ** để ẩn; mở lại bằng `Ctrl+Alt+S`.

---

## 4. macOS

### Cài bằng một lệnh

```bash
curl -fsSL https://raw.githubusercontent.com/TuanNam102/RustKey/main/install.sh | sh
```

Installer cài `RustKey.app` vào `/Applications`, sau đó đăng ký với Finder / Launchpad / Spotlight. Nếu không có quyền ghi, app được cài vào `~/Applications`.

Cũng có thể tải file `.dmg` trong **Releases**, mở ra và kéo **RustKey** vào `Applications` như bình thường.

### Quyền Accessibility

RustKey cần quyền **Accessibility** để gõ tiếng Việt trong ứng dụng khác:

1. Mở **System Settings → Privacy & Security → Accessibility**.
2. Bấm **+** và thêm `/Applications/RustKey.app`.
3. Bật công tắc của RustKey, rồi mở lại app.

Nếu vẫn không gõ được, bật thêm trong **Input Monitoring**. Có thể mở thẳng trang cài đặt bằng:

```bash
open "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
```

hoặc cài với `--open-permissions`.

### Lưu ý

- Nếu macOS chặn app không rõ nguồn gốc: chuột phải vào RustKey → **Open**, hoặc chạy `xattr -dr com.apple.quarantine /Applications/RustKey.app`.
- App nằm trên **thanh menu** (chữ **V**), không chiếm Dock. Bấm vào là có menu nhanh: bật/tắt, Telex/VNI, ngủ đông khi chơi game, khởi động cùng macOS, **Cài đặt…**, thoát.
- **Cài đặt…** (`Ctrl+Alt+S`) mở bảng cài đặt native đầy đủ giống bản Windows.
- Tự khởi động: `~/Library/LaunchAgents/com.rustkey.ime.plist`.
- Cấu hình: `~/Library/Application Support/rustkey/config.ini`.

---

## 5. Giao diện có gì

- Icon **dưới khay hệ thống** (Windows) / **thanh menu** (macOS) / **cửa sổ + phím tắt** (Linux). Biểu tượng/tooltip hiển thị **V** khi đang gõ tiếng Việt và **E** khi đang gõ tiếng Anh. Ở Windows, **nháy chuột trái** vào icon là chuyển ngay V ↔ E (giống UniKey/EVKey).
- Bảng cài đặt kiểu UniKey, mọi tuỳ chọn đều hoạt động: bảng mã (Unicode / Unicode tổ hợp / VIQR), kiểu gõ (Telex / VNI), phím chuyển, đặt dấu thanh (cổ điển / kiểu mới), gõ tự do, kiểm tra chính tả, tự sửa lỗi gõ, chuẩn hoá Clipboard sang Unicode, thông báo đổi chế độ, cảnh báo đổi ngôn ngữ, gõ tắt (kèm bảng gõ tắt chỉnh sửa trực tiếp), hiện hội thoại khi khởi động, khởi động cùng hệ thống, ghi nhớ theo ứng dụng, giao diện tiếng Việt/Anh, ngủ đông khi chơi game. Nút Trợ giúp / Giới thiệu / Mặc định / Thu nhỏ / Đóng / Thoát.
- Menu chuột phải trên icon: đổi nhanh Telex/VNI, bật/tắt, chuẩn hoá Clipboard, mở cài đặt, thoát.
- Đóng cửa sổ (X) = **ẩn xuống khay**, app vẫn chạy; mở lại bằng chuột phải → **Cài đặt…** hoặc `Ctrl+Alt+S`.
- Chỉ chạy **một bản**: mở lần hai sẽ gọi bản đang chạy hiện bảng cài đặt.
- Cấu hình lưu ở `config.ini` và **giữ nguyên sau khi khởi động lại máy**, cũng như sau khi update.

### Tính năng gõ

- **Telex** và **VNI**, đổi qua lại bằng phím tắt hoặc trong bảng cài đặt.
- Dấu thanh đặt đúng vị trí: `hoaf`→hòa, `hoanf`→hoàn, `nguyeenx`→nguyễn, `quyeets`→quyết, `gias`→giá, `dduwowngf`→đường.
- Hỗ trợ `đ` (`dd`), `ă â ê ô ơ ư`, chữ HOA, gõ lại phím dấu để huỷ (`ass`→`as`), `z` xoá dấu.
- **Tự ngủ đông khi chơi game**: thấy cửa sổ fullscreen (và không phải desktop/taskbar) là tự tắt bộ gõ → `w` ra `w`, `as` ra `as`; thoát game tự bật lại.

### Phím tắt

| Phím | Tác dụng |
|---|---|
| `Ctrl + Alt + V` | Bật / tắt bộ gõ |
| `Ctrl + Alt + M` | Đổi Telex ↔ VNI |
| `Ctrl + Alt + G` | Bật / tắt tự ngủ đông khi chơi game |
| `Ctrl + Alt + S` | Mở bảng cài đặt |

---

## 6. Bản phát hành có gì

| Tệp | Dùng cho |
|---|---|
| `RustKey.exe` | Windows x64 — app GUI, chạy ngay |
| `RustKey-windows-x64.zip` | Windows x64 — GUI + console + CLI |
| `rustkey-console.exe` | Windows x64 — bản console |
| `rustkey-cli.exe` | Windows x64 — CLI test engine |
| `RustKey-linux-x64.tar.gz` | Linux x64 — GUI + console + CLI + udev rule |
| `RustKey-linux-arm64.tar.gz` | Linux arm64 — GUI + console + CLI + udev rule |
| `RustKey-macos-arm64.dmg` | macOS Apple Silicon — kéo-thả vào Applications |
| `RustKey-macos-x64.dmg` | macOS Intel — kéo-thả vào Applications |
| `RustKey-macos-arm64.tar.gz` | macOS Apple Silicon — dùng bởi `install.sh` |
| `RustKey-macos-x64.tar.gz` | macOS Intel — dùng bởi `install.sh` |
| `SHA256SUMS` | Checksum của toàn bộ tệp phát hành |
| `Source code (zip)` / `(tar.gz)` | Source Rust do GitHub tự tạo |

---

## 7. Build từ source

```bash
cargo test -p vncore         # test engine
cargo build --release        # bản của hệ đang chạy
bash build-windows.sh        # cross-compile ra Windows x64 (cần mingw-w64)
```

Sản phẩm build ra:
- `target/release/rustkey` — app có giao diện (bin chính, dùng cho phát hành).
- `target/release/rustkey-console` — bản console.
- `target/release/rustkey-cli` — CLI test engine.

> Bin console đặt tên riêng (`rustkey-console`) để không trùng `rustkey` với bản GUI — trước đây trùng tên khiến Cargo ghi đè lẫn nhau và đóng gói nhầm file.

Cấu trúc:

```
crates/
  vncore/        engine Telex + VNI (không crate ngoài, có test)
  rustkey-core/  runtime + settings + hook bàn phím 3 hệ
  rustkey-gui/   app có giao diện (Win32 / X11+Xft / AppKit)
  rustkey-ime/   bản console
  rustkey-cli/   CLI
```

---

## 8. Giới hạn đã biết

- Bảng phím đang map theo layout **US QWERTY**; layout khác (AZERTY, Telex trên bàn phím Nhật…) có thể lệch.
- Gõ tắt / macro đã có: bật **Cho phép gõ tắt**, mở **Bảng gõ tắt…** để định nghĩa `tắt=nội dung` (ví dụ `vn=Việt Nam`); hoạt động cả khi tiếng Việt đang tắt nếu bật tuỳ chọn riêng.
- Linux chỉ hỗ trợ **X11**; tray icon kiểu AppIndicator chưa có (phải dùng `Ctrl+Alt+S` để mở lại cửa sổ).
- Installer Linux/macOS được kiểm thử tự động trong GitHub Actions trên Ubuntu 22.04 và macOS; chưa thể thử trên mọi bản phân phối Linux. Nếu gói không chạy, hãy build từ source.
