<h1><img src="assets/logo.svg" alt="RustSizeSniffer" width="500"></h1>

[English](README.md) · [繁體中文（台灣）](README.zh-TW.md) · [简体中文（中国）](README.zh-CN.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **한국어** · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [العربية](README.ar.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [Türkçe](README.tr.md)

RustSizeSniffer는 Rust로 개발한 Windows용 디스크 공간 분석 도구입니다. 대화형 트리맵에 파일과 폴더의 크기를 표시하여 공간을 많이 차지하는 항목을 쉽게 찾을 수 있습니다.

[**RustSizeSniffer 1.1.2 내려받기(Windows x64)**](https://github.com/ap2332/RustSizeSniffer/releases/download/v1.1.2/RustSizeSniffer-1.1.2.exe)

## ⚠️ Windows SmartScreen이 앱 실행을 차단하는 경우

> [!WARNING]
> **보안 안내** 실행 전에 [공식 GitHub 릴리스](https://github.com/ap2332/RustSizeSniffer/releases/latest)에서 받은 파일인지 확인하세요.
>
> **‘추가 정보’ → ‘실행’을 선택하세요.**
>
> 앱에 디지털 서명이 없습니다. 매년 약 미화 300달러(약 40만 원)의 서명 비용을 감당하기 어렵습니다. 이해와 지원에 감사드립니다!

| 트리맵 | 선버스트 |
| :---: | :---: |
| [![트리맵](assets/screenshots/ko/treemap.png)](assets/screenshots/ko/treemap.png) | [![선버스트](assets/screenshots/ko/sunburst.png)](assets/screenshots/ko/sunburst.png) |

권한이 있으면 NTFS 드라이브 전체 검사 시 마스터 파일 테이블(MFT)을 읽습니다. 그 외에는 자동으로 디렉터리를 탐색합니다.

> [!TIP]
> 별로 쓸모없는 팁: 관리자 권한으로 검사하면 약 3초(네, 딱 3초)를 아낄 수 있습니다.

[같은 드라이브에서 별도로 테스트](BENCHMARK.md)한 결과 RustSizeSniffer는 관리자 권한으로 MFT 검사를 2.151초 만에 마쳤습니다. 일반 권한으로 실행한 SpaceSniffer는 약 230.6초 후 오류가 발생해 검사를 마치지 못했습니다. 오류가 나타나기까지 걸린 시간은 MFT 검사 시간의 **최소 100배**였습니다.

## 빠른 시작

도구 모음 왼쪽 메뉴에서 15개 언어 중 하나를 선택하세요. 처음에는 지원되는 Windows 표시 언어를 사용하며 이후에는 선택한 언어를 기억합니다.

1. `RustSizeSniffer-1.1.2.exe`를 엽니다.
2. 도구 모음에서 **검사 위치 선택…**을 클릭합니다.
3. 드라이브나 폴더를 선택한 뒤 **검사**을 클릭합니다.

## 차트 읽는 법

따뜻한 색의 사각형은 폴더, 파란 사각형은 파일을 뜻합니다. 사각형이 클수록 항목의 논리적 크기가 큽니다.

**원형 차트**에서는 안쪽부터 한 단계씩 표시됩니다. 각도는 표시된 전체 용량에서 차지하는 비율입니다. 마우스를 올리면 세부 정보가 표시됩니다. 폴더를 두 번 클릭하면 해당 부채꼴이 원래 색을 유지한 채 가운데로 이동하고 바깥쪽 고리에 폴더 내용이 표시됩니다. 가운데를 클릭하면 상위 폴더로 돌아갑니다.

오른쪽 위 경로 메뉴에는 검사 시작 위치부터 현재 폴더까지 단계별 폴더 이름만 표시됩니다. 원하는 단계를 선택하면 해당 위치로 돌아갑니다.

**최상위**를 누르면 검사 시작 위치로 돌아갑니다. 필터를 적용하면 여유 공간과 읽지 못한 공간이 숨겨집니다. **제곱근 모드**는 두 차트에서 작은 항목을 더 잘 보이게 하며 크기와 백분율은 그대로 유지됩니다.

| 동작 | 결과 |
| --- | --- |
| 폴더 한 번 클릭 | 즉시 선택하고 약 0.3초 후에 그 자리에서 다음 단계를 펼칩니다. 다른 분기로 옮기면 앞서 펼친 분기는 접힙니다. |
| 폴더 두 번 클릭 | 폴더를 확대합니다. **위로** 또는 경로 표시줄을 눌러 돌아갑니다. |
| **−** / **+** | 전체 트리맵의 표시 깊이를 조정합니다. 기본값은 3단계입니다. |
| 이름으로 필터링 | 현재 단계의 항목을 필터링합니다. |
| 항목을 마우스 오른쪽 버튼으로 클릭 | 파일 탐색기에서 위치를 열거나 전체 경로를 복사할 수 있으며, 확인 후 휴지통으로 보낼 수 있습니다. |

**여유 공간 표시**를 켜면 여유 공간과 미확인 공간은 개별 확장과 관계없이 전체 설정 깊이까지만 표시됩니다. **필터**로 두 번째 줄을 열고 Enter로 접거나 ×로 지우세요. 오른쪽 아래에 **정보 및 라이선스**가 있습니다. 읽지 못한 공간이 표시 기준에 도달하면 추정치로 표시합니다. 스캔 자체는 읽기 전용입니다.

## 소스에서 빌드

Windows에 **Rust 1.85.1 이상**과 해당 Windows x64 도구 체인을 설치하고 저장소 루트에서 다음을 실행합니다.

```powershell
cargo build --locked --release
cargo test --locked --release
```

실행 파일은 `target/release/rustsizesniffer.exe`에 생성됩니다. GNU 대상을 사용할 경우 호환되는 MinGW-w64 어셈블러도 준비하세요.

## 프로젝트 소개

인터페이스는 SpaceSniffer와 TDP x-Ray Lite에서 영감을 받았습니다. 코드의 대부분은 AI로 생성했습니다.

[전체 사용 설명서](使用說明.txt) · [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) · [타사 라이선스 고지](THIRD-PARTY-NOTICES.txt) · [BBH Bartle, Google Sans & Noto Sans (OFL)](fonts/README.md)

프로젝트의 자체 제작 부분에는 [MIT-0](LICENSE-mit-0.md) OR [0BSD](LICENSE-0bsd.md) 중 하나를 선택해 적용할 수 있습니다.
