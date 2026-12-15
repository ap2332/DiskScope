<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · **Deutsch** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer ist ein in Rust geschriebener Speicherplatzanalysator für Windows. Eine interaktive Treemap zeigt die Größe von Dateien und Ordnern, damit große Speicherverbraucher leicht auffallen.

[**RustSizeSniffer 1.1.2 herunterladen (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Wenn Windows SmartScreen den Start verhindert

> [!WARNING]
> **Sicherheitshinweis** Prüfe vor dem Start, ob die Datei aus den [offiziellen GitHub-Releases](https://github.com/ap2332/RustSizeSniffer/releases/latest) stammt.
>
> Wähle **Weitere Informationen** → **Trotzdem ausführen**.
>
> Die App ist nicht signiert. Die jährlichen Kosten von etwa 300 US-Dollar (rund 280 €) kann ich mir nicht leisten. Danke für dein Verständnis und deine Unterstützung!

| Baumkarte | Sonnenstrahlendiagramm |
| :---: | :---: |
| [![Baumkarte](assets/screenshots/de/treemap.png)](assets/screenshots/de/treemap.png) | [![Sonnenstrahlendiagramm](assets/screenshots/de/sunburst.png)](assets/screenshots/de/sunburst.png) |

Bei ausreichenden Rechten liest ein vollständiger NTFS-Scan die Master File Table (MFT). Sonst durchsucht die App automatisch die Verzeichnisse.

> [!TIP]
> Ein fast nutzloser Tipp: Mit Administratorrechten sparst du beim Scannen etwa 3 Sekunden (ja, ganze 3 Sekunden).

Bei [getrennten Tests auf demselben Laufwerk](BENCHMARK.md) schloss RustSizeSniffer den MFT-Scan mit Administratorrechten in 2,151 s ab. SpaceSniffer meldete mit Standardrechten nach etwa 230,6 s einen Fehler und beendete den Scan nicht. Die Wartezeit bis zum Fehler betrug **mindestens das 100-Fache** der MFT-Scanzeit.

## Schnellstart

Im ersten Menü der Symbolleiste stehen 15 Sprachen zur Auswahl. RustSizeSniffer übernimmt anfangs die Windows-Anzeigesprache, sofern unterstützt, und merkt sich deine Wahl.

1. Öffne `RustSizeSniffer-1.1.2.exe`.
2. Klicke in der Symbolleiste auf **Scanort wählen…**.
3. Wähle ein Laufwerk oder einen Ordner und klicke auf **Scannen**.

## Diagramme lesen

Warme Farben stehen für Ordner, blaue für Dateien. Je größer das Rechteck, desto größer die logische Größe des Elements.

Wähle **Ringdiagramm** für einen Ring pro Ebene. Der Winkel zeigt den Anteil am dargestellten Gesamtvolumen. Bewege den Mauszeiger für Details über ein Segment. Ein Doppelklick auf einen Ordner bewegt sein Segment in die Mitte. Es behält seine Farbe und die Inhalte erscheinen in den äußeren Ringen. Klicke in die Mitte, um zurückzukehren.

Das Pfadmenü zeigt vom Scan-Ausgangspunkt bis zum aktuellen Ordner einen Namen pro Ebene. Wähle eine Ebene, um dorthin zurückzukehren.

**Stamm** führt zum Scan-Ausgangspunkt zurück. Ein aktiver Filter blendet freien und ungelesenen Speicher aus. **Quadratwurzel** macht kleine Einträge in beiden Diagrammen besser sichtbar. Größen und Prozentwerte bleiben unverändert.

| Aktion | Ergebnis |
| --- | --- |
| Einfachklick auf einen Ordner | Wählt den Ordner sofort aus und klappt ihn nach 0,3 Sekunden an Ort und Stelle auf. Beim Wechsel zu einem anderen Zweig wird der zuvor aufgeklappte Zweig eingeklappt. |
| Doppelklick auf einen Ordner | Vergrößert den Ordner. Mit **Nach oben** oder der Pfadleiste gelangst du zurück. |
| **−** / **+** | Passt die angezeigte Tiefe der gesamten Treemap an. Standardmäßig wird Ebene 3 angezeigt. |
| Nach Namen filtern | Filtert Elemente der aktuellen Ebene. |
| Rechtsklick auf ein Element | Zeigt das Element im Datei-Explorer an, kopiert den vollständigen Pfad oder verschiebt es nach Bestätigung in den Papierkorb. |

**Freien Speicher anzeigen** steuert freien und ungelesenen Speicher bis zur global festgelegten Tiefe, unabhängig von einzelnen Erweiterungen. **Filter** öffnet eine zweite Zeile. Eingabe klappt sie ein, × löscht den Filter. **Info und Lizenzen** steht unten rechts. Nicht gelesener Speicher wird ab der Anzeigeschwelle als Schätzwert dargestellt. Der Scan liest Daten nur.

## Aus dem Quellcode bauen

Installiere unter Windows **Rust 1.85.1 oder neuer** und die passende Windows-x64-Toolchain. Führe dann im Stammverzeichnis des Repositorys Folgendes aus:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Die ausführbare Datei liegt unter `target/release/rustsizesniffer.exe`. Für ein GNU-Ziel ist zusätzlich ein kompatibler MinGW-w64-Assembler erforderlich.

## Über das Projekt

Die Oberfläche ist von SpaceSniffer und TDP x-Ray Lite inspiriert. Der Großteil des Codes wurde mit KI erzeugt.

[Vollständige Anleitung](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Hinweise zu Drittanbietern](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Die eigenen Projektinhalte stehen wahlweise unter [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md).
