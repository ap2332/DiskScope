# DiskScope

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · **Português (Brasil)** · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

O DiskScope é um analisador de espaço em disco para Windows escrito em Rust. Seu mapa de árvore interativo mostra o tamanho de arquivos e pastas, facilitando a localização do que mais ocupa espaço.

<img width="1917" height="1020" alt="Captura de tela do DiskScope" src="https://github.com/user-attachments/assets/8f5f018e-6b5e-4007-bc17-e608eb12f84d" />

[**Baixar DiskScope 0.6.0 (Windows x64)**](https://github.com/ap2332/DiskScope/raw/refs/heads/main/downloads/DiskScope-0.6.0.exe)

## Início rápido

1. Abra `DiskScope-0.6.0.exe`.
2. Na barra de ferramentas, clique em **Selecionar local para verificar…** (選擇掃描位置…).
3. Selecione uma unidade ou pasta e clique em **Verificar** (掃描).

## Como ler o mapa de árvore

Retângulos de cores quentes representam pastas; os azuis representam arquivos. Quanto maior o retângulo, maior o tamanho lógico do item.

| Ação | Resultado |
| --- | --- |
| Clique simples em uma pasta | Expande o nível seguinte no mesmo lugar. Ao mudar de ramo, o ramo expandido anteriormente é recolhido. |
| Clique duplo em uma pasta | Amplia a pasta. Use **Subir um nível** (上一層) ou a barra de caminho para voltar. |
| **Menor profundidade** (更淺層) / **Maior profundidade** (更深層) | Ajusta a profundidade exibida em todo o mapa. O padrão é o nível 3. |
| Filtrar por nome | Filtra os itens do nível atual. |
| Clique com o botão direito em um item | Localize-o no Explorador de Arquivos, copie seu caminho completo ou confirme o envio para a Lixeira. |

O espaço livre e o espaço não lido podem ser exibidos ou ocultados separadamente. O espaço não lido é exibido como estimativa quando atinge o limiar de exibição. A verificação é somente leitura.

## Compilar a partir do código-fonte

No Windows, instale **Rust 1.85.1 ou posterior** e a cadeia de ferramentas correspondente para Windows x64. Depois, execute os comandos na raiz do repositório:

```powershell
cargo build --locked --release
cargo test --locked --release
```

O executável fica em `target/release/diskscope.exe`. Para um alvo GNU, instale também um montador MinGW-w64 compatível.

## Sobre o projeto

A interface foi inspirada no SpaceSniffer. A maior parte do código foi gerada por IA.

[Guia completo de uso](使用說明.txt) · [Licença do projeto](LICENSE.md) · [Avisos de terceiros](THIRD-PARTY-NOTICES.txt)
