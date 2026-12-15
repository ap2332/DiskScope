<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · **日本語** · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer は Rust で開発した Windows 向けディスク容量分析ツールです。インタラクティブなツリーマップにファイルやフォルダーのサイズを表示し、容量を多く使っている項目を簡単に見つけられます。

[**RustSizeSniffer 1.1.2 をダウンロード（Windows x64）**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Windows SmartScreen でアプリを開けない場合

> [!WARNING]
> **安全のために** 実行前に、[公式 GitHub Releases](https://github.com/ap2332/RustSizeSniffer/releases/latest) からダウンロードしたファイルであることを確認してください。
>
> **「詳細情報」→「実行」を選択します。**
>
> このアプリは未署名です。年間約 300 米ドル（約 48,800 円）の署名費用を負担できないためです。 ご理解とご支援に感謝します。

| ツリーマップ | サンバースト |
| :---: | :---: |
| [![ツリーマップ](assets/screenshots/ja/treemap.png)](assets/screenshots/ja/treemap.png) | [![サンバースト](assets/screenshots/ja/sunburst.png)](assets/screenshots/ja/sunburst.png) |

十分な権限で NTFS ドライブ全体をスキャンすると、マスターファイルテーブル（MFT）を読み取ります。それ以外は自動でフォルダーを走査します。

> [!TIP]
> あまり役に立たないヒント：管理者としてスキャンすると、約3秒（そう、たったの3秒）短縮できます。

[同じドライブで別々に測定](BENCHMARK.md)したところ、RustSizeSniffer は管理者権限で MFT スキャンを 2.151 秒で完了しました。通常権限の SpaceSniffer は約 230.6 秒後にエラーが発生し、完了しませんでした。エラーまでの時間は MFT スキャンの **100 倍以上**でした。

## クイックスタート

ツールバー左端のメニューで15言語を切り替えられます。初回は対応する Windows の表示言語が使われ、変更すると選択が保存されます。

1. `RustSizeSniffer-1.1.2.exe` を開きます。
2. ツールバーの **スキャン先を選択…**をクリックします。
3. ドライブまたはフォルダーを選び、**スキャン**をクリックします。

## グラフの見方

暖色の四角はフォルダー、青色の四角はファイルを示します。四角が大きいほど、項目の論理サイズが大きくなります。

**円グラフ** では内側から順に各階層を表示します。扇形の角度は表示総量に対する割合です。マウスを合わせると詳細が表示されます。フォルダーをダブルクリックすると、扇形が元の色のまま中央に移動し、外側のリングに中身が表示されます。中央をクリックすると上の階層に戻ります。

右上のパスメニューにはスキャンの起点から現在のフォルダーまで、各階層の名前だけが並びます。選択するとその階層に戻れます。

**最上位** でスキャンの起点に戻ります。絞り込み中は空き容量と未読込領域を非表示にします。**平方根表示** では両方のグラフで小さな項目が見やすくなり、容量と割合は実際の値のままです。

| 操作 | 結果 |
| --- | --- |
| フォルダーをクリック | すぐに選択し、約 0.3 秒後にその場で次の階層を展開します。別の枝に切り替えると、前に部分展開した枝は折りたたまれます。 |
| フォルダーをダブルクリック | フォルダーを拡大表示します。**上へ**またはパスバーで戻れます。 |
| **−** / **+** | ツリーマップ全体の表示階層を調整します。既定は第 3 階層です。 |
| 名前で絞り込む | 現在の階層にある項目を絞り込みます。 |
| 項目を右クリック | エクスプローラーで表示、フルパスのコピー、確認後のごみ箱への移動ができます。 |

「空き容量を表示」で空き容量と未読込領域を一括で切り替え、個別の展開にかかわらず全体設定の階層まで表示します。**絞り込み** で2行目を開き、Enter で閉じ、× で入力を消去します。右下の **情報とライセンス** からライセンスを確認できます。 未読み取り領域が表示しきい値に達すると、推定値で表示されます。スキャン自体は読み取り専用です。

## ソースからビルド

Windows に **Rust 1.85.1 以降**と対応する Windows x64 ツールチェーンをインストールしてから、リポジトリのルートで次を実行します。

```powershell
cargo build --locked --release
cargo test --locked --release
```

実行ファイルは `target/release/rustsizesniffer.exe` に生成されます。GNU ターゲットを使う場合は、互換性のある MinGW-w64 アセンブラーも用意してください。

## プロジェクトについて

インターフェイスは SpaceSniffer と TDP x-Ray Lite に着想を得ています。コードの大半は AI で生成しました。

[詳しい使い方](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [サードパーティーのライセンス](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

このプロジェクトのオリジナル部分は、[MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) のいずれかを選んで利用できます。
