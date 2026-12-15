<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Français** · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer est un analyseur d’espace disque pour Windows écrit en Rust. Sa carte arborescente interactive montre la taille des fichiers et des dossiers pour repérer facilement les éléments les plus volumineux.

[**Télécharger RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Si Windows SmartScreen bloque le démarrage

> [!WARNING]
> **Sécurité** Avant de lancer le fichier, vérifiez qu’il provient des [versions officielles sur GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Cliquez sur **Informations complémentaires** → **Exécuter quand même**.
>
> L’application n’est pas signée. Je ne peux pas assumer les frais de signature d’environ 300 dollars américains (environ 280 €) par an. Merci pour votre compréhension et votre soutien !

| Carte proportionnelle | Diagramme radial |
| :---: | :---: |
| [![Carte proportionnelle](assets/screenshots/fr/treemap.png)](assets/screenshots/fr/treemap.png) | [![Diagramme radial](assets/screenshots/fr/sunburst.png)](assets/screenshots/fr/sunburst.png) |

Avec les droits nécessaires, l’analyse d’un volume NTFS entier lit la table de fichiers principale (MFT). Sinon, l’application parcourt automatiquement les dossiers.

> [!TIP]
> Une astuce presque inutile : lancer l’analyse en tant qu’administrateur peut vous faire gagner environ 3 secondes (oui, 3 secondes entières).

Lors de [tests distincts sur le même disque](BENCHMARK.md), RustSizeSniffer a terminé l’analyse MFT en 2,151 s avec les droits administrateur. Avec des droits standard, SpaceSniffer a signalé une erreur après environ 230,6 s sans terminer. Le délai avant l’erreur a représenté **au moins 100 fois** la durée de l’analyse MFT.

## Démarrage rapide

Le premier menu de la barre d’outils propose 15 langues. RustSizeSniffer utilise la langue de Windows si elle est prise en charge et mémorise votre choix.

1. Ouvrez `RustSizeSniffer-1.1.2.exe`.
2. Dans la barre d’outils, cliquez sur **Choisir un emplacement…**.
3. Sélectionnez un lecteur ou un dossier, puis cliquez sur **Analyser**.

## Lire les graphiques

Les rectangles aux couleurs chaudes représentent les dossiers et les rectangles bleus, les fichiers. Plus un rectangle est grand, plus la taille logique de l’élément est importante.

Choisissez **Anneaux** pour afficher un niveau par anneau. L’angle indique la part du total affiché. Survolez un secteur pour voir les détails. Double-cliquez sur un dossier pour déplacer son secteur au centre. Il conserve sa couleur et son contenu apparaît dans les anneaux extérieurs. Cliquez au centre pour remonter.

Le menu du chemin affiche un nom par niveau, du point de départ au dossier actuel. Sélectionnez un niveau pour y revenir.

**Racine** revient au point de départ de l’analyse. Le filtre masque l’espace libre et non lu tant qu’il est actif. **Racine carrée** rend les petits éléments plus visibles dans les deux graphiques sans modifier les tailles ni les pourcentages.

| Action | Résultat |
| --- | --- |
| Cliquer une fois sur un dossier | Sélectionne immédiatement le dossier et le déplie sur place après 0,3 seconde. Lorsque vous passez à une autre branche, la branche précédemment développée se replie. |
| Double-cliquer sur un dossier | Agrandit le dossier. Cliquez sur **Remonter** ou utilisez la barre de chemin pour revenir. |
| **−** / **+** | Ajuste la profondeur affichée sur toute la carte. Le niveau par défaut est 3. |
| Filtrer par nom | Filtre les éléments du niveau actuel. |
| Cliquer avec le bouton droit sur un élément | Localisez-le dans l’Explorateur de fichiers, copiez son chemin complet ou confirmez son envoi dans la Corbeille. |

**Afficher l’espace libre** affiche l’espace libre et non lu jusqu’à la profondeur globale, indépendamment des branches dépliées. **Filtrer** ouvre une seconde ligne. Entrée la replie, × efface le filtre. **À propos et licences** se trouve en bas à droite. Quand l’espace non lu atteint le seuil d’affichage, une estimation est présentée. L’analyse elle-même est en lecture seule.

## Compiler depuis le code source

Installez **Rust 1.85.1 ou ultérieur** et la chaîne d’outils Windows x64 correspondante sous Windows, puis exécutez ces commandes à la racine du dépôt :

```powershell
cargo build --locked --release
cargo test --locked --release
```

L’exécutable est généré dans `target/release/rustsizesniffer.exe`. Pour une cible GNU, procurez-vous également un assembleur MinGW-w64 compatible.

## À propos du projet

L’interface s’inspire de SpaceSniffer et de TDP x-Ray Lite. La plupart du code a été générée par IA.

[Guide complet](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Mentions relatives aux tiers](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

Le contenu original du projet est proposé sous [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md), au choix.
