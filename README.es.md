<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · **Español** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer es un analizador de espacio en disco para Windows escrito en Rust. Su mapa de árbol interactivo muestra el tamaño de archivos y carpetas para localizar lo que más espacio ocupa.

[**Descargar RustSizeSniffer 1.1.2 (Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Si Windows SmartScreen impide abrir la aplicación

> [!WARNING]
> **Seguridad** Antes de ejecutar el archivo, comprueba que procede de las [versiones oficiales de GitHub](https://github.com/ap2332/RustSizeSniffer/releases/latest).
>
> Selecciona **Más información** → **Ejecutar de todas formas**.
>
> La aplicación no tiene firma digital. No puedo asumir el coste anual de unos 300 dólares estadounidenses (unos 280 €). ¡Gracias por tu comprensión y apoyo!

| Mapa de árbol | Gráfico radial |
| :---: | :---: |
| [![Mapa de árbol](assets/screenshots/es/treemap.png)](assets/screenshots/es/treemap.png) | [![Gráfico radial](assets/screenshots/es/sunburst.png)](assets/screenshots/es/sunburst.png) |

Al analizar una unidad NTFS completa con permisos suficientes, se lee la tabla maestra de archivos (MFT). En los demás casos se recorren automáticamente las carpetas.

> [!TIP]
> Un consejo casi inútil: escanear como administrador puede ahorrarte unos 3 segundos (sí, 3 segundos enteros).

En [pruebas separadas en la misma unidad](BENCHMARK.md), RustSizeSniffer completó el análisis MFT como administrador en 2,151 s. Con permisos normales, SpaceSniffer mostró un error tras unos 230,6 s sin terminar. La espera hasta el error fue **al menos 100 veces** la duración del análisis MFT.

## Inicio rápido

El primer menú de la barra permite elegir entre 15 idiomas. RustSizeSniffer usa el idioma de Windows si está disponible y recuerda tu elección.

1. Abre `RustSizeSniffer-1.1.2.exe`.
2. En la barra de herramientas, haz clic en **Elegir ubicación…**.
3. Selecciona una unidad o carpeta y haz clic en **Analizar**.

## Cómo leer los gráficos

Los bloques de colores cálidos representan carpetas y los azules, archivos. Cuanto mayor es el bloque, mayor es el tamaño lógico del elemento.

Elige **Anillos** para ver un nivel por anillo. El ángulo indica la proporción del total mostrado. Pasa el cursor para ver detalles. Al hacer doble clic en una carpeta, su sector se desplaza al centro y conserva su color. El contenido aparece en los anillos exteriores. Pulsa el centro para volver.

El menú de ruta muestra un nombre por nivel desde la raíz del análisis hasta la carpeta actual. Elige un nivel para volver a él.

**Raíz** vuelve al inicio del análisis. El filtro oculta el espacio libre y sin leer hasta que lo borres. **Raíz cuadrada** hace más visibles los elementos pequeños en ambos gráficos sin alterar los tamaños ni los porcentajes.

| Acción | Resultado |
| --- | --- |
| Un clic en una carpeta | Selecciona la carpeta al instante y la expande en el mismo lugar tras 0,3 segundos. Al cambiar de rama, se contrae la que se había expandido. |
| Doble clic en una carpeta | Amplía la carpeta. Pulsa **Subir** o la barra de ruta para volver. |
| **−** / **+** | Ajusta la profundidad mostrada en todo el mapa. El valor predeterminado es el nivel 3. |
| Filtrar por nombre | Filtra los elementos del nivel actual. |
| Clic derecho en un elemento | Localízalo en el Explorador de archivos, copia su ruta completa o envíalo a la Papelera de reciclaje tras confirmarlo. |

**Mostrar espacio libre** muestra el espacio libre y sin leer hasta la profundidad global, sin incluir los niveles expandidos localmente. Pulsa **Filtrar** para abrir una segunda fila, Enter para cerrarla o × para borrar el filtro. **Acerca de y licencias** está abajo a la derecha. Si el espacio sin leer alcanza el umbral de visualización, se muestra como estimación. El análisis solo lee datos.

## Compilar desde el código fuente

Instala **Rust 1.85.1 o posterior** y la cadena de herramientas correspondiente para Windows x64. Luego ejecuta estos comandos desde la raíz del repositorio:

```powershell
cargo build --locked --release
cargo test --locked --release
```

El ejecutable queda en `target/release/rustsizesniffer.exe`. Para un destino GNU, instala también un ensamblador MinGW-w64 compatible.

## Acerca del proyecto

La interfaz está inspirada en SpaceSniffer y TDP x-Ray Lite. La mayor parte del código se generó con IA.

[Guía completa](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [Avisos de terceros](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

El material original del proyecto se ofrece bajo [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md), a tu elección.
