<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · **Bahasa Indonesia** · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer adalah penganalisis ruang disk untuk Windows yang ditulis dengan Rust. Peta pohon interaktif menampilkan ukuran berkas dan folder sehingga item yang paling banyak memakan ruang mudah ditemukan.

[**Unduh RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Jika Windows SmartScreen memblokir aplikasi

> [!WARNING]
> **Keamanan** Sebelum menjalankan berkas, pastikan Anda mengunduhnya dari [halaman rilis resmi GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Klik **Info selengkapnya** → **Tetap jalankan**.
>
> Aplikasi ini belum ditandatangani secara digital. Saya tidak mampu membayar biaya penandatanganan sekitar US$300 (sekitar Rp5.570.000) per tahun. Terima kasih atas pengertian dan dukungan Anda!

| Peta pohon | Diagram radial |
| :---: | :---: |
| [![Peta pohon](assets/screenshots/id/treemap.png)](assets/screenshots/id/treemap.png) | [![Diagram radial](assets/screenshots/id/sunburst.png)](assets/screenshots/id/sunburst.png) |

Jika izin memadai, pemindaian seluruh drive NTFS membaca tabel berkas utama (MFT). Dalam kondisi lain, aplikasi otomatis menelusuri folder.

> [!TIP]
> Kiat yang nyaris tak berguna: memindai sebagai administrator bisa menghemat sekitar 3 detik (ya, 3 detik saja).

Dalam [pengujian terpisah pada drive yang sama](BENCHMARK.md), RustSizeSniffer menyelesaikan pemindaian MFT sebagai administrator dalam 2,151 detik. Dengan izin biasa, SpaceSniffer menampilkan kesalahan setelah sekitar 230,6 detik tanpa menyelesaikan pemindaian. Waktu tunggu hingga munculnya kesalahan **setidaknya 100 kali** durasi pemindaian MFT.

## Mulai cepat

Pilih salah satu dari 15 bahasa di menu paling kiri pada bilah alat. RustSizeSniffer menggunakan bahasa tampilan Windows jika didukung dan menyimpan pilihan Anda.

1. Buka `RustSizeSniffer-1.1.2.exe`.
2. Klik **Pilih lokasi…** pada bilah alat.
3. Pilih kandar atau folder, lalu klik **Pindai**.

## Membaca diagram

Persegi panjang berwarna hangat menandai folder, sedangkan yang berwarna biru menandai berkas. Makin besar persegi panjang, makin besar ukuran logis itemnya.

Pilih **Cincin** untuk melihat satu tingkat per cincin. Sudut menunjukkan bagian dari total yang ditampilkan. Arahkan penunjuk untuk melihat detail. Klik dua kali pada folder agar sektornya bergerak ke tengah dengan warna yang sama. Isinya muncul di cincin luar. Klik bagian tengah untuk kembali.

Menu jalur menampilkan satu nama per tingkat dari lokasi awal pemindaian hingga folder saat ini. Pilih tingkat untuk kembali ke sana.

**Akar** kembali ke lokasi awal pemindaian. Filter aktif menyembunyikan ruang kosong dan yang belum terbaca. **Akar kuadrat** memperjelas item kecil di kedua diagram tanpa mengubah ukuran atau persentase.

| Tindakan | Hasil |
| --- | --- |
| Klik sekali pada folder | Langsung memilih folder dan membukanya di tempat setelah 0,3 detik. Saat beralih ke cabang lain, cabang yang sebelumnya dibuka akan diringkas. |
| Klik ganda pada folder | Memperbesar tampilan folder. Gunakan **Naik** atau bilah jalur untuk kembali. |
| **−** / **+** | Menyesuaikan kedalaman tampilan seluruh peta. Bawaannya adalah tingkat 3. |
| Saring menurut nama | Menyaring item pada tingkat saat ini. |
| Klik kanan pada item | Temukan item di File Explorer, salin jalur lengkapnya, atau pindahkan ke Keranjang Sampah setelah konfirmasi. |

**Tampilkan ruang kosong** menampilkan ruang kosong dan belum terbaca hingga kedalaman global tanpa mengikuti perluasan cabang. **Filter** membuka baris kedua. Tekan Enter untuk menutup atau × untuk menghapus filter. **Tentang dan lisensi** ada di kanan bawah. Ruang yang tidak terbaca ditampilkan sebagai perkiraan ketika mencapai ambang tampilan. Pemindaian itu sendiri hanya membaca data.

## Kompilasi dari kode sumber

Instal **Rust 1.85.1 atau lebih baru** beserta perangkat kompilasi Windows x64 yang sesuai di Windows, lalu jalankan perintah berikut di direktori utama repositori:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Berkas yang dapat dijalankan dihasilkan di `target/release/rustsizesniffer.exe`. Untuk target GNU, instal juga assembler MinGW-w64 yang kompatibel.

## Tentang proyek

Antarmukanya terinspirasi oleh SpaceSniffer dan TDP x-Ray Lite. Sebagian besar kode dihasilkan oleh AI.

[Panduan pengguna lengkap](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Pemberitahuan pihak ketiga](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Materi asli proyek ini dilisensikan dengan pilihan [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md).
