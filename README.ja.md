# DiskScope

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · **日本語** · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

DiskScope は Rust で開発した Windows 向けディスク容量分析ツールです。インタラクティブなツリーマップにファイルやフォルダーのサイズを表示し、容量を多く使っている項目を簡単に見つけられます。

<img width="1917" height="1020" alt="DiskScope のスクリーンショット" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**DiskScope 0.11.0 をダウンロード（Windows x64）**](https://github.com/ap2332/DiskScope/releases/download/v0.11.0/DiskScope-0.11.0.exe)

## クイックスタート

ツールバー左端のメニューで15言語を切り替えられます。初回は対応する Windows の表示言語が使われ、変更すると選択が保存されます。

1. `DiskScope-0.11.0.exe` を開きます。
2. ツールバーの **スキャン先を選択…**をクリックします。
3. ドライブまたはフォルダーを選び、**スキャン**をクリックします。

## グラフの見方

暖色の四角はフォルダー、青色の四角はファイルを示します。四角が大きいほど、項目の論理サイズが大きくなります。

**円グラフ** では内側から順に各階層を表示します。扇形の角度は表示総量に対する割合です。マウスを合わせて詳細を確認し、ダブルクリックでフォルダーを拡大、中央をクリックして上の階層に戻ります。

右上のパスメニューにはスキャンの起点から現在のフォルダーまで、各階層の名前だけが並びます。選択するとその階層に戻れます。

**最上位** でスキャンの起点に戻ります。絞り込み中は空き容量と未読込領域を非表示にします。**対数表示** では両方のグラフで小さな項目が見やすくなり、容量と割合は実際の値のままです。

| 操作 | 結果 |
| --- | --- |
| フォルダーをクリック | その場で次の階層を展開します。別の枝に切り替えると、前に部分展開した枝は折りたたまれます。 |
| フォルダーをダブルクリック | フォルダーを拡大表示します。**上へ**またはパスバーで戻れます。 |
| **浅く**／**深く** | ツリーマップ全体の表示階層を調整します。既定は第 3 階層です。 |
| 名前で絞り込む | 現在の階層にある項目を絞り込みます。 |
| 項目を右クリック | エクスプローラーで表示、フルパスのコピー、確認後のごみ箱への移動ができます。 |

空き容量と未読み取り領域の表示は個別に切り替えられます。未読み取り領域が表示しきい値に達すると、推定値で表示されます。スキャン自体は読み取り専用です。

## ソースからビルド

Windows に **Rust 1.85.1 以降**と対応する Windows x64 ツールチェーンをインストールしてから、リポジトリのルートで次を実行します。

```powershell
cargo build --locked --release
cargo test --locked --release
```

実行ファイルは `target/release/diskscope.exe` に生成されます。GNU ターゲットを使う場合は、互換性のある MinGW-w64 アセンブラーも用意してください。

## プロジェクトについて

インターフェイスは SpaceSniffer と TDP x-Ray Lite に着想を得ています。コードの大半は AI で生成しました。

[詳しい使い方](使用說明.txt) · [プロジェクトのライセンス](LICENSE.md) · [サードパーティーのライセンス](THIRD-PARTY-NOTICES.txt) · [Google Sans & Noto Sans (OFL)](fonts/README.md)
