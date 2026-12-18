<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · **繁體中文 (台灣)** · [简体中文 (中国)](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer 是一款輕量、免安裝的 Windows 磁碟空間分析工具。掃描磁碟機或資料夾後，你可以透過互動圖表，快速找出最佔空間的檔案和資料夾。

[**下載 RustSizeSniffer 1.1.7 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.7/RustSizeSniffer-1.1.7.exe)

## ⚠️ 如果 Windows SmartScreen 警告你無法開啟此 App

> [!WARNING]
> **安全提醒**　請先確認檔案來自本專案的 [GitHub 官方 Releases 頁面](https://github.com/ap2332/RustSizeSniffer/releases/latest)。
>
> 確認來源後，請點擊 **「更多資訊」→「仍要執行」**。
>
> 此警告是因為 App 尚未取得數位簽章。我實在負擔不起每年約 300 美元 (約新台幣 10,000 元)的簽章費用。感謝你的理解與支持！

| 矩形圖 | 圓餅圖 |
| :---: | :---: |
| [![矩形圖](assets/screenshots/zh-TW/treemap.png)](assets/screenshots/zh-TW/treemap.png) | [![圓餅圖](assets/screenshots/zh-TW/sunburst.png)](assets/screenshots/zh-TW/sunburst.png) |

掃描整個 NTFS 磁碟機且權限足夠時，會優先讀取主檔案表 (MFT)。掃描資料夾、權限不足或格式不支援時，會自動改用一般目錄掃描。

> [!TIP]
> 一個幾乎沒什麼用的小建議：以系統管理員身分執行，掃描時間可能縮短約 3 秒 (沒錯，就是 3 秒)。

在[同一磁碟的兩次測試](BENCHMARK.md)中，RustSizeSniffer 以系統管理員身分使用 MFT，2.151 秒完成掃描。SpaceSniffer 以一般權限掃描約 230.6 秒後報錯，未能完成。等到報錯的時間**至少是 MFT 掃描耗時的 100 倍**。

## 快速開始

用工具列最左側的選單切換 15 種語言。首次開啟時會跟隨 Windows 顯示語言，之後會記住你的選擇。

1. 開啟 `RustSizeSniffer-1.1.7.exe`。
2. 點選工具列上的 **選擇掃描位置…**。
3. 選取磁碟機或資料夾，再按 **掃描**。

## 怎麼看圖表

暖色方塊代表資料夾，藍色方塊代表檔案。方塊越大，代表該項目的邏輯大小越大。

選擇 **圓餅圖**，從內圈往外看每一層資料夾。扇區角度代表該項目占圖中總容量的比例。移入滑鼠查看詳情，雙擊資料夾時，扇區會移到圓心並保留原色，子項目在外圈展開。點圓心返回上一層。

右上角路徑選單只列出掃描起點到目前位置的各層資料夾，每列顯示一個名稱。點選即可返回該層。

**最上層** 可回到掃描起點。篩選時會隱藏可用空間與未讀取空間，清空篩選後恢復原設定。開啟 **平方根模式** 後，矩形面積和扇區角度會依容量的平方根分配，讓小項目更容易辨識。容量與百分比仍按實際大小顯示。

| 操作 | 效果 |
| --- | --- |
| 單擊資料夾 | 立即選取，約 0.3 秒後在原位置展開下一層。切換到另一條分支時，先前的局部展開會收起。 |
| 雙擊資料夾 | 放大該資料夾。按 **上一層** 或路徑下拉選單可以返回。 |
| **−** / **+** | 調整全圖顯示深度，預設為第 3 層。 |
| 依名稱篩選 | 篩選目前這一層的項目。 |
| 右鍵點選項目 | 在檔案總管定位、複製完整路徑，或經確認後移至回收筒。 |

「顯示可用空間」按鈕同時控制可用空間與未讀取空間，圓餅圖中的兩個區塊只延伸到全域設定的層數，單擊展開分支不會讓它們加高。點「篩選」展開第二列，按 Enter 收合，按 × 清空。右下角「關於與授權」可查看完整的專案、第三方與字型授權。 未讀取空間達顯示門檻時會以估計值呈現。掃描本身只讀取資料。

## 從原始碼建置

在 Windows 安裝 **Rust 1.85.1 或更新版本**與對應的 Windows x64 工具鏈，然後在儲存庫根目錄執行：

```powershell
cargo build --locked --release
cargo test --locked --release
```

建置後可在 `target/release/rustsizesniffer.exe` 找到執行檔。若使用 GNU 目標，請另外準備相容的 MinGW-w64 組譯器。

## 關於專案

介面設計受 SpaceSniffer 與 TDP x-Ray Lite 啟發，多數程式碼由 AI 生成。

[完整使用說明](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [第三方授權](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

本專案的原創內容採雙授權，可擇一使用：[MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md)。
