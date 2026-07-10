# OSX Icon Builder 사용법

## 개발 실행

```bash
pnpm install
pnpm tauri:dev
```

## 아이콘 생성

1. PNG, JPEG, WebP 이미지를 메인 드롭 영역에 놓거나 클릭해서 선택한다.
2. `Select` 버튼으로 출력 디렉터리를 지정한다.
3. 필요하면 출력 번들 이름을 수정한다.
4. `Forge macOS icon`을 누른다.

출력 디렉터리에는 `{이름}.icns` 파일과 `{이름}.iconset` 디렉터리가 생성된다. 동일한 이름의 결과가 있으면 새 변환 결과로 교체된다.

## 검증 명령

```bash
pnpm check-types
pnpm test
pnpm build-storybook
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

릴리즈 결과물은 다음 위치에 생성된다.

- `src-tauri/target/release/bundle/macos/Icon Foundry.app`
- `src-tauri/target/release/bundle/dmg/Icon Foundry_0.1.0_aarch64.dmg`
