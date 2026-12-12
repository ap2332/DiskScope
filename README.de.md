# DiskScope

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · **Deutsch** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

DiskScope ist ein in Rust geschriebener Speicherplatzanalysator für Windows. Eine interaktive Treemap zeigt die Größe von Dateien und Ordnern, damit große Speicherverbraucher leicht auffallen.

<img width="1917" height="1020" alt="Screenshot von DiskScope" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**DiskScope 0.6.0 herunterladen (Windows x64)**](https://github.com/ap2332/DiskScope/raw/refs/heads/main/downloads/DiskScope-0.6.0.exe)

## Schnellstart

1. Öffne `DiskScope-0.6.0.exe`.
2. Klicke in der Symbolleiste auf **Scanort auswählen…** (選擇掃描位置…).
3. Wähle ein Laufwerk oder einen Ordner und klicke auf **Scannen** (掃描).

## Die Treemap lesen

Warme Farben stehen für Ordner, blaue für Dateien. Je größer das Rechteck, desto größer die logische Größe des Elements.

| Aktion | Ergebnis |
| --- | --- |
| Einfachklick auf einen Ordner | Klappt die nächste Ebene an Ort und Stelle auf. Beim Wechsel zu einem anderen Zweig wird der zuvor aufgeklappte Zweig eingeklappt. |
| Doppelklick auf einen Ordner | Vergrößert den Ordner. Mit **Eine Ebene nach oben** (上一層) oder der Pfadleiste gelangst du zurück. |
| **Weniger Tiefe** (更淺層) / **Mehr Tiefe** (更深層) | Passt die angezeigte Tiefe der gesamten Treemap an. Standardmäßig wird Ebene 3 angezeigt. |
| Nach Namen filtern | Filtert Elemente der aktuellen Ebene. |
| Rechtsklick auf ein Element | Zeigt das Element im Datei-Explorer an, kopiert den vollständigen Pfad oder verschiebt es nach Bestätigung in den Papierkorb. |

Freier und nicht gelesener Speicher lassen sich getrennt ein- und ausblenden. Nicht gelesener Speicher wird ab der Anzeigeschwelle als Schätzwert dargestellt. Der Scan liest Daten nur.

## Aus dem Quellcode bauen

Installiere unter Windows **Rust 1.85.1 oder neuer** und die passende Windows-x64-Toolchain. Führe dann im Stammverzeichnis des Repositorys Folgendes aus:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Die ausführbare Datei liegt unter `target/release/diskscope.exe`. Für ein GNU-Ziel ist zusätzlich ein kompatibler MinGW-w64-Assembler erforderlich.

## Über das Projekt

Die Oberfläche ist von SpaceSniffer inspiriert. Der Großteil des Codes wurde mit KI erzeugt.

[Vollständige Anleitung](使用說明.txt) · [Projektlizenz](LICENSE.md) · [Hinweise zu Drittanbietern](THIRD-PARTY-NOTICES.txt)
