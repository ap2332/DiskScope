# DiskScope

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · **Tiếng Việt** · [Türkçe](README.tr.md)

DiskScope là công cụ phân tích dung lượng đĩa trên Windows được viết bằng Rust. Sơ đồ cây tương tác hiển thị kích thước của tệp và thư mục, giúp dễ tìm ra mục chiếm nhiều dung lượng nhất.

<img width="1917" height="1020" alt="Ảnh chụp màn hình DiskScope" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**Tải DiskScope 0.12.0 (Windows x64)**](https://github.com/ap2332/DiskScope/releases/download/v0.12.0/DiskScope-0.12.0.exe)

## Bắt đầu nhanh

Dùng menu ngoài cùng bên trái để chọn một trong 15 ngôn ngữ. DiskScope dùng ngôn ngữ hiển thị của Windows nếu được hỗ trợ và ghi nhớ lựa chọn của bạn.

1. Mở `DiskScope-0.12.0.exe`.
2. Trên thanh công cụ, nhấp **Chọn vị trí…**.
3. Chọn ổ đĩa hoặc thư mục, rồi nhấp **Quét**.

## Cách đọc biểu đồ

Các hình chữ nhật màu ấm đại diện cho thư mục, còn các hình màu xanh lam đại diện cho tệp. Hình càng lớn thì kích thước lôgic của mục càng lớn.

Chọn **Biểu đồ tròn** để xem mỗi cấp trên một vòng. Góc biểu thị tỷ lệ trong tổng dung lượng hiển thị. Di chuột để xem chi tiết, nhấp đúp để phóng to thư mục và nhấp vào tâm để quay lên.

Menu đường dẫn hiển thị một tên mỗi cấp từ gốc quét đến thư mục hiện tại. Chọn một cấp để quay lại đó.

**Gốc** đưa bạn về vị trí bắt đầu quét. Khi lọc, dung lượng trống và chưa đọc sẽ được ẩn. **Cân bằng** giúp thấy rõ các mục nhỏ trên cả hai biểu đồ, giữ nguyên kích thước và tỷ lệ thực.

| Thao tác | Kết quả |
| --- | --- |
| Nhấp một lần vào thư mục | Mở cấp tiếp theo ngay tại chỗ. Khi chuyển sang nhánh khác, nhánh vừa mở sẽ thu lại. |
| Nhấp đúp vào thư mục | Phóng to thư mục. Chọn **Lên** hoặc dùng thanh đường dẫn để quay lại. |
| **−** / **+** | Điều chỉnh độ sâu hiển thị của toàn bộ sơ đồ. Mặc định là cấp 3. |
| Lọc theo tên | Lọc các mục ở cấp hiện tại. |
| Nhấp chuột phải vào một mục | Mở vị trí mục trong File Explorer, sao chép đường dẫn đầy đủ hoặc xác nhận để chuyển vào Thùng rác. |

Một tùy chọn hiển thị dung lượng trống và chưa đọc trên mọi cấp. **Lọc** mở hàng thứ hai. Nhấn Enter để thu gọn hoặc × để xóa. **Giới thiệu và giấy phép** nằm ở góc dưới bên phải. Khi đạt ngưỡng hiển thị, dung lượng chưa đọc được trình bày dưới dạng ước tính. Quá trình quét chỉ đọc dữ liệu.

## Biên dịch từ mã nguồn

Trên Windows, cài **Rust 1.85.1 trở lên** và bộ công cụ Windows x64 tương ứng, rồi chạy các lệnh sau tại thư mục gốc của kho mã:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Tệp thực thi được tạo ở `target/release/diskscope.exe`. Nếu dùng đích GNU, hãy cài thêm trình hợp dịch MinGW-w64 tương thích.

## Giới thiệu dự án

Giao diện lấy cảm hứng từ SpaceSniffer và TDP x-Ray Lite. Phần lớn mã do AI tạo.

[Hướng dẫn sử dụng đầy đủ](使用說明.txt) · [Giấy phép dự án](LICENSE.md) · [Thông báo của bên thứ ba](THIRD-PARTY-NOTICES.txt) · [Google Sans & Noto Sans (OFL)](fonts/README.md)
