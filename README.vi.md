<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · **Tiếng Việt** · [Türkçe](README.tr.md)

RustSizeSniffer là công cụ phân tích dung lượng đĩa trên Windows được viết bằng Rust. Sơ đồ cây tương tác hiển thị kích thước của tệp và thư mục, giúp dễ tìm ra mục chiếm nhiều dung lượng nhất.

[**Tải RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Nếu Windows SmartScreen chặn ứng dụng

> [!WARNING]
> **Bảo mật** Trước khi chạy, hãy xác nhận bạn đã tải tệp từ [trang phát hành chính thức trên GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Chọn **Thông tin thêm** → **Vẫn chạy**.
>
> Ứng dụng chưa có chữ ký số. Tôi không đủ khả năng chi trả phí ký khoảng 300 USD (khoảng 7.890.000 đồng) mỗi năm. Cảm ơn bạn đã thông cảm và ủng hộ!

| Biểu đồ cây | Biểu đồ hướng tâm |
| :---: | :---: |
| [![Biểu đồ cây](assets/screenshots/vi/treemap.png)](assets/screenshots/vi/treemap.png) | [![Biểu đồ hướng tâm](assets/screenshots/vi/sunburst.png)](assets/screenshots/vi/sunburst.png) |

Khi có đủ quyền, ứng dụng đọc bảng tệp chính (MFT) khi quét toàn bộ ổ NTFS. Trong các trường hợp khác, ứng dụng tự động duyệt thư mục.

> [!TIP]
> Một mẹo gần như vô dụng: quét với quyền quản trị viên có thể tiết kiệm khoảng 3 giây (đúng vậy, chỉ 3 giây).

Trong [hai lần thử riêng trên cùng ổ đĩa](BENCHMARK.md), RustSizeSniffer hoàn tất quét MFT với quyền quản trị viên trong 2,151 giây. Với quyền thông thường, SpaceSniffer báo lỗi sau khoảng 230,6 giây và không hoàn tất. Thời gian chờ đến khi báo lỗi **ít nhất gấp 100 lần** thời gian quét MFT.

## Bắt đầu nhanh

Dùng menu ngoài cùng bên trái để chọn một trong 15 ngôn ngữ. RustSizeSniffer dùng ngôn ngữ hiển thị của Windows nếu được hỗ trợ và ghi nhớ lựa chọn của bạn.

1. Mở `RustSizeSniffer-1.1.2.exe`.
2. Trên thanh công cụ, nhấp **Chọn vị trí…**.
3. Chọn ổ đĩa hoặc thư mục, rồi nhấp **Quét**.

## Cách đọc biểu đồ

Các hình chữ nhật màu ấm đại diện cho thư mục, còn các hình màu xanh lam đại diện cho tệp. Hình càng lớn thì kích thước lôgic của mục càng lớn.

Chọn **Biểu đồ tròn** để xem mỗi cấp trên một vòng. Góc biểu thị tỷ lệ trong tổng dung lượng hiển thị. Di chuột để xem chi tiết. Khi bạn nhấp đúp vào thư mục, phần hình quạt tương ứng di chuyển vào tâm và giữ nguyên màu. Nội dung thư mục hiện trên các vòng bên ngoài. Nhấp vào tâm để quay lại.

Menu đường dẫn hiển thị một tên mỗi cấp từ gốc quét đến thư mục hiện tại. Chọn một cấp để quay lại đó.

**Gốc** đưa bạn về vị trí bắt đầu quét. Khi lọc, dung lượng trống và chưa đọc sẽ được ẩn. **Căn bậc hai** giúp thấy rõ các mục nhỏ trên cả hai biểu đồ, giữ nguyên kích thước và tỷ lệ thực.

| Thao tác | Kết quả |
| --- | --- |
| Nhấp một lần vào thư mục | Chọn thư mục ngay và mở rộng tại chỗ sau 0,3 giây. Khi chuyển sang nhánh khác, nhánh vừa mở sẽ thu lại. |
| Nhấp đúp vào thư mục | Phóng to thư mục. Chọn **Lên** hoặc dùng thanh đường dẫn để quay lại. |
| **−** / **+** | Điều chỉnh độ sâu hiển thị của toàn bộ sơ đồ. Mặc định là cấp 3. |
| Lọc theo tên | Lọc các mục ở cấp hiện tại. |
| Nhấp chuột phải vào một mục | Mở vị trí mục trong File Explorer, sao chép đường dẫn đầy đủ hoặc xác nhận để chuyển vào Thùng rác. |

Nút **Hiện dung lượng trống** hiển thị dung lượng trống và chưa đọc đến độ sâu chung, kể cả khi mở rộng riêng một nhánh. **Lọc** mở hàng thứ hai. Nhấn Enter để thu gọn hoặc × để xóa. **Giới thiệu và giấy phép** nằm ở góc dưới bên phải. Khi đạt ngưỡng hiển thị, dung lượng chưa đọc được trình bày dưới dạng ước tính. Quá trình quét chỉ đọc dữ liệu.

## Biên dịch từ mã nguồn

Trên Windows, cài **Rust 1.85.1 trở lên** và bộ công cụ Windows x64 tương ứng, rồi chạy các lệnh sau tại thư mục gốc của kho mã:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Tệp thực thi được tạo ở `target/release/rustsizesniffer.exe`. Nếu dùng đích GNU, hãy cài thêm trình hợp dịch MinGW-w64 tương thích.

## Giới thiệu dự án

Giao diện lấy cảm hứng từ SpaceSniffer và TDP x-Ray Lite. Phần lớn mã do AI tạo.

[Hướng dẫn sử dụng đầy đủ](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Thông báo của bên thứ ba](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Nội dung gốc của dự án được cấp phép theo một trong hai giấy phép: [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md).
