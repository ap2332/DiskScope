<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · **Português (Brasil)** · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

O RustSizeSniffer é um analisador de espaço em disco para Windows escrito em Rust. Seu mapa de árvore interativo mostra o tamanho de arquivos e pastas, facilitando a localização do que mais ocupa espaço.

[**Baixar RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Se o Windows SmartScreen bloquear o aplicativo

> [!WARNING]
> **Segurança** Antes de executar o arquivo, confirme que ele veio das [versões oficiais no GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Clique em **Mais informações** → **Executar assim mesmo**.
>
> O aplicativo não tem assinatura digital. Não consigo arcar com o custo anual de cerca de US$ 300 (cerca de R$ 1.740). Agradeço a compreensão e o apoio!

| Mapa de árvore | Gráfico radial |
| :---: | :---: |
| [![Mapa de árvore](assets/screenshots/pt-BR/treemap.png)](assets/screenshots/pt-BR/treemap.png) | [![Gráfico radial](assets/screenshots/pt-BR/sunburst.png)](assets/screenshots/pt-BR/sunburst.png) |

Com as permissões necessárias, a análise de uma unidade NTFS inteira lê a tabela de arquivos mestre (MFT). Nos demais casos, o aplicativo percorre as pastas automaticamente.

> [!TIP]
> Uma dica quase inútil: analisar como administrador pode economizar cerca de 3 segundos (sim, 3 segundos inteiros).

Em [testes separados na mesma unidade](BENCHMARK.md), o RustSizeSniffer concluiu a análise MFT como administrador em 2,151 s. Com permissões comuns, o SpaceSniffer apresentou um erro após cerca de 230,6 s sem concluir a análise. A espera pelo erro foi **pelo menos 100 vezes** a duração da análise MFT.

## Início rápido

Escolha entre 15 idiomas no primeiro menu da barra de ferramentas. O RustSizeSniffer usa o idioma do Windows quando disponível e salva sua escolha.

1. Abra `RustSizeSniffer-1.1.2.exe`.
2. Na barra de ferramentas, clique em **Escolher local…**.
3. Selecione uma unidade ou pasta e clique em **Analisar**.

## Como ler os gráficos

Retângulos de cores quentes representam pastas; os azuis representam arquivos. Quanto maior o retângulo, maior o tamanho lógico do item.

Selecione **Anéis** para ver um nível por anel. O ângulo indica a proporção do total exibido. Passe o mouse para ver os detalhes. Ao clicar duas vezes em uma pasta, o setor dela vai para o centro e mantém a cor. O conteúdo aparece nos anéis externos. Clique no centro para voltar.

O menu de caminho mostra um nome por nível, da raiz da análise até a pasta atual. Selecione um nível para voltar a ele.

**Raiz** retorna ao início da análise. O filtro oculta o espaço livre e não lido enquanto estiver ativo. **Raiz quadrada** destaca itens pequenos nos dois gráficos sem alterar os tamanhos nem os percentuais.

| Ação | Resultado |
| --- | --- |
| Clique simples em uma pasta | Seleciona a pasta imediatamente e a expande no mesmo lugar após 0,3 segundo. Ao mudar de ramo, o ramo expandido anteriormente é recolhido. |
| Clique duplo em uma pasta | Amplia a pasta. Use **Subir** ou a barra de caminho para voltar. |
| **−** / **+** | Ajusta a profundidade exibida em todo o mapa. O padrão é o nível 3. |
| Filtrar por nome | Filtra os itens do nível atual. |
| Clique com o botão direito em um item | Localize-o no Explorador de Arquivos, copie seu caminho completo ou confirme o envio para a Lixeira. |

**Mostrar espaço livre** mostra o espaço livre e não lido até a profundidade global, sem incluir expansões locais. **Filtrar** abre a segunda linha. Enter recolhe a linha e × limpa o filtro. **Sobre e licenças** fica no canto inferior direito. O espaço não lido é exibido como estimativa quando atinge o limiar de exibição. A verificação é somente leitura.

## Compilar a partir do código-fonte

No Windows, instale **Rust 1.85.1 ou posterior** e a cadeia de ferramentas correspondente para Windows x64. Depois, execute os comandos na raiz do repositório:

```powershell
cargo build --locked --release
cargo test --locked --release
```

O executável fica em `target/release/rustsizesniffer.exe`. Para um alvo GNU, instale também um montador MinGW-w64 compatível.

## Sobre o projeto

A interface foi inspirada no SpaceSniffer e no TDP x-Ray Lite. A maior parte do código foi gerada por IA.

[Guia completo de uso](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Avisos de terceiros](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

O material original do projeto está disponível sob [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md), à sua escolha.
