# RustKey 1.1.2 — bộ gõ tiếng Việt viết bằng Rust

Bộ gõ **Telex + VNI** cho **Windows / Linux / macOS**, một codebase Rust.
Gõ được trong **mọi ứng dụng** (Chrome, Word, Telegram, Zalo, game…), có **tự ngủ đông khi chơi game**.

Bản 1.1 này bỏ hẳn cửa sổ console: mở app là ra **bảng cài đặt** có icon **dưới khay hệ thống**, giống UniKey / EVKey.

---

## 1. Tải về

Vào mục **Releases** của repo và tải đúng gói cho máy bạn:

| Thành phần | Mô tả |
|---|---|
| `RustKey.exe` | **App chính (bản có giao diện)** — Windows x64, chạy ngay không cần cài |
| `RustKey-windows-x64.zip` | Gói Windows đầy đủ (GUI + console + CLI) |
| `rustkey-console.exe` | Bản console cho Windows (không cần giao diện) |
| `rustkey-cli.exe` | CLI test engine (Windows): `echo "tieengs" \| rustkey-cli` |
| `RustKey-linux-x64.tar.gz` | App GUI + console + CLI cho Linux x64 (X11) |
| `RustKey-macos-arm64.dmg` | **App macOS** cho Apple Silicon (M1/M2/M3…) |
| `RustKey-macos-x64.dmg` | **App macOS** cho máy Intel |
| `Source code (zip)` / `(tar.gz)` | Toàn bộ source Rust (GitHub tự tạo kèm mỗi release) |

### Giao diện có gì
- Icon **dưới khay hệ thống** (Windows) / **thanh menu** (macOS) / **cửa sổ + phím tắt** (Linux). Biểu tượng/tooltip hiển thị **V** khi đang gõ tiếng Việt và **E** khi đang gõ tiếng Anh. Ở Windows, **nháy chuột trái** vào icon là chuyển ngay V ↔ E (giống UniKey/EVKey).
- Bảng cài đặt kiểu UniKey, mọi tuỳ chọn đều hoạt động: bảng mã (Unicode / Unicode tổ hợp / VIQR), kiểu gõ (Telex / VNI), phím chuyển, đặt dấu thanh (cổ điển / kiểu mới), gõ tự do, kiểm tra chính tả, tự sửa lỗi gõ, chuẩn hoá Clipboard sang Unicode, thông báo đổi chế độ, cảnh báo đổi ngôn ngữ, gõ tắt (kèm bảng gõ tắt chỉnh sửa trực tiếp), hiện hội thoại khi khởi động, khởi động cùng hệ thống, ghi nhớ theo ứng dụng, giao diện tiếng Việt/Anh, ngủ đông khi chơi game. Nút Trợ giúp / Giới thiệu / Mặc định / Thu nhỏ / Đóng / Thoát.
- Menu chuột phải trên icon: đổi nhanh Telex/VNI, bật/tắt, chuẩn hoá Clipboard, mở cài đặt, thoát.
- Đóng cửa sổ (X) = **ẩn xuống khay**, app vẫn chạy; mở lại bằng chuột phải → **Cài đặt…** hoặc `Ctrl+Alt+S`.
- Chỉ chạy **một bản**: mở lần hai sẽ gọi bản đang chạy hiện bảng cài đặt.
- Cấu hình lưu ở `config.ini` và **giữ nguyên sau khi khởi động lại máy**.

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

## 2. Windows

1. Chạy `RustKey.exe` → bảng cài đặt hiện ra, icon **V/E** nằm ở khay hệ thống (góc phải, có thể phải bấm mũi tên `^` để thấy): **V** = tiếng Việt, **E** = tiếng Anh. **Nháy chuột trái** vào icon để chuyển V ↔ E; **chuột phải** để mở menu nhanh (có mục Cài đặt).
2. Bấm **Ẩn xuống khay** (hoặc nút X) là cửa sổ ẩn đi, bộ gõ vẫn chạy.
3. Mở Chrome / Word / Zalo gõ thử: `tieengs` → tiếng.

Lưu ý:
- Nếu app/game bạn gõ chạy **quyền Administrator**, RustKey cũng phải chạy Administrator (chuột phải → Run as administrator), nếu không hook sẽ không thấy phím.
- Cấu hình: `%APPDATA%\rustkey\config.ini`
- Gỡ "khởi động cùng Windows": bỏ tick trong bảng cài đặt, hoặc xoá giá trị `RustKey` trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

---

## 3. Linux (X11)

Tải `RustKey-linux-x64.tar.gz`, giải nén rồi chạy:

```bash
tar xzf RustKey-linux-x64.tar.gz
cd RustKey-linux-x64
chmod +x rustkey
sudo ./rustkey
```

Hoặc không muốn sudo, cài udev rule:

```bash
sudo cp packaging/60-rustkey.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
sudo usermod -aG input "$USER"   # rồi logout / login lại
./rustkey
```

- Cửa sổ cài đặt giống bản Windows. Bấm **Ẩn cửa sổ** để ẩn; mở lại bằng `Ctrl+Alt+S` (hoặc chạy lại app, nó sẽ hiện cửa sổ đang chạy).
- Chỉ chạy trên **phiên X11** (bộ gõ cần grab bàn phím ở tầng evdev). Wayland thuần thì dùng IBus.
- Cấu hình: `~/.config/rustkey/config.ini`; tự khởi động: `~/.config/autostart/rustkey.desktop`.

---

## 4. macOS

Đã có sẵn file **`.dmg`** trong mục Releases (bản Apple Silicon và Intel). Tải về, mở `.dmg`, kéo **RustKey** vào `Applications` rồi chạy.

Nếu macOS chặn app không rõ nguồn gốc: chuột phải vào RustKey → **Open**, hoặc chạy `xattr -dr com.apple.quarantine /Applications/RustKey.app`.

- Lần đầu chạy: System Settings → **Privacy & Security → Accessibility** → thêm `RustKey` rồi mở lại app.
- App nằm trên **thanh menu** (chữ **V**), không chiếm Dock. Bấm vào là có menu nhanh: bật/tắt, Telex/VNI, ngủ đông khi chơi game, khởi động cùng macOS, **Cài đặt…**, thoát.
- **Cài đặt…** (`Ctrl+Alt+S`) mở bảng cài đặt native đầy đủ giống bản Windows: bảng mã, kiểu gõ, phím chuyển, đặt dấu thanh, gõ tự do, kiểm tra chính tả, tự sửa lỗi, Clipboard Unicode, thông báo, cảnh báo, gõ tắt + bảng gõ tắt, khởi động cùng macOS, ghi nhớ theo ứng dụng, giao diện Việt/Anh, ngủ đông game, Trợ giúp / Giới thiệu / Mặc định / Đóng / Thoát.
- Cấu hình: `~/Library/Application Support/rustkey/config.ini`.

---

## 5. Build từ source

```bash
cargo test -p vncore         # test engine
cargo build --release        # bản của hệ đang chạy
bash build-windows.sh        # cross-compile ra Windows x64 (cần mingw-w64)
```

Sản phẩm build ra:
- `target/release/rustkey` — app có giao diện (bin chính, dùng cho phát hành).
- `target/release/rustkey-console` — bản console (gói phát hành đổi tên thành `rustkey-windows-x64.exe`).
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

## 6. Giới hạn đã biết

- Bảng phím đang map theo layout **US QWERTY**; layout khác (AZERTY, Telex trên bàn phím Nhật…) có thể lệch.
- Gõ tắt / macro đã có: bật **Cho phép gõ tắt**, mở **Bảng gõ tắt…** để định nghĩa `tắt=nội dung` (ví dụ `vn=Việt Nam`); hoạt động cả khi tiếng Việt đang tắt nếu bật tuỳ chọn riêng.
- Linux chỉ hỗ trợ **X11**; tray icon kiểu AppIndicator chưa có (phải dùng `Ctrl+Alt+S` để mở lại cửa sổ).
- macOS đã có bảng cài đặt native (AppKit) và đã có bản `.dmg` trong Releases, nhưng chưa được smoke-test trên máy Mac thật trong phiên làm việc này (chỉ mới kiểm tra build/link).
