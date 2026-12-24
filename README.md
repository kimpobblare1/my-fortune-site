# 운세연구소 (Rust 버전)

`www.unselab.co.kr`을 새로 만드는 작업 공간이에요. Rust 프로그램이 `dist/` 폴더에 완성된 홈페이지를 만들어요.
옛 사이트는 `backup-2026-12-23` 브랜치에 그대로 있어요.

## 저절로 돌아가는 것

`main` 브랜치에 올라간 뒤부터 깃허브가 알아서 해요. (`.github/workflows/site.yml`)

| 언제 | 하는 일 |
|---|---|
| 매일 새벽 | 오늘 날짜와 이번 주 기준으로 사이트를 다시 만들어 올려요 |
| 토요일 추첨 뒤 | 당첨번호를 받아 띠별 적중 기록을 갱신해요. 등수별 당첨금과 1등 판매점도 받아 `app/`에 올려요 |
| 파일을 고쳐 올릴 때 | 계산 검사를 통과하면 바로 반영해요 |

당첨번호를 자동으로 받지 못하면 깃허브의 **Actions → 사이트 만들기 → Run workflow**에서 `1256 1 2 3 4 5 6 7`처럼 회차, 번호 6개, 보너스를 띄어쓰기로 넣으면 돼요.

## 내용 고치기

| 위치 | 내용 |
|---|---|
| `content/dreams/` | 해몽 원고(`.toml`)와 그림(`.svg`). 이름이 같은 두 파일이 한 편. **`date`에 적은 날 아침에 저절로 공개**돼요 |
| `content/weekly.toml` | 주간 운세 문장 |
| `content/year2027/` | 2027 신년운세 |
| `content/personality/` | 띠별 성격 |
| `content/guides/` | 사주 익히기 글 |
| `content/zodiac/` | 열두 띠 그림 |
| `data/draws.csv` | 당첨번호. 여기 있는 회차만 적중 기록에 나와요 |
| `data/app/` | 미니앱용 회차별 번호, 당첨금, 당첨자 수, 1등 판매점. 저절로 채워지고 `www.unselab.co.kr/app/`에 올라가요 |
| `src/lab.rs`, `data/history.csv` | 로또 1,255회 실험 글. `OPEN`에 날짜를 적으면 공개 |
| `src/check.rs`, `src/check_page.rs` | 로또 번호 당첨 이력 조회. `OPEN`에 날짜를 적으면 공개 |
| `src/more.rs` | 소개, 문의, 개인정보처리방침 |

## 내 컴퓨터에서 만들어 보기

1. https://rustup.rs 에서 Rust를 설치해요.
2. 처음 한 번: `rustup target add wasm32-unknown-unknown`
3. `cargo build --release -p unselab-wasm --target wasm32-unknown-unknown`
4. `cargo run --release`
5. `dist` 폴더에서 `python3 -m http.server`를 실행하고 http://localhost:8000 을 열어요.

`cargo run --release -- --date 2026-12-28`처럼 날짜를 정하거나, `--preview`를 붙여 광고 없이, `--all`을 붙여 아직 공개 전인 해몽까지 만들 수 있어요.

## 계산 코드

`src/calendar.rs` 일진, `src/lunar.rs` 한국 음력, `src/saju.rs` 사주, `src/zodiac.rs` 띠 관계, `src/lotto.rs` 로또 번호, `src/luck.rs` 운 순위, `wasm/` 브라우저 계산기, `fetch-draw/` 당첨번호 받기

글꼴: Hahmlet (SIL Open Font License 1.1)

새 글 알림은 `rss.xml`에 저절로 적혀요.
