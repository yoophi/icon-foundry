# Icon Foundry

Icon Foundry는 일반 이미지를 macOS 애플리케이션 아이콘 리소스로 변환하는 로컬 Tauri 데스크톱 앱이다. Xcode나 별도의 그래픽 편집기를 열지 않고 이미지 한 장에서 `.icns` 파일과 전체 `.iconset`을 생성한다.

## 제공 기능

- PNG, JPEG, WebP 이미지 입력
- Finder에서 메인 창으로 파일 드래그앤드롭
- 드롭 영역 클릭을 통한 파일 선택
- 선택 이미지 미리보기
- 출력 디렉터리 선택
- 입력 파일명 기반의 출력 번들 이름 자동 생성 및 수정
- macOS 아이콘 안전 영역에 맞춘 자동 크롭, 축소 및 라운드 마스크
- 10가지 해상도의 PNG 아이콘 세트 생성
- macOS 네이티브 `iconutil`을 이용한 `.icns` 생성
- 변환 진행, 성공, 오류 상태 표시
- 동일한 출력 이름으로 다시 변환할 때 기존 결과 갱신

모든 변환은 로컬에서 실행되며 입력 이미지가 외부 서버로 전송되지 않는다.

## 사용자 흐름

```mermaid
flowchart LR
    A[이미지 드래그 또는 선택] --> B[출력 디렉터리 선택]
    B --> C[출력 이름 확인]
    C --> D[Forge macOS icon]
    D --> E[iconset 생성]
    E --> F[ICNS 생성]
```

1. PNG, JPEG 또는 WebP 이미지를 드롭 영역에 놓거나 클릭해서 선택한다.
2. `Select` 버튼으로 결과를 저장할 디렉터리를 지정한다.
3. 자동으로 설정된 번들 이름을 확인하거나 수정한다.
4. `Forge macOS icon`을 누른다.
5. 지정한 디렉터리에서 `.icns`와 `.iconset` 결과를 확인한다.

## 변환 사양

### 입력

| 항목 | 사양 |
| --- | --- |
| 지원 형식 | PNG, JPEG/JPG, WebP |
| 이미지 비율 | 제한 없음 |
| 최소 크기 | 제한하지 않지만 1024×1024 이상 권장 |
| 크롭 기준 | 이미지 중앙을 기준으로 가장 짧은 변에 맞춘 정사각형 크롭 |
| 알파 채널 | PNG/WebP 입력의 알파 채널 유지 |

SVG, GIF, HEIC, TIFF, PSD 파일은 현재 지원하지 않는다.

### 마스터 아이콘

| 항목 | 값 |
| --- | ---: |
| 전체 캔버스 | 1024×1024 px |
| 아이콘 본체 | 824×824 px |
| 투명 여백 | 상하좌우 100 px |
| 라운드 반경 | 185 px |
| 리사이즈 필터 | Lanczos3 |
| 출력 색상 형식 | RGBA PNG |

아이콘 본체는 중앙 크롭된 이미지를 824×824px로 조정한 결과다. 본체 외부는 투명하게 처리되며, 라운드 모서리는 안티앨리어싱된 알파 마스크로 생성된다.

### iconset 출력

| 파일명 | 픽셀 크기 |
| --- | ---: |
| `icon_16x16.png` | 16×16 |
| `icon_16x16@2x.png` | 32×32 |
| `icon_32x32.png` | 32×32 |
| `icon_32x32@2x.png` | 64×64 |
| `icon_128x128.png` | 128×128 |
| `icon_128x128@2x.png` | 256×256 |
| `icon_256x256.png` | 256×256 |
| `icon_256x256@2x.png` | 512×512 |
| `icon_512x512.png` | 512×512 |
| `icon_512x512@2x.png` | 1024×1024 |

각 크기는 완성된 1024px 마스터 아이콘에서 생성되므로 모든 출력에서 투명 여백과 라운드 비율이 동일하게 유지된다.

### 최종 출력

출력 이름을 `My App`으로 지정하면 선택한 디렉터리에 다음 결과가 생성된다.

```text
output/
├── My App.icns
└── My App.iconset/
    ├── icon_16x16.png
    ├── icon_16x16@2x.png
    ├── icon_32x32.png
    ├── icon_32x32@2x.png
    ├── icon_128x128.png
    ├── icon_128x128@2x.png
    ├── icon_256x256.png
    ├── icon_256x256@2x.png
    ├── icon_512x512.png
    └── icon_512x512@2x.png
```

`.icns`는 macOS에 포함된 `/usr/bin/iconutil`로 생성한다. 같은 이름의 `.icns` 파일이나 `.iconset` 디렉터리가 이미 존재하면 새 변환 결과로 교체한다.

출력 이름의 파일 경로 구분자와 특수문자는 `-`로 정규화한다. 문자, 숫자, 공백, `-`, `_`는 유지한다.

## 현재 제약사항

- macOS 전용 앱이다. `.icns` 생성에 macOS의 `iconutil`이 필요하다.
- 한 번에 이미지 한 장만 변환한다.
- 크롭 위치는 항상 중앙이며 사용자가 초점을 이동하거나 확대 비율을 조정할 수 없다.
- 본체 크기, 여백, 라운드 반경은 현재 고정값이다.
- `.icns`와 `.iconset`을 모두 생성하며 출력 종류를 개별 선택할 수 없다.

## 기술 구조

- Tauri 2, Rust
- React 19, TypeScript, Vite
- Feature-Sliced Design 프런트엔드
- Hexagonal Architecture 백엔드
- Storybook 기반 재사용 UI 관리

자세한 내부 구조는 [`docs/architecture.md`](docs/architecture.md), 실행 방법은 [`docs/usage.md`](docs/usage.md)에서 확인할 수 있다.

## 개발 실행

```bash
pnpm install
pnpm tauri:dev
```

## 품질 검증

```bash
pnpm check-types
pnpm test
pnpm build-storybook
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

## 릴리즈 결과물

```text
src-tauri/target/release/bundle/macos/Icon Foundry.app
src-tauri/target/release/bundle/dmg/Icon Foundry_0.1.0_aarch64.dmg
```
