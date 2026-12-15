<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · **Italiano** · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer è un analizzatore dello spazio su disco per Windows scritto in Rust. La mappa ad albero interattiva mostra le dimensioni di file e cartelle, aiutando a individuare gli elementi che occupano più spazio.

[**Scarica RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Se Windows SmartScreen blocca l’avvio

> [!WARNING]
> **Sicurezza** Prima di avviare il file, verifica che provenga dalle [versioni ufficiali su GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Seleziona **Ulteriori informazioni** → **Esegui comunque**.
>
> L’app non ha una firma digitale. Non posso sostenere la spesa annuale di circa 300 dollari statunitensi (circa 280 €). Grazie per la comprensione e il sostegno!

| Mappa ad albero | Grafico radiale |
| :---: | :---: |
| [![Mappa ad albero](assets/screenshots/it/treemap.png)](assets/screenshots/it/treemap.png) | [![Grafico radiale](assets/screenshots/it/sunburst.png)](assets/screenshots/it/sunburst.png) |

Con i permessi necessari, la scansione di un’intera unità NTFS legge la tabella dei file master (MFT). Negli altri casi vengono esplorate automaticamente le cartelle.

> [!TIP]
> Un consiglio quasi inutile: eseguire la scansione come amministratore può farti risparmiare circa 3 secondi (sì, ben 3 secondi).

In [prove separate sulla stessa unità](BENCHMARK.md), RustSizeSniffer ha completato la scansione MFT come amministratore in 2,151 s. Con permessi standard, SpaceSniffer ha segnalato un errore dopo circa 230,6 s senza completare la scansione. L’attesa prima dell’errore è stata **almeno 100 volte** la durata della scansione MFT.

## Avvio rapido

Il primo menu della barra degli strumenti offre 15 lingue. RustSizeSniffer usa la lingua di Windows se supportata e ricorda la scelta.

1. Apri `RustSizeSniffer-1.1.2.exe`.
2. Nella barra degli strumenti fai clic su **Scegli percorso…**.
3. Scegli un’unità o una cartella e fai clic su **Analizza**.

## Come leggere i grafici

I rettangoli dai colori caldi corrispondono alle cartelle, quelli blu ai file. Più è grande il rettangolo, maggiore è la dimensione logica dell’elemento.

Scegli **Anelli** per vedere un livello per anello. L’angolo indica la quota del totale visualizzato. Passa il mouse per vedere i dettagli. Con un doppio clic su una cartella, il suo settore si sposta al centro mantenendo il colore. Il contenuto appare negli anelli esterni. Fai clic al centro per tornare indietro.

Il menu del percorso mostra un nome per livello, dalla radice dell’analisi alla cartella attuale. Seleziona un livello per tornarvi.

**Radice** torna al punto di partenza dell’analisi. Il filtro attivo nasconde lo spazio libero e non letto. **Radice quadrata** rende più visibili gli elementi piccoli in entrambi i grafici senza cambiare dimensioni e percentuali.

| Azione | Risultato |
| --- | --- |
| Clic singolo su una cartella | Seleziona subito la cartella e la espande sul posto dopo 0,3 secondi. Passando a un altro ramo, si richiude quello precedentemente espanso. |
| Doppio clic su una cartella | Ingrandisce la cartella. Usa **Su** o la barra del percorso per tornare indietro. |
| **−** / **+** | Regola la profondità mostrata nell’intera mappa. L’impostazione predefinita è il livello 3. |
| Filtra per nome | Filtra gli elementi del livello corrente. |
| Clic destro su un elemento | Mostra l’elemento in Esplora file, copia il percorso completo o sposta l’elemento nel Cestino dopo conferma. |

**Mostra spazio libero** mostra lo spazio libero e non letto fino alla profondità globale, senza le espansioni locali. **Filtra** apre una seconda riga. Invio la chiude e × cancella il filtro. **Informazioni e licenze** è in basso a destra. Al raggiungimento della soglia di visualizzazione, lo spazio non letto viene mostrato come stima. L’analisi è di sola lettura.

## Compilare dal codice sorgente

Installa su Windows **Rust 1.85.1 o successivo** e la relativa toolchain per Windows x64, poi esegui questi comandi nella radice del repository:

```powershell
cargo build --locked --release
cargo test --locked --release
```

Il file eseguibile si trova in `target/release/rustsizesniffer.exe`. Per un target GNU, installa anche un assemblatore MinGW-w64 compatibile.

## Informazioni sul progetto

L’interfaccia si ispira a SpaceSniffer e a TDP x-Ray Lite. La maggior parte del codice è stata generata con l’IA.

[Guida completa](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Avvisi di terze parti](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Il materiale originale del progetto è distribuito con [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md), a scelta.
