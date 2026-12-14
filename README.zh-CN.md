# DiskScope

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · **简体中文（中国）** · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

DiskScope 是用 Rust 开发的 Windows 磁盘空间分析工具。它用交互式矩形树图显示文件和文件夹的大小，方便找出占用空间最多的项目。

<img width="1917" height="1020" alt="DiskScope 截图" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**下载 DiskScope 0.12.0（Windows x64）**](https://github.com/ap2332/DiskScope/releases/download/v0.12.0/DiskScope-0.12.0.exe)

## 快速入门

使用工具栏最左侧的菜单切换 15 种语言。初次启动时默认使用 Windows 显示语言，之后会记住你的选择。

1. 打开 `DiskScope-0.12.0.exe`。
2. 在工具栏点击 **选择扫描位置…**。
3. 选择驱动器或文件夹，再点击 **扫描**。

## 如何阅读图表

暖色方块表示文件夹，蓝色方块表示文件。方块越大，项目的逻辑大小越大。

选择 **饼图**，从内向外查看各层文件夹。扇区角度表示占图中总容量的比例。悬停查看详情，双击文件夹放大，点击中心返回上一级。

右上角路径菜单仅列出扫描起点到当前位置的各级文件夹，每行显示一个名称。点击即可返回该级。

**最顶层** 返回扫描起点。筛选时隐藏可用空间和未读取空间，清空筛选后恢复原设置。**平衡模式** 让两种图表中的小项目更醒目，容量与百分比仍按实际大小显示。

| 操作 | 效果 |
| --- | --- |
| 单击文件夹 | 在原位展开下一层。切换到另一分支时，之前局部展开的分支会收起。 |
| 双击文件夹 | 放大该文件夹。点击 **上一级**或路径下拉菜单可以返回。 |
| **−** / **+** | 调整整张图的显示深度，默认显示到第 3 层。 |
| 按名称筛选 | 筛选当前层的项目。 |
| 右键单击项目 | 在文件资源管理器中定位、复制完整路径，或确认后移入回收站。 |

“可用/未读取空间”同时控制两种空间，区块跨越所有显示层。点击“筛选”展开第二行，按 Enter 收起，按 × 清空。右下角可查看“关于与许可”。 未读取空间达到显示阈值时会以估计值呈现。扫描本身是只读的。

## 从源码构建

在 Windows 上安装 **Rust 1.85.1 或更高版本**及相应的 Windows x64 工具链，然后在仓库根目录运行：

```powershell
cargo build --locked --release
cargo test --locked --release
```

生成的可执行文件位于 `target/release/diskscope.exe`。如果使用 GNU 目标，请另外安装兼容的 MinGW-w64 汇编器。

## 关于项目

界面设计受 SpaceSniffer 和 TDP x-Ray Lite 启发，大部分代码由 AI 生成。

[完整使用说明](使用說明.txt) · [项目许可证](LICENSE.md) · [第三方许可证声明](THIRD-PARTY-NOTICES.txt) · [Google Sans & Noto Sans (OFL)](fonts/README.md)
