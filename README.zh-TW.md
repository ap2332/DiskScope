# DiskScope

[English](README.md) · **繁體中文（台灣）** · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

DiskScope 是以 Rust 開發的 Windows 磁碟空間分析工具。它用互動式矩形圖顯示檔案與資料夾的大小，方便找出最佔空間的項目。

<img width="1917" height="1020" alt="圖片" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**下載 DiskScope 0.12.0（Windows x64）**](https://github.com/ap2332/DiskScope/releases/download/v0.12.0/DiskScope-0.12.0.exe)

## 快速開始

用工具列最左側的選單切換 15 種語言。首次開啟時會跟隨 Windows 顯示語言，之後會記住你的選擇。

1. 開啟 `DiskScope-0.12.0.exe`。
2. 點選工具列上的 **選擇掃描位置…**。
3. 選取磁碟機或資料夾，再按 **掃描**。

## 怎麼看圖表

暖色方塊代表資料夾，藍色方塊代表檔案。方塊越大，代表該項目的邏輯大小越大。

選擇 **圓餅圖**，從內圈往外看每一層資料夾。扇區角度代表該項目占圖中總容量的比例。移入滑鼠查看詳情，雙擊資料夾放大，點中心返回上一層。

右上角路徑選單只列出掃描起點到目前位置的各層資料夾，每列顯示一個名稱。點選即可返回該層。

**最上層** 可回到掃描起點。篩選時會隱藏可用空間與未讀取空間，清空篩選後恢復原設定。開啟 **平衡模式** 可讓兩種圖表中的小項目更容易辨識，容量與百分比仍按實際大小顯示。

| 操作 | 效果 |
| --- | --- |
| 單擊資料夾 | 在原位置展開下一層。切換到另一條分支時，先前的局部展開會收起。 |
| 雙擊資料夾 | 放大該資料夾。按 **上一層** 或路徑下拉選單可以返回。 |
| **−** / **+** | 調整全圖顯示深度，預設為第 3 層。 |
| 依名稱篩選 | 篩選目前這一層的項目。 |
| 右鍵點選項目 | 在檔案總管定位、複製完整路徑，或經確認後移至回收筒。 |

「可用/未讀取空間」統一控制兩種空間，區塊會跨越所有顯示層。點「篩選」展開第二列，按 Enter 收合，按 × 清空。右下角「關於與授權」可查看專案與字型授權。 未讀取空間達顯示門檻時會以估計值呈現。掃描本身只讀取資料。

## 從原始碼建置

在 Windows 安裝 **Rust 1.85.1 或更新版本**與對應的 Windows x64 工具鏈，然後在儲存庫根目錄執行：

```powershell
cargo build --locked --release
cargo test --locked --release
```

建置後可在 `target/release/diskscope.exe` 找到執行檔。若使用 GNU 目標，請另外準備相容的 MinGW-w64 組譯器。

## 關於專案

介面設計受 SpaceSniffer 與 TDP x-Ray Lite 啟發，多數程式碼由 AI 生成。

[完整使用說明](使用說明.txt) · [專案授權](LICENSE.md) · [第三方授權](THIRD-PARTY-NOTICES.txt) · [Google Sans & Noto Sans (OFL)](fonts/README.md)
