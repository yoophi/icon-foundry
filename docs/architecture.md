# OSX Icon Builder 아키텍처

## 목적

OSX Icon Builder는 PNG, JPEG, WebP 이미지를 macOS용 `.icns` 파일과 원본 `.iconset` 디렉터리로 변환하는 로컬 데스크톱 도구다. 입력 이미지는 중앙 기준 정사각형으로 잘리고, macOS 아이콘에 맞는 투명 여백과 라운드 마스크가 적용된다.

## 처리 흐름

```mermaid
flowchart LR
    A[이미지 드래그 또는 선택] --> B[출력 디렉터리 선택]
    B --> C[Tauri Command]
    C --> D[IconBuilderService]
    D --> E[MacOsIconWriter]
    E --> F[정사각형 중앙 크롭]
    F --> G[824px 본체와 라운드 마스크]
    G --> H[10종 PNG iconset 생성]
    H --> I[macOS iconutil 실행]
    I --> J[ICNS와 iconset 저장]
```

## 계층

- `domain`: 요청값 검증과 변환 결과 모델
- `application`: 변환 유스케이스 조정
- `ports`: 출력 어댑터 계약
- `infrastructure`: 이미지 처리, 파일 저장, `iconutil` 실행
- `inbound`: Tauri command와 프런트엔드 DTO 연결

프런트엔드는 Feature-Sliced Design을 사용한다. 화면 구성은 `pages`, 변환과 디렉터리 선택 행동은 `features`, 변환 API와 모델은 `entities`, 버튼과 경로 도우미는 `shared`에 둔다.
