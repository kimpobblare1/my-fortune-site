# 운세연구소 (Rust 버전)

`www.unselab.co.kr`을 새로 만드는 작업 공간이에요. Rust 프로그램이 `dist/` 폴더에 완성된 홈페이지를 만들어요.
옛 사이트는 `backup-2026-12-23` 브랜치에 그대로 있어요.

## 만들기

1. https://rustup.rs 에서 Rust를 설치해요.
2. 이 폴더에서 `cargo run --release`를 실행해요.
3. `dist/index.html`을 열어 확인해요.

| 명령 | 하는 일 |
|---|---|
| `cargo run --release` | 오늘(한국 날짜) 기준으로 생성 |
| `cargo run --release -- --date 2026-12-28` | 날짜를 정해서 생성 |
| `cargo run --release -- --preview` | 광고 없이, 검색 제외로 생성 |
| `cargo test` | 일진, 띠 관계, 로또 계산 검사 |

## 폴더

| 위치 | 내용 |
|---|---|
| `content/dreams/` | 해몽 원고(`.toml`)와 동물 그림(`.svg`). 이름이 같은 두 파일이 해몽 한 편 |
| `content/year2027/`, `content/zodiac/` | 2027 신년운세 원고, 열두 띠 그림 |
| `src/calendar.rs` | 날짜와 일진 계산 |
| `src/zodiac.rs` | 띠 사이 관계와 풀이 문장 |
| `src/lotto.rs` | 띠별 로또 번호 |
| `src/luck.rs` | 운 좋은 띠 순위 |
| `src/pages.rs` | 화면 구성 |
| `static/` | 디자인, 도메인 설정(CNAME), ads.txt |

글꼴: Hahmlet (SIL Open Font License 1.1)
