<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · **Türkçe**

RustSizeSniffer, Windows için Rust ile yazılmış bir disk alanı çözümleyicisidir. Etkileşimli ağaç haritası dosya ve klasörlerin boyutunu gösterir, böylece en çok yer kaplayan öğeleri bulmak kolaylaşır.

[**RustSizeSniffer 1.1.2’ı indir (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Windows SmartScreen uygulamayı engellerse

> [!WARNING]
> **Güvenlik** Çalıştırmadan önce dosyayı [resmî GitHub sürümlerinden](https://github.com/ap2332/RustSizeSniffer/releases/latest) indirdiğinizi doğrulayın.
>
> **Ek bilgi** → **Yine de çalıştır** seçeneklerine tıklayın.
>
> Uygulama dijital olarak imzalanmadı. Yıllık yaklaşık 300 ABD doları (yaklaşık 15.500 TL) tutarındaki imza ücretini karşılayamıyorum. Anlayışınız ve desteğiniz için teşekkürler!

| Ağaç haritası | Halka grafik |
| :---: | :---: |
| [![Ağaç haritası](assets/screenshots/tr/treemap.png)](assets/screenshots/tr/treemap.png) | [![Halka grafik](assets/screenshots/tr/sunburst.png)](assets/screenshots/tr/sunburst.png) |

Yeterli izin varsa tam NTFS sürücü taraması ana dosya tablosunu (MFT) okur. Diğer durumlarda klasörler otomatik olarak taranır.

> [!TIP]
> Pek işe yaramayan bir ipucu: Yönetici olarak tarama yaparsanız yaklaşık 3 saniye kazanabilirsiniz (evet, tam 3 saniye).

[Aynı sürücüde ayrı ayrı yapılan testlerde](BENCHMARK.md) RustSizeSniffer yönetici yetkileriyle MFT taramasını 2,151 saniyede tamamladı. Standart yetkilerle çalışan SpaceSniffer yaklaşık 230,6 saniye sonra hata verdi ve taramayı tamamlayamadı. Hataya kadar geçen süre MFT tarama süresinin **en az 100 katıydı**.

## Hızlı başlangıç

Araç çubuğunun solundaki menüden 15 dil arasından seçim yapın. RustSizeSniffer destekleniyorsa Windows görüntüleme dilini kullanır ve seçiminizi hatırlar.

1. `RustSizeSniffer-1.1.2.exe` dosyasını açın.
2. Araç çubuğunda **Konum seç…** düğmesine tıklayın.
3. Bir sürücü veya klasör seçip **Tara** düğmesine tıklayın.

## Grafikleri okuma

Sıcak renkli dikdörtgenler klasörleri, mavi olanlar dosyaları gösterir. Dikdörtgen ne kadar büyükse öğenin mantıksal boyutu da o kadar büyüktür.

Her düzeyi bir halkada görmek için **Halka grafik** seçeneğini seçin. Açı, gösterilen toplam içindeki payı belirtir. Ayrıntılar için imleci dilimin üzerine getirin. Bir klasöre çift tıkladığınızda dilim rengini koruyarak merkeze taşınır ve klasörün içeriği dış halkalarda görünür. Geri dönmek için merkeze tıklayın.

Yol menüsü, tarama kökünden geçerli klasöre kadar her düzey için bir ad gösterir. Geri dönmek istediğiniz düzeyi seçin.

**Kök** tarama başlangıcına döner. Etkin filtre boş ve okunamayan alanları gizler. **Karekök** iki grafikte de küçük öğeleri daha görünür kılar. Boyutlar ve yüzdeler gerçek değerlerini korur.

| İşlem | Sonuç |
| --- | --- |
| Klasöre bir kez tıklama | Klasörü hemen seçer ve 0,3 saniye sonra yerinde genişletir. Başka dala geçildiğinde önceden açılmış dal kapanır. |
| Klasöre çift tıklama | Klasörü yakınlaştırır. Geri dönmek için **Yukarı** veya yol çubuğunu kullanın. |
| **−** / **+** | Haritanın tamamında gösterilen derinliği ayarlar. Varsayılan 3. düzeydir. |
| Ada göre filtreleme | Geçerli düzeydeki öğeleri filtreler. |
| Öğeye sağ tıklama | Öğeyi Dosya Gezgini’nde gösterin, tam yolunu kopyalayın veya onaydan sonra Geri Dönüşüm Kutusu’na taşıyın. |

**Boş alanı göster** açıldığında boş ve okunamayan alanlar dallar genişletilse bile genel derinlik sınırına kadar gösterilir. **Filtre** ikinci satırı açar. Enter ile kapatın veya × ile temizleyin. **Hakkında ve lisanslar** sağ alttadır. Okunmamış alan, gösterim eşiğine ulaştığında tahmin olarak görüntülenir. Taramanın kendisi salt okunurdur.

## Kaynaktan derleme

Windows’a **Rust 1.85.1 veya daha yeni bir sürümünü** ve uygun Windows x64 araç zincirini yükleyin, ardından depo kökünde şu komutları çalıştırın:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Çalıştırılabilir dosya `target/release/rustsizesniffer.exe` konumunda oluşturulur. GNU hedefi için uyumlu bir MinGW-w64 birleştiricisi de kurun.

## Proje hakkında

Arayüz SpaceSniffer ve TDP x-Ray Lite’tan esinlenmiştir. Kodun çoğu yapay zekâ ile üretilmiştir.

[Tam kullanım kılavuzu](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Üçüncü taraf bildirimleri](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Projenin özgün içeriği için [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) lisanslarından birini seçebilirsiniz.
