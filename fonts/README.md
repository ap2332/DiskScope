# RustSizeSniffer fonts

RustSizeSniffer bundles [Google Sans](https://fonts.google.com/specimen/Google+Sans) as its primary UI font. The [original variable font](https://github.com/google/fonts/tree/main/ofl/googlesans) is included unchanged under the [SIL Open Font License 1.1](GoogleSans-OFL.txt).

For characters missing from the primary font, RustSizeSniffer also uses installed Windows fonts and offline UI subsets served by the Google Fonts CSS API using the `text` parameter.

| Family | License |
| --- | --- |
| [Noto Sans TC](https://fonts.google.com/specimen/Noto+Sans+TC) | [OFL](notosanstc-OFL.txt) |
| [Noto Sans SC](https://fonts.google.com/specimen/Noto+Sans+SC) | [OFL](notosanssc-OFL.txt) |
| [Noto Sans JP](https://fonts.google.com/specimen/Noto+Sans+JP) | [OFL](notosansjp-OFL.txt) |
| [Noto Sans KR](https://fonts.google.com/specimen/Noto+Sans+KR) | [OFL](notosanskr-OFL.txt) |
| [Noto Sans Arabic](https://fonts.google.com/specimen/Noto+Sans+Arabic) | [OFL](notosansarabic-OFL.txt) |

The app makes no network requests for fonts. Open **About & licenses** at the bottom right for license texts. File names containing characters beyond the bundled coverage depend on installed fonts.

When changing translations, run `cargo test --locked --release --bin rustsizesniffer fonts_cover` to check the labels with and without system fonts.

The wordmark uses [BBH Bartle](https://fonts.google.com/specimen/BBH+Bartle) ([OFL 1.1](BBHBartle-OFL.txt)). Only the rendered wordmark is included.
