# WinGame — Classic Windows Games for macOS (Windows 11 Edition)

Bộ 4 game mặc định kinh điển của Windows chạy bản địa trên **macOS**, kết hợp **Rust Game Engines** (`tao` + `wry` native macOS `WKWebView`, đóng gói single-binary nhẹ ~3 MB), tái hiện giao diện bóng bẩy **Windows 11 Fluent Design (WinUI 3)** cùng khu vực chơi sát bản gốc **Microsoft Minesweeper (Modern Win11 & Classic Win95/XP)** và **Microsoft Solitaire Collection (Classic Theme)**.

## Tính năng nổi bật

- **Giao diện chuẩn Windows 11 (WinUI 3 / Fluent Design):**
  - Tích hợp mượt với thanh cửa sổ và nút **traffic lights mặc định của macOS** (đỏ / vàng / xanh) ngay trên nền kính Mica, hỗ trợ kéo cửa sổ tự nhiên.
  - Thanh điều hướng trái `NavigationView` thu gọn được với vạch pill dọc màu Accent đặc trưng.
  - **Hub Home** với Hero Banner Windows 11 Bloom, nút **Continue** chơi tiếp ván đang dở (Auto-Save), thử thách **Daily Challenge** cố định theo ngày, lưới 2×2 Game Cards và bảng thống kê cá nhân.
  - Chế độ **Light / Dark Mode** và 5 bộ **Accent Color** của Windows 11.
- **4 tựa game kinh điển cốt lõi:**
  1. **Minesweeper:** Hỗ trợ chuyển qua lại trực tiếp ngay trên thanh công cụ giữa **2 giao diện**: **Modern Win11** (ô xanh dương bóng mượt phát sáng, nền `#252736`, HUD mặt cười 3D + mìn + đồng hồ bên phải) và **Classic XP** (khung xám 3D nổi cổ điển Win95/XP, đồng hồ LED đỏ 7 đoạn, nút mặt cười vuông). Đảm bảo nước bấm đầu an toàn `3×3`, Chording, độ khó Easy / Medium / Expert / Custom.
  2. **Solitaire (Klondike):** Bàn nỉ xanh chuyển sắc mượt, bộ lá bài vẽ sắc nét (font `Segoe UI`, lá J/Q/K cổ điển, mặt sau kim cương xanh / Win11 Bloom), chế độ Draw 1 & Draw 3, Undo không giới hạn, Hint, **Auto-Complete** và hiệu ứng bài nảy ăn mừng 60fps.
  3. **Spider Solitaire:** Hỗ trợ 1 / 2 / 4 chất, chồng bài rút xếp lệch tầng ngang, 8 ô Foundation hình nhện và hiệu ứng **tự làm mờ lá bài không thể kéo chung** giống hệt bản Windows 11.
  4. **FreeCell:** 4 Free Cells + vương miện vàng + 4 Foundations, hỗ trợ số ván kinh điển Microsoft **Deal #1–32000**, kéo nhiều lá thông minh (**Supermove**) và **Safe Auto-Foundation**.
- **Tối ưu cho macOS:**
  - Âm thanh hiệu ứng tổng hợp trực tiếp trong Rust (`rodio`), lưu cấu hình & thống kê tại `~/Library/Application Support/com.WinGame.WinGame/`.

## Phím tắt trên macOS

| Phím tắt | Chức năng |
|---|---|
| `Cmd + Z` | Hoàn tác (Undo) trong Solitaire / Spider / FreeCell |
| `Cmd + N` | Tạo ván mới (New Game) |
| `Cmd + ,` | Mở trang Cài đặt (Settings) |
| `H` | Gợi ý nước đi (Hint) |
| `F` / `Space` / `Ctrl + Click` / Chuột phải | Cắm cờ ô đang trỏ trong Minesweeper (hoặc rút bài trong Solitaire/Spider) |
| Double-click / Chuột phải lên lá bài | Tự động đẩy lá bài về ô đích (Auto-Move) |

## Chạy cục bộ (Local Development)

Yêu cầu: macOS với Xcode Command Line Tools và Rust (`rustc >= 1.84`).

```bash
# Chạy ứng dụng
cargo run

# Chạy toàn bộ unit tests
cargo test --all-targets

# Đóng gói thành WinGame.app & WinGame.dmg
chmod +x scripts/bundle_macos.sh
./scripts/bundle_macos.sh
```

## Tải bản build tự động từ GitHub Actions / Releases

- Mỗi lần push lên nhánh `main`, workflow [CI](.github/workflows/ci.yml) sẽ tự động chạy `cargo fmt`, `cargo clippy`, `cargo test` và build sẵn file `WinGame-macos-arm64.dmg` & `.zip` trong tab **Actions**.
- Khi push tag phiên bản (ví dụ `git tag v0.1.0 && git push origin v0.1.0`), workflow [Release](.github/workflows/release.yml) sẽ tự động build cả **Apple Silicon (`arm64`)** lẫn **Intel (`x64`)** và đăng tải lên **GitHub Releases**.

> **Lưu ý khi mở lần đầu trên macOS:** Vì ứng dụng được ký ad-hoc (không dùng Apple Developer Certificate trả phí), nếu macOS báo không xác minh được nhà phát triển sau khi kéo `WinGame.app` vào `/Applications`, hãy chạy 1 lần trong Terminal:
> ```bash
> xattr -cr /Applications/WinGame.app
> ```
