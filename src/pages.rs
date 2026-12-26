//! 페이지 템플릿
use crate::calendar::{Date, STEMS};
use crate::draws::Draw;
use crate::dream::{Dream, Kind, ACTS};
use crate::lotto;
use crate::lunar;
use crate::luck::{self, Rank};
use crate::weekly::{self, Weekly};
use crate::newyear::{self, Fortune, YEAR};
use crate::zodiac::{birth_years, relation, Relation, Tone, ZODIAC};
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const BASE: &str = "https://www.unselab.co.kr/";
const ADSENSE: &str = "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=ca-pub-9496300145102373";

pub struct Ctx {
    pub today: Date,
    /// 미리보기용: 광고를 빼고 검색 색인을 막는다
    pub preview: bool,
    /// 추첨이 끝난 회차
    pub draws: Vec<Draw>,
    /// 결과가 나온 마지막 회차
    pub last_draw: usize,
    /// 로또 실험 글을 보여 줄지
    pub lab: bool,
    /// 번호 조회 페이지를 보여 줄지
    pub check: bool,
}

impl Ctx {
    fn week(&self) -> [Date; 7] {
        let mon = self.today.monday();
        std::array::from_fn(|i| mon.plus(i as i64))
    }
    pub fn saturday(&self) -> Date {
        self.today.monday().plus(5)
    }
}

pub struct Head<'a> { pub path: &'a str, pub title: &'a str, pub description: &'a str, pub active: &'a str }

/// 파일 내용이 바뀌면 값도 바뀐다. 주소 뒤에 붙여서, 브라우저가 예전에 받아 둔 디자인을 새 페이지에 쓰지 않게 한다.
fn stamp(b: &[u8]) -> u32 {
    let (mut h, mut i) = (0x811c_9dc5u32, 0);
    while i < b.len() { h = (h ^ b[i] as u32).wrapping_mul(0x0100_0193); i += 1; }
    h
}
/// 사이트를 만든 시각(분). 당첨번호와 계산기 파일을 예전 것으로 쓰지 않게 주소 뒤에 붙인다.
static BUILT: std::sync::LazyLock<u64> = std::sync::LazyLock::new(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 60));
static CSS_V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| format!("{:08x}", stamp(include_bytes!("../static/assets/site.css"))));
static JS_V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| format!("{:08x}", stamp(include_bytes!("../static/assets/site.js"))));

/// 링크를 공유할 때 나오는 그림. 그림을 바꿀 때는 파일 이름도 바꿔야 메신저가 새로 읽어 간다.
fn thumbnail(path: &str) -> &'static str {
    if path.starts_with("dream/") { "og-dream.png" } else if path.starts_with("lotto") || path.starts_with("lab/") { "og-lotto.png" } else { "og-home.png" }
}

pub fn layout(ctx: &Ctx, h: Head, body: Markup) -> Markup {
    // 404는 어느 깊이의 주소에서든 열리므로 맨 위부터 적는다
    let up = if h.path == "404.html" { "/".to_string() } else { "../".repeat(h.path.matches('/').count()) };
    let canonical = format!("{BASE}{}", if h.path == "index.html" { "" } else { h.path });
    let mut nav = vec![("index.html", "주간 운세"), ("lotto.html", "띠별 로또"), ("dream/index.html", "꿈해몽"), ("2027/index.html", "2027 신년운세"), ("saju-fortune.html", "내 사주"), ("zodiac.html", "띠 찾기")];
    nav.insert(2, (crate::rounds_page::PATH, "당첨번호"));
    if ctx.check { nav.insert(3, (crate::check_page::PATH, "내 번호 조회")); }
    html! {
        (DOCTYPE)
        html lang="ko" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (h.title) }
                meta name="description" content=(h.description);
                @if ctx.preview {
                    meta name="claude:search" content=(h.description);
                    meta name="robots" content="noindex";
                } @else if h.path == "404.html" {
                    meta name="robots" content="noindex";
                } @else {
                    script async src=(ADSENSE) crossorigin="anonymous" {}
                }
                link rel="canonical" href=(canonical);
                meta property="og:type" content="website";
                meta property="og:title" content=(h.title);
                meta property="og:description" content=(h.description);
                meta property="og:url" content=(canonical);
                meta property="og:site_name" content="운세연구소";
                meta property="og:image" content={ (BASE) "assets/" (thumbnail(h.path)) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta name="twitter:card" content="summary_large_image";
                @if h.path == "index.html" {
                    script type="application/ld+json" { (PreEscaped(format!(r#"{{"@context":"https://schema.org","@type":"WebSite","name":"운세연구소","url":"{BASE}"}}"#))) }
                }
                link rel="alternate" type="application/rss+xml" title="운세연구소 새 글" href={ (up) "rss.xml" };
                link rel="icon" href={ (up) "favicon.ico" } sizes="32x32";
                link rel="icon" type="image/svg+xml" href={ (up) "favicon.svg" };
                link rel="icon" type="image/png" sizes="192x192" href={ (up) "favicon-192.png" };
                link rel="apple-touch-icon" href={ (up) "apple-touch-icon.png" };
                link rel="preload" href={ (up) "assets/hahmlet-800.woff2" } as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ (up) "assets/site.css?v=" (*CSS_V) };
                script { (PreEscaped("document.documentElement.classList.add('js')")) }
            }
            body data-assets={ (up) "assets/" } data-v=(*BUILT) {
                a.skip href="#main" { "본문으로 바로가기" }
                header.top {
                    a.logo href={ (up) "index.html" } { "운세연구소" }
                    nav aria-label="주 메뉴" {
                        @for (path, name) in nav {
                            a href={ (up) (path) } aria-current=[(path == h.active).then_some("page")] { (name) }
                        }
                    }
                }
                main #main { (body) }
                footer {
                    p { "운세연구소의 풀이는 전해 내려오는 간지와 해몽을 바탕으로 한 읽을거리예요. 건강, 돈, 법에 관한 결정은 전문가와 상의하세요." }
                    p.links { a href={ (up) "about.html" } { "소개" } a href={ (up) "contact.html" } { "문의하기" } a href={ (up) "privacy.html" } { "개인정보처리방침" } }
                    p { "© 2026 운세연구소" }
                }
                script src={ (up) "assets/site.js?v=" (*JS_V) } defer {}
            }
        }
    }
}

/// 자동 갱신이 늦어 지난주 내용이 남아 있을 때만 화면에 나타난다
fn stale(ctx: &Ctx) -> Markup {
    html! { p.stale hidden data-until=(ctx.today.monday().plus(6).iso()) { "새로운 한 주를 준비하고 있어요. 아래는 지난주 내용이에요." } }
}

fn day_name(d: Date) -> String {
    let (s, b) = d.ganzhi();
    format!("{}{}일", STEMS[s], ZODIAC[b].branch)
}

fn names(d: Date, tone: Tone) -> String {
    let b = d.ganzhi().1;
    (0..12).filter(|&i| relation(i, b).tone() == tone).map(|i| ZODIAC[i].name).collect::<Vec<_>>().join(", ")
}

/// 2027년 대체공휴일 (우주항공청 월력요항)
const SUBSTITUTE: [(i64, i64, i64); 7] = [(2027, 2, 9), (2027, 5, 3), (2027, 7, 19), (2027, 8, 16), (2027, 10, 4), (2027, 10, 11), (2027, 12, 27)];

fn is_holiday(d: Date) -> bool {
    // 설날과 추석은 앞뒤 하루씩, 부처님오신날은 음력 4월 8일
    let lunar_is = |days: i64, m: i64, day: i64| lunar::from_solar(d.plus(days)).is_some_and(|l| (l.m, l.d, l.leap) == (m, day, false));
    matches!((d.m, d.d), (1, 1) | (3, 1) | (5, 1) | (5, 5) | (6, 6) | (7, 17) | (8, 15) | (10, 3) | (10, 9) | (12, 25))
        || SUBSTITUTE.contains(&(d.y, d.m, d.d))
        || lunar_is(0, 4, 8)
        || (-1..=1).any(|k| lunar_is(k, 1, 1) || lunar_is(k, 8, 15))
}

fn day_class(d: Date) -> &'static str {
    if is_holiday(d) || d.weekday() == 6 { "sun" } else if d.weekday() == 5 { "sat" } else { "" }
}

fn leaf_top(d: Date, note: Option<&str>) -> Markup {
    html! {
        div.leaf-head { span { (d.m) "월" } span { (d.weekday_name()) "요일" } }
        p.num { (d.d) }
        p.gz { (day_name(d)) ", " (ZODIAC[d.ganzhi().1].name) "의 날" }
        @if let Some(n) = note { p.note { (n) } }
    }
}

fn read_head(title: Markup) -> Markup {
    html! { div.read-head { h2 tabindex="-1" { (title) } button type="button" data-back { "다른 띠 고르기" } } }
}

/// 로또 도구로 가는 큰 버튼
fn tools(ctx: &Ctx) -> Markup {
    html! { nav.tools-nav aria-label="로또 도구" {
        a href=(crate::rounds_page::PATH) { b { "역대 당첨번호" } span { "회차마다 띠별 번호가 몇 개 맞았는지 봐요" } }
        @if ctx.check { a href=(crate::check_page::PATH) { b { "내 번호 역대 당첨 확인" } span { "1회부터 지금까지 당첨된 적이 있는지 찾아요" } } }
        a href=(crate::app_page::PATH) { b { "앱인토스에서 번호 보기" } span { "띠별 로또 번호를 토스 앱에서 쉽게 확인해요" } }
    } }
}

fn picker() -> Markup {
    html! {
        div.picker role="group" aria-label="띠 고르기" {
            @for (i, z) in ZODIAC.iter().enumerate() {
                @let y = birth_years(i);
                button type="button" data-pick=(z.slug) aria-pressed="false" {
                    b { (z.name) }
                    span { (y.iter().filter(|y| (1950..=1997).contains(*y)).map(|y| format!("{:02}", y % 100)).collect::<Vec<_>>().join(" ")) }
                }
            }
        }
    }
}

pub fn home(ctx: &Ctx, dreams: &[Dream], words: &Weekly) -> Markup {
    let week = ctx.week();
    let (mon, sun) = (week[0], week[6]);
    let sat = ctx.saturday();
    let draw = lotto::draw_no(sat);
    let best = luck::ranking(&week).iter().filter(|r| r.place == 1).map(|r| format!("{}띠", ZODIAC[r.zodiac].name)).collect::<Vec<_>>().join(", ");
    let title = "운세로또, 띠별 주간 운세, 꿈해몽 | 운세연구소";
    let desc = format!("{draw}회 띠별 로또운세 번호, {}월 {}일부터 {}월 {}일까지의 주간 운세, 장면으로 찾는 꿈해몽을 무료로 볼 수 있어요.", mon.m, mon.d, sun.m, sun.d);
    layout(ctx, Head { path: "index.html", title, description: &desc, active: "index.html" }, html! {
        (stale(ctx))
        section.hero {
            div.wall {
                div.pad #pad {
                    div.bind aria-hidden="true" {}
                    div.leaves {
                        @for d in week {
                            article class={ "leaf " (day_class(d)) @if d == ctx.today { " on" } } data-date=(d.iso()) {
                                (leaf_top(d, (d == sat).then_some(format!("로또 {draw}회 추첨일")).as_deref()))
                                dl {
                                    div { dt { "좋은 띠" } dd { (names(d, Tone::Good)) } }
                                    div { dt { "조심할 띠" } dd { (names(d, Tone::Care)) } }
                                }
                            }
                        }
                    }
                    div.turn {
                        button type="button" #prev { "앞 장으로" }
                        button type="button" #next { "한 장 뜯기" }
                    }
                }
            }
            div.ask {
                h1 { span { "이번 주," } " " span { "내 띠에 좋은 날" } }
                p { (mon.m) "월 " (mon.d) "일 월요일부터 " (sun.m) "월 " (sun.d) "일 일요일까지예요. 띠를 고르면 날마다 이유까지 풀어 드려요." }
                (picker())
                p.small { "1월이나 2월에 태어났거나 음력 생일만 안다면 " a href="zodiac.html" { "내 띠 찾기" } "에서 확인하세요." }
            }
        }
        (crate::app_page::banner())
        section.sheet #reading {
            @for (i, z) in ZODIAC.iter().enumerate() {
                article.read #(z.slug) data-z=(z.slug) {
                    (read_head(html! { (z.name) "띠의 이번 주" }))
                    p.sum { (weekly::summary(i, &week)) }
                    dl.when-to { @for (what, d) in weekly::picks(i, &week) { div { dt { (what) } dd { (d.d) "일 " (d.weekday_name()) } } } }
                    ul {
                        @for d in week {
                            @let r = relation(i, d.ganzhi().1);
                            @if r.tone() != Tone::Plain {
                                @let (title, text) = words.theme(i, d);
                                li class=(if r.tone() == Tone::Good { "good" } else { "care" }) {
                                    p.when { b { (d.d) } span { (d.weekday_name()) "요일" } }
                                    div {
                                        h3 { (title) }
                                        p { (words.day(i, d)) }
                                        p { (text) }
                                        p.small { (day_name(d)) ", " (ZODIAC[d.ganzhi().1].name) "의 날. " (z.name) "띠와 " (r.label()) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        section.almanac {
            h2 { "열두 띠 한 주 달력" }
            p { span.mark.good { "좋음" } " 동그라미 친 날은 좋은 날, " span.mark.care { "주의" } " 밑줄 그은 날은 조심할 날이에요." }
            table {
                thead { tr {
                    th scope="col" { "띠" }
                    @for d in week { th scope="col" class=(day_class(d)) { (d.weekday_name()) } }
                } }
                tbody { @for (i, z) in ZODIAC.iter().enumerate() {
                    tr data-row=(z.slug) {
                        th scope="row" { (z.name) }
                        @for d in week {
                            @let t = relation(i, d.ganzhi().1).tone();
                            td { span class=(match t { Tone::Good => "mark good", Tone::Care => "mark care", Tone::Plain => "mark" }) {
                                (d.d) @match t { Tone::Good => { span.vh { " 좋은 날" } }, Tone::Care => { span.vh { " 조심할 날" } }, _ => {} }
                            } }
                        }
                    }
                } }
            }
            details {
                summary { "좋은 날은 어떻게 정하나요?" }
                p { "날마다 붙는 이름인 일진에는 띠가 하나씩 들어 있어요. 그날의 띠와 내 띠가 전통 명리에서 말하는 육합, 삼합이면 좋은 날로, 충, 해, 형이면 조심할 날로 표시해요. 그날의 주제와 할 일은 일진의 앞글자인 천간이 내 띠의 오행과 어떤 사이인지로 정해요. 무작위로 고르지 않아서 누가 계산해도 같은 결과가 나와요." }
            }
        }
        section.next-year {
            div { h2 { "2027년, 내 띠는 어떤 해일까요?" } p { "정미년 붉은 양의 해, 열두 띠 신년운세를 태어난 해별로 풀었어요." } }
            (zodiac_tiles("2027/", None))
        }
        section.band {
            div {
                h2 { "토요일 " (draw) "회 운세로또" }
                p.pick-line { "이번 주 로또 운이 가장 좋은 띠는 " (best) "예요." }
                p { "띠별 로또운세 번호와 고른 이유를 함께 보여 드려요. 추첨이 끝나면 몇 개 맞았는지도 그대로 적어요." }
                a.btn href="lotto.html" { "내 띠 번호 보기" }
            }
            @for (i, z) in ZODIAC.iter().enumerate() {
                div.teaser data-z=(z.slug) { p { (z.name) "띠" } (balls(sat, i)) }
            }
        }
        (tools(ctx))
        section.dreams {
            h2 { "꿈해몽, 어젯밤 꿈에 무엇이 나왔나요?" }
            (animals(dreams.iter().take(8), "dream/"))
            p { a href="dream/index.html" { "모든 꿈 장면 찾아보기" } }
        }
    })
}

fn balls(sat: Date, z: usize) -> Markup { marked_balls(sat, z, None) }

/// 당첨번호가 나왔으면 맞은 번호에 테두리를 두른다
fn marked_balls(sat: Date, z: usize, result: Option<&Draw>) -> Markup {
    html! { ol.balls { @for p in lotto::picks(sat, z) {
        @let hit = result.is_some_and(|d| d.numbers.contains(&p.number));
        li class={ "c" ((p.number - 1) / 10) @if hit { " hit" } } { (p.number) @if hit { span.vh { " 맞음" } } }
    } } }
}

fn result_balls(d: &Draw) -> Markup {
    html! { ol.balls {
        @for n in &d.numbers { li class={ "c" ((n - 1) / 10) } { (n) } }
        li.plus aria-hidden="true" { "+" }
        li class={ "c" ((d.bonus - 1) / 10) } { span.vh { "보너스 " } (d.bonus) }
    } }
}

/// 그 회차에서 가장 많이 맞힌 띠와 개수
fn best(d: &Draw) -> (usize, String) {
    let top = (0..12).map(|z| d.hits(z)).max().unwrap_or(0);
    (top, (0..12).filter(|&z| d.hits(z) == top).map(|z| ZODIAC[z].name).collect::<Vec<_>>().join(", "))
}

/// 순위 한 줄. 누르면 그 띠의 번호로 이동한다.
fn rank_row(r: &Rank, days: &[Date], sat: Date) -> Markup {
    let z = &ZODIAC[r.zodiac];
    html! {
        li class=[(r.place == 1).then_some("first")] {
            p.place { (r.place) "위" }
            div {
                h3 { (z.name) "띠" }
                p { (luck::reason(r.zodiac, days)) }
            }
            (balls(sat, r.zodiac))
            button type="button" data-pick=(z.slug) aria-label={ (z.name) "띠 번호 고른 이유" } { "번호 고른 이유" }
        }
    }
}

fn lucky(ctx: &Ctx) -> Markup {
    let week = ctx.week();
    let sat = ctx.saturday();
    let all = luck::ranking(&week);
    html! {
        section.lucky {
            h2 { "로또 운이 가장 좋은 띠" }
            div.tabs role="group" aria-label="기간 고르기" {
                button type="button" data-tab="week" aria-pressed="true" { "이번 주" span { "전체" } }
                @for d in week {
                    button type="button" data-tab=(d.iso()) aria-pressed="false" class=(day_class(d)) {
                        (d.d) "일" span { @if d == sat { "추첨일" } @else { (d.weekday_name()) } }
                    }
                }
            }
            div.tab data-tab-panel="week" {
                h3.vh { "이번 주 순위" }
                ol { @for r in all.iter().filter(|r| r.place <= 3) { (rank_row(r, &week, sat)) } }
            }
            @for d in week {
                div.tab data-tab-panel=(d.iso()) hidden {
                    h3.day { (d.m) "월 " (d.d) "일 " (d.weekday_name()) "요일, " (ZODIAC[d.ganzhi().1].name) "의 날" }
                    ol { @for r in luck::ranking(&[d]).iter().filter(|r| r.score > 0) { (rank_row(r, &[d], sat)) } }
                }
            }
            details {
                summary { "순위는 이렇게 정해요" }
                p { "그날의 띠와 내 띠가 육합이면 3점, 삼합이면 2점을 더하고, 충이면 3점, 해나 형이면 1점을 빼요. 이번 주 순위는 월요일부터 일요일까지 더한 점수예요." }
                table {
                    thead { tr { th scope="col" { "순위" } th scope="col" { "띠" } th scope="col" { "이번 주 점수" } } }
                    tbody { @for r in &all { tr { td { (r.place) "위" } th scope="row" { (ZODIAC[r.zodiac].name) } td { (r.score) "점" } } } }
                }
            }
            p.small { "재미로 보는 순위예요. 실제 당첨 확률은 모든 띠가 똑같아요." }
        }
    }
}

pub fn lotto_page(ctx: &Ctx) -> Markup {
    let sat = ctx.saturday();
    let draw = lotto::draw_no(sat);
    let title = format!("{draw}회 운세로또: 띠별 로또운세 번호 | 운세연구소");
    let desc = format!("{}월 {}일 추첨하는 로또 {draw}회 띠별 로또운세예요. 쥐띠부터 돼지띠까지 번호 6개와 고른 이유, 이번 주 운이 좋은 띠를 볼 수 있어요.", sat.m, sat.d);
    let result = ctx.draws.iter().find(|d| d.no == draw);
    let day_el = crate::zodiac::Element::of_stem(sat.ganzhi().0);
    layout(ctx, Head { path: "lotto.html", title: &title, description: &desc, active: "lotto.html" }, html! {
        (stale(ctx))
        section.hero.draw {
            div.wall { div.pad {
                div.bind aria-hidden="true" {}
                div.leaves { article.leaf.sat.on { (leaf_top(sat, Some(&format!("로또 {draw}회 추첨일")))) } }
            } }
            div.ask {
                h1 { span { (draw) "회" } " " span { "띠별 로또 번호" } }
                @if let Some(d) = result {
                    @let (top, who) = best(d);
                    div.win { h2 { (draw) "회 당첨번호" } (result_balls(d)) p { @if top == 0 { "이번 주는 맞은 띠가 없어요." } @else { "가장 많이 맞힌 띠는 " (who) "띠, " (top) "개예요." } } p { a.go href=(crate::rounds_page::PATH) { "띠별 결과 모두 보기" } } }
                }
                p { "띠를 고르면 이번 주 로또운세 번호 여섯 개와 고른 이유가 나와요." }
                (picker())
            }
        }
        (tools(ctx))
        (lucky(ctx))
        section.sheet {
            @for (i, z) in ZODIAC.iter().enumerate() {
                article.read data-z=(z.slug) {
                    (read_head(html! { (draw) "회 " (z.name) "띠 번호" }))
                    ol.why { @for p in lotto::picks(sat, i) {
                        li { span class={ "ball c" ((p.number - 1) / 10) } { (p.number) } span { (p.why) br; b { (p.element.name()) } } }
                    } }
                    p { (z.name) "띠는 오행으로 " b { (z.element.name()) } "이고, " b { (z.element.mother().name()) } "의 도움을 받아요. 추첨일인 " (day_name(sat)) "은 " b { (day_el.name()) } "의 날이에요." }
                    @if ctx.check { p { a.go href=(crate::check_page::link(&lotto::picks(sat, i).iter().map(|p| p.number).collect::<Vec<_>>())) { "이 번호 역대 당첨 확인하기" } } }
                }
            }
        }
        section.almanac {
            h2 { (draw) "회 열두 띠 번호 모아보기" }
            table.nums {
                thead { tr { th scope="col" { "띠" } th scope="col" { "번호" } @if result.is_some() { th scope="col" { "맞음" } } } }
                tbody { @for (i, z) in ZODIAC.iter().enumerate() {
                    tr data-row=(z.slug) { th scope="row" { (z.name) } td { (marked_balls(sat, i, result)) } @if let Some(d) = result { td.count { (d.hits(i)) "개" } } }
                } }
            }
        }
        section.how {
            div {
                h2 { "번호를 고르는 방법" }
                p { "옛 그림 하도(河圖)는 숫자를 오행에 나눠 두었어요. 끝자리를 기준으로 1부터 45까지를 다섯 무리로 나눠요." }
                table {
                    thead { tr { th scope="col" { "오행" } th scope="col" { "끝자리" } th scope="col" { "띠" } } }
                    tbody {
                        tr { th scope="row" { "수" } td { "1, 6" } td { "쥐, 돼지" } }
                        tr { th scope="row" { "화" } td { "2, 7" } td { "뱀, 말" } }
                        tr { th scope="row" { "목" } td { "3, 8" } td { "호랑이, 토끼" } }
                        tr { th scope="row" { "금" } td { "4, 9" } td { "원숭이, 닭" } }
                        tr { th scope="row" { "토" } td { "5, 0" } td { "소, 용, 양, 개" } }
                    }
                }
                p { "내 띠의 오행에서 3개, 내 띠를 돕는 오행에서 2개, 추첨일의 오행에서 1개를 뽑아요. 각 무리 안에서 어떤 숫자가 뽑힐지는 회차로 정해지는 무작위예요." }
            }
            div {
                h2 { "적중 기록" }
                p { "추첨이 끝나면 띠마다 몇 개가 맞았는지 이 자리에 적어요. 하나도 못 맞은 주도 지우지 않아요." }
                @if ctx.draws.is_empty() {
                    p.empty { (sat.m) "월 " (sat.d) "일 " (draw) "회 추첨 뒤에 첫 기록이 올라와요." }
                } @else {
                    ol.record { @for d in ctx.draws.iter().rev().take(20) {
                        @let (top, who) = best(d);
                        li { b { (d.no) "회" } (result_balls(d)) p { @if top == 0 { "맞은 띠가 없었어요" } @else { (who) "띠 " (top) "개" } } }
                    } }
                }
                p { a href=(crate::rounds_page::PATH) { "역대 당첨번호와 띠별 결과 모두 보기" } }
                @if ctx.lab { p { "지난 1,255회에 모두 맞춰 보면 어떨까요? " a href=(crate::lab::PATH) { "띠별 번호로 1회부터 샀다면" } } }
                p.small { "어떤 번호를 고르든 1등 확률은 8,145,060분의 1로 같아요. 만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
            }
        }
    })
}

macro_rules! zodiac_art {
    ($($s:literal),*) => { [$(include_str!(concat!("../content/zodiac/", $s, ".svg"))),*] };
}
/// 띠 순서대로 열두 그림
pub const ZODIAC_ART: [&str; 12] = zodiac_art!("rat", "ox", "tiger", "rabbit", "dragon", "snake", "horse", "goat", "monkey", "rooster", "dog", "pig");

/// 신년운세로 가는 열두 띠 그림 목록
fn zodiac_tiles(up: &str, skip: Option<usize>) -> Markup {
    html! {
        ul.animals.twelve { @for (i, z) in ZODIAC.iter().enumerate().filter(|(i, _)| Some(*i) != skip) {
            li { a href={ (up) (z.slug) ".html" } { (PreEscaped(ZODIAC_ART[i])) b { (z.name) "띠" } } }
        } }
    }
}

fn year_relation(z: usize) -> &'static str {
    match newyear::with_year(z) {
        Relation::Pair => "육합, 가장 가까운 짝",
        Relation::Trio => "삼합, 힘을 모으는 사이",
        Relation::Clash => "충, 마주 보고 움직이는 사이",
        Relation::Harm => "해, 말이 어긋나기 쉬운 사이",
        Relation::Friction => "형, 서로 예민해지는 사이",
        Relation::Same => "본띠 해, 내 해를 맞은 자리",
        Relation::Plain => "보통, 걸림 없이 지나는 사이",
    }
}

pub fn year_index(ctx: &Ctx, all: &[Fortune]) -> Markup {
    let title = "2027년 띠별 신년운세: 정미년 열두 띠 풀이 | 운세연구소";
    let desc = "2027년 정미년 붉은 양의 해, 쥐띠부터 돼지띠까지 신년운세를 정리했어요. 삼재 띠, 띠가 바뀌는 날, 태어난 해별 풀이까지 볼 수 있어요.";
    let group = |t: Tone| (0..12).filter(|&i| newyear::with_year(i).tone() == t).collect::<Vec<_>>();
    layout(ctx, Head { path: "2027/index.html", title, description: desc, active: "2027/index.html" }, html! {
        section.hero.newyear {
            div.wall { div.pad {
                div.rider { (PreEscaped(ZODIAC_ART[7])) }
                div.bind aria-hidden="true" {}
                div.leaves { article.leaf.on {
                    p.num { (YEAR) }
                    p.gz { (newyear::year_name(YEAR)) "년, 붉은 양의 해" }
                    p.note { "설날은 2월 7일 일요일이에요" }
                } }
            } }
            div.ask {
                h1 { span { (YEAR) "년" } " " span { "띠별 신년운세" } }
                p { "내 띠를 누르면 올해의 흐름, 태어난 해별 풀이, 달마다 좋은 때를 볼 수 있어요." }
                (zodiac_tiles("", None))
            }
        }
        section.verdicts {
            h2 { "열두 띠의 2027년 한 줄 풀이" }
            @for (tone, name, about) in [
                (Tone::Good, "힘을 받는 띠", "양과 육합, 삼합을 이루는 띠예요."),
                (Tone::Plain, "고르게 흘러가는 띠", "특별히 돕거나 막는 관계가 없는 띠와, 내 해를 맞은 양띠예요."),
                (Tone::Care, "천천히 살필 띠", "양과 충, 해, 형을 이루는 띠예요. 나쁜 해가 아니라 확인이 필요한 해로 봐요."),
            ] {
                div.verdict {
                    div { h3 { (name) } p { (about) } }
                    ul { @for i in group(tone) {
                        li { a href={ (ZODIAC[i].slug) ".html" } { (PreEscaped(ZODIAC_ART[i])) span { b { (ZODIAC[i].name) "띠" } (all[i].hook) } } }
                    } }
                }
            }
        }
        section.facts {
            div {
                h2 { "정미년은 어떤 해인가요?" }
                p { "정(丁)은 촛불처럼 은은한 불, 미(未)는 여름 끝의 마른 흙이에요. 크게 타오르기보다 오래 데우는 해라서, 새로 벌이는 일보다 익혀서 거두는 일에 어울린다고 풀어요. 불의 색이 붉은색이라 붉은 양의 해라고 불러요." }
            }
            div {
                h2 { "2027년 삼재 띠" }
                p { "돼지띠, 토끼띠, 양띠예요. 2025년에 들어온 삼재의 셋째 해라서 날삼재라고 해요. 묵은 것을 정리하고 내보내는 해로 봐요. 삼재를 풀어 준다며 돈을 요구하는 말은 거절하세요." }
            }
            div {
                h2 { "언제부터 양띠인가요?" }
                p { "생활에서는 설날인 2월 7일부터, 사주에서는 입춘인 2월 4일부터 양띠로 봐요. 2027년 1월에 태어난 아기는 두 기준 모두 말띠예요." }
            }
        }
    })
}

pub fn year_page(ctx: &Ctx, i: usize, f: &Fortune) -> Markup {
    let z = &ZODIAC[i];
    let path = format!("2027/{}.html", z.slug);
    let title = format!("2027년 {}띠 운세: {} | 운세연구소", z.name, f.hook);
    layout(ctx, Head { path: &path, title: &title, description: &f.description, active: "2027/index.html" }, html! {
        section.dream-hero.year-hero {
            div.portrait { (PreEscaped(ZODIAC_ART[i])) }
            div {
                h1 { span { (YEAR) "년" } " " span { (z.name) "띠 운세" } }
                p.hook { (f.hook) }
                p { (f.lead) }
                dl {
                    div { dt { "올해와의 관계" } dd { (year_relation(i)) } }
                    div { dt { "삼재" } dd { @if newyear::last_samjae(i) { "날삼재, 끝나는 해" } @else { "해당 없음" } } }
                }
                nav.years aria-label="태어난 해로 이동" { @for b in &f.years { a href={ "#y" (b.y) } { (b.y) "년생" } } }
            }
        }
        section.parts {
            @for p in &f.parts { article { h2 { (p.h) } p { (p.p) } } }
        }
        section.born {
            h2 { "태어난 해로 보는 " (z.name) "띠" }
            ul { @for b in &f.years {
                @let k = newyear::key(b.y);
                li #{ "y" (b.y) } {
                    div { h3 { (b.y) "년생" } p { (newyear::year_name(b.y)) "생, 만 " (YEAR - b.y) "세" } }
                    div { p.key { (k.1) " (" (k.0) ")" } p { (b.t) } }
                }
            } }
            p.small { "올해의 천간 ‘정’과 태어난 해의 천간이 맺는 관계(십성)로 나눈 풀이예요. 설날 전에 태어났다면 한 해 앞의 띠로 보세요." }
        }
        section.months {
            h2 { (z.name) "띠의 열두 달" }
            p { span.mark.good { "좋음" } " 밀어붙이기 좋은 달, " span.mark.care { "주의" } " 한 번 더 확인할 달이에요." }
            ol { @for m in 1..=12 {
                @let r = relation(i, newyear::month_branch(m));
                li class=(match r.tone() { Tone::Good => "good", Tone::Care => "care", Tone::Plain => "" }) {
                    b { (m) "월" } span { (r.label()) }
                }
            } }
            p.small { "달의 띠와 내 띠의 관계로 정했어요. 달은 매달 4일에서 8일 사이에 드는 절기에 바뀌어요." }
        }
        section.todo {
            h2 { (YEAR) "년에 해 볼 세 가지" }
            ul { @for t in &f.tips { li { (t) } } }
        }
        section.dreams {
            h2 { "다른 띠의 2027년" }
            (zodiac_tiles("", Some(i)))
            p.links { a href={ "../index.html#" (z.slug) } { "이번 주 " (z.name) "띠 운세" } a href={ "../zodiac/" (z.slug) ".html" } { (z.name) "띠 성격과 궁합" } }
        }
    })
}

/// 꿈 그림 목록
fn animals<'a>(dreams: impl Iterator<Item = &'a Dream>, up: &str) -> Markup {
    html! {
        ul.animals { @for d in dreams {
            li { a href={ (up) (d.slug) ".html" } { (PreEscaped(&d.art)) b { (d.name) " 꿈" } } }
        } }
    }
}

pub fn dream_index(ctx: &Ctx, dreams: &[Dream]) -> Markup {
    let title = "무료 꿈해몽: 어젯밤 꿈을 장면으로 찾는 해몽 | 운세연구소";
    let names = dreams.iter().map(|d| d.name.as_str()).filter(|n| *n != "죽는").take(9).collect::<Vec<_>>().join(", ");
    let desc = format!("{names} 꿈 해몽을 장면마다 나눠 풀었어요. 꿈을 짧게 적으면 맞는 풀이를 찾아 드려요.");
    layout(ctx, Head { path: "dream/index.html", title, description: &desc, active: "dream/index.html" }, html! {
        section.dream-hero.finder {
            div {
                h1 { span { "어젯밤 꿈에" } " " span { "무엇이 나왔나요?" } }
                label for="q" { "꿈해몽 찾기: 꿈을 짧게 적어 보세요" }
                input #q type="search" placeholder="예) 여우가 따라오는 꿈" autocomplete="off";
            }
            div #zoo {
                @for (kind, name) in [(Kind::Thing, "사람과 사물"), (Kind::Animal, "동물")] {
                    @if dreams.iter().any(|d| d.kind == kind) { h2 { (name) } (animals(dreams.iter().filter(|d| d.kind == kind), "")) }
                }
            }
        }
        section.acts #scenes {
            h2 { "무슨 일이 있었는지로 찾기" }
            p #near hidden { "꼭 맞는 장면은 없어서 비슷한 장면을 골랐어요." }
            p #none hidden { "맞는 장면이 아직 없어요. ‘여우’, ‘무는’처럼 짧은 낱말로 찾아보세요." }
            div { @for act in ACTS {
                @let found: Vec<_> = dreams.iter().flat_map(|d| d.scenes.iter().filter(|s| s.act == act).map(move |s| (d, s))).collect();
                @if !found.is_empty() {
                    div.act {
                        h3 { (act) }
                        ul { @for (d, s) in found {
                            li data-keys={ (d.name) " " (s.title) " " (s.keys) } { a href={ (d.slug) ".html#" (s.id) } { (s.title) } }
                        } }
                    }
                }
            } }
        }
    })
}

/// 뱀 꿈 머리 그림
const SNAKE: &str = r##"<svg class="beast" viewBox="0 0 900 300" preserveAspectRatio="xMinYMid meet" role="img" aria-label="웃으며 기어가는 연두색 뱀 그림"><g fill="none" stroke-linecap="round"><path d="M-40 236C60 236 80 92 180 92S300 236 400 236 520 92 620 92 690 150 750 150" stroke="#6fb352" stroke-width="66"/><path d="M-40 236C60 236 80 92 180 92S300 236 400 236 520 92 620 92 690 150 750 150" stroke="#8ecf6d" stroke-width="54"/><path d="M-40 236C60 236 80 92 180 92S300 236 400 236 520 92 620 92 690 150 750 150" stroke="#f6f4c4" stroke-width="17" stroke-dasharray="1 52"/></g><g transform="translate(692 66) scale(.98)"><path d="M100 98v16m0 0-7 8m7-8 7 8" fill="none" stroke="#f0686b" stroke-width="5" stroke-linecap="round"/><ellipse cx="100" cy="66" rx="66" ry="52" fill="#8ecf6d" stroke="#6fb352" stroke-width="6"/><path d="M86 86q14 11 28 0" fill="none" stroke="#3a2c2a" stroke-width="3.4" stroke-linecap="round"/><ellipse cx="68" cy="64" rx="9.375" ry="11.875" fill="#3a2c2a"/><circle cx="71.125" cy="59.625" r="3.875" fill="#fff"/><circle cx="64.875" cy="69.0" r="1.875" fill="#fff"/><ellipse cx="132" cy="64" rx="9.375" ry="11.875" fill="#3a2c2a"/><circle cx="135.125" cy="59.625" r="3.875" fill="#fff"/><circle cx="128.875" cy="69.0" r="1.875" fill="#fff"/><ellipse cx="52" cy="88" rx="10" ry="6.5" fill="#ff9d9d" opacity=".8"/><ellipse cx="148" cy="88" rx="10" ry="6.5" fill="#ff9d9d" opacity=".8"/><g fill="#f6c430"><circle cx="82" cy="24" r="6"/><circle cx="100" cy="19" r="7"/><circle cx="118" cy="24" r="6"/></g></g></svg>"##;

pub fn dream_page(ctx: &Ctx, d: &Dream, dreams: &[Dream]) -> Markup {
    let path = format!("dream/{}.html", d.slug);
    let title = format!("{} | 운세연구소", d.title);
    // 이번 주에 이 동물의 띠 날이 언제인지
    let beast = ZODIAC.iter().position(|z| z.name == d.name);
    layout(ctx, Head { path: &path, title: &title, description: &d.description, active: "dream/index.html" }, html! {
        section.dream-hero {
            @if d.slug == "snake" { (PreEscaped(SNAKE)) } @else { div.portrait { (PreEscaped(&d.art)) } }
            div {
                h1 { (d.name) " 꿈 해몽" }
                p { (d.lead) }
                label for="q" { "꿈에서 본 장면" }
                input #q type="search" placeholder={ "예) " (d.scenes[0].title) } autocomplete="off";
                ul #scenes { @for s in &d.scenes {
                    li data-keys={ (d.name) " " (s.title) " " (s.keys) } { a href={ "#" (s.id) } { (s.title) } }
                } }
                p #near hidden { "꼭 맞는 장면은 없어서 비슷한 장면을 골랐어요." }
                p #none hidden { "맞는 장면이 없어요. ‘무는’, ‘집’처럼 짧은 낱말로 찾아보세요." }
            }
        }
        section.rules {
            h2 { (d.rule_title) }
            dl { @for r in &d.rules { div { dt { (r.q) } dd { (r.a) } } } }
        }
        section.scenes {
            @for s in &d.scenes {
                article id=(s.id) {
                    header { h2 { (s.title) } p.lean { (s.lean.text()) } }
                    div {
                        h3 { "전해 오는 풀이" } p { (s.old) }
                        h3 { "마음으로 보면" } p { (s.mind) }
                        h3 { "오늘 해 볼 일" } p { (s.todo) }
                    }
                }
            }
        }
        @if !d.faq.is_empty() {
            section.rules {
                h2 { "많이 묻는 것" }
                dl { @for f in &d.faq { div { dt { (f.q) } dd { (f.a) } } } }
            }
        }
        section.dreams {
            h2 { "다른 꿈도 찾아보세요" }
            (animals(dreams.iter().filter(|x| x.slug != d.slug).take(8), ""))
            p { a href="index.html" { "모든 꿈 장면 찾아보기" } }
        }
        section.band {
            div {
                h2 { "좋은 꿈을 꿨다면" }
                p {
                    @if let Some(b) = beast {
                        @if let Some(day) = ctx.week().into_iter().find(|x| x.ganzhi().1 == b) {
                            "이번 주 " (d.name) "의 날은 " (day.d) "일 " (day.weekday_name()) "요일이에요. "
                        }
                    }
                    "꿈이 당첨 확률을 바꾸지는 않지만, 재미로 내 띠 번호를 함께 볼 수 있어요."
                }
                a.btn href="../lotto.html" { "내 띠 번호 보기" }
            }
        }
    })
}
