<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文 (台灣)](README.zh-TW.md) · **简体中文 (中国)** · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer 是一款轻量、免安装的 Windows 磁盘空间分析工具。扫描磁盘或文件夹后，你可以通过交互式图表快速找出占用空间最多的文件和文件夹。

[**下载 RustSizeSniffer 1.1.7 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.7/RustSizeSniffer-1.1.7.exe)

## ⚠️ 如果 Windows SmartScreen 警告你无法打开此应用

> [!WARNING]
> **安全提醒：** 运行前，请确认下载的是本项目 [GitHub 官方发布页](https://github.com/ap2332/RustSizeSniffer/releases/latest)提供的版本。
>
> 确认来源后，请点击 **“更多信息”→“仍要运行”**。
>
> 应用尚未取得数字签名。我实在负担不起每年约 300 美元 (约合人民币 2,020 元)的签名费用。感谢你的理解与支持！

| 矩形树图 | 旭日图 |
| :---: | :---: |
| [![矩形树图](assets/screenshots/zh-CN/treemap.png)](assets/screenshots/zh-CN/treemap.png) | [![旭日图](assets/screenshots/zh-CN/sunburst.png)](assets/screenshots/zh-CN/sunburst.png) |

扫描整个 NTFS 驱动器且权限足够时，优先读取主文件表 (MFT)。其他情况自动使用目录扫描。

> [!TIP]
> 一个几乎没什么用的小建议：以管理员身份运行，扫描时间可能缩短约 3 秒 (没错，就是 3 秒)。

在[同一磁盘的两次测试](BENCHMARK.md)中，RustSizeSniffer 以管理员身份使用 MFT，2.151 秒完成扫描。SpaceSniffer 以普通权限扫描约 230.6 秒后报错，未能完成。等待报错的时间**至少是 MFT 扫描耗时的 100 倍**。

## 快速入门

使用工具栏最左侧的菜单切换 15 种语言。初次启动时默认使用 Windows 显示语言，之后会记住你的选择。

1. 打开 `RustSizeSniffer-1.1.7.exe`。
2. 在工具栏点击 **选择扫描位置…**。
3. 选择驱动器或文件夹，再点击 **扫描**。

## 如何阅读图表

暖色方块表示文件夹，蓝色方块表示文件。方块越大，项目的逻辑大小越大。

选择 **饼图**，从内向外查看各层文件夹。扇区角度表示占图中总容量的比例。悬停查看详情。双击文件夹时，扇区会移到圆心并保留原色，子项在外圈展开。点击圆心返回上一级。

右上角路径菜单仅列出扫描起点到当前位置的各级文件夹，每行显示一个名称。点击即可返回该级。

**最顶层** 返回扫描起点。筛选时隐藏可用空间和未读取空间，清空筛选后恢复原设置。**平方根模式** 让两种图表中的小项目更醒目，容量与百分比仍按实际大小显示。

| 操作 | 效果 |
| --- | --- |
| 单击文件夹 | 立即选中，约 0.3 秒后在原位展开下一层。切换到另一分支时，之前局部展开的分支会收起。 |
| 双击文件夹 | 放大该文件夹。点击 **上一级**或路径下拉菜单可以返回。 |
| **−** / **+** | 调整整张图的显示深度，默认显示到第 3 层。 |
| 按名称筛选 | 筛选当前层的项目。 |
| 右键单击项目 | 在文件资源管理器中定位、复制完整路径，或确认后移入回收站。 |

“显示可用空间”按钮同时控制可用空间与未读取空间，扇区仅延伸到全局设定的层数，不随分支展开而增加。点击“筛选”展开第二行，按 Enter 收起，按 × 清空。右下角可查看“关于与许可”。 未读取空间达到显示阈值时会以估计值呈现。扫描本身是只读的。

## 从源码构建

在 Windows 上安装 **Rust 1.85.1 或更高版本**及相应的 Windows x64 工具链，然后在仓库根目录运行：

```powershell
cargo build --locked --release
cargo test --locked --release
```

生成的可执行文件位于 `target/release/rustsizesniffer.exe`。如果使用 GNU 目标，请另外安装兼容的 MinGW-w64 汇编器。

## 关于项目

界面设计受 SpaceSniffer 和 TDP x-Ray Lite 启发，大部分代码由 AI 生成。

[完整使用说明](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [第三方许可证声明](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

本项目的原创内容采用双重许可，你可以任选其一：[MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md)。
