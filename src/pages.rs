//! 페이지 템플릿
use crate::calendar::{Date, STEMS};
use crate::dream::{Dream, ACTS};
use crate::lotto;
use crate::luck::{self, Rank};
use crate::zodiac::{birth_years, relation, Tone, ZODIAC};
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const BASE: &str = "https://www.unselab.co.kr/";
const ADSENSE: &str = "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=ca-pub-9496300145102373";

pub struct Ctx {
    pub today: Date,
    /// 미리보기용: 광고를 빼고 검색 색인을 막는다
    pub preview: bool,
}

impl Ctx {
    fn week(&self) -> [Date; 7] {
        let mon = self.today.monday();
        std::array::from_fn(|i| mon.plus(i as i64))
    }
    fn saturday(&self) -> Date {
        self.today.monday().plus(5)
    }
}

struct Head<'a> { path: &'a str, title: &'a str, description: &'a str, active: &'a str }

fn layout(ctx: &Ctx, h: Head, body: Markup) -> Markup {
    let up = "../".repeat(h.path.matches('/').count());
    let canonical = format!("{BASE}{}", if h.path == "index.html" { "" } else { h.path });
    let nav = [("index.html", "이번 주 띠별 운세"), ("lotto.html", "띠별 로또"), ("dream/index.html", "꿈해몽")];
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
                } @else {
                    script async src=(ADSENSE) crossorigin="anonymous" {}
                }
                link rel="canonical" href=(canonical);
                meta property="og:type" content="website";
                meta property="og:title" content=(h.title);
                meta property="og:description" content=(h.description);
                meta property="og:url" content=(canonical);
                link rel="preload" href={ (up) "assets/hahmlet-800.woff2" } as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ (up) "assets/site.css" };
                script { (PreEscaped("document.documentElement.classList.add('js')")) }
            }
            body {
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
                    p { "© 2026 운세연구소" }
                }
                script src={ (up) "assets/site.js" } defer {}
            }
        }
    }
}

fn day_name(d: Date) -> String {
    let (s, b) = d.ganzhi();
    format!("{}{}일", STEMS[s], ZODIAC[b].branch)
}

fn names(d: Date, tone: Tone) -> String {
    let b = d.ganzhi().1;
    (0..12).filter(|&i| relation(i, b).tone() == tone).map(|i| ZODIAC[i].name).collect::<Vec<_>>().join(", ")
}

fn day_class(d: Date) -> &'static str {
    // 양력 고정 공휴일. 설·추석 등 음력 공휴일은 추가 예정.
    let holiday = matches!((d.m, d.d), (1, 1) | (3, 1) | (5, 5) | (6, 6) | (8, 15) | (10, 3) | (10, 9) | (12, 25));
    if holiday || d.weekday() == 6 { "sun" } else if d.weekday() == 5 { "sat" } else { "" }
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

pub fn home(ctx: &Ctx, dreams: &[Dream]) -> Markup {
    let week = ctx.week();
    let (mon, sun) = (week[0], week[6]);
    let sat = ctx.saturday();
    let draw = lotto::draw_no(sat);
    let best = luck::ranking(&week).iter().filter(|r| r.place == 1).map(|r| format!("{}띠", ZODIAC[r.zodiac].name)).collect::<Vec<_>>().join(", ");
    let title = "이번 주 띠별 운세와 좋은 날 | 운세연구소";
    let desc = format!("{}월 {}일부터 {}월 {}일까지, 열두 띠에게 좋은 날과 조심할 날을 일진으로 풀었어요. 띠별 로또 번호와 꿈해몽도 볼 수 있어요.", mon.m, mon.d, sun.m, sun.d);
    layout(ctx, Head { path: "index.html", title, description: &desc, active: "index.html" }, html! {
        section.hero {
            div.wall {
                div.pad #pad data-week=(mon.iso()) {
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
                p.small { "음력설 전에 태어났다면 한 해 앞의 띠예요. 1967년 1월생은 양띠가 아니라 말띠예요." }
            }
        }
        section.sheet #reading {
            @for (i, z) in ZODIAC.iter().enumerate() {
                article.read data-z=(z.slug) {
                    (read_head(html! { (z.name) "띠의 이번 주" }))
                    ul {
                        @for d in week {
                            @let r = relation(i, d.ganzhi().1);
                            @if r.tone() != Tone::Plain {
                                li class=(if r.tone() == Tone::Good { "good" } else { "care" }) {
                                    p.when { b { (d.d) } span { (d.weekday_name()) "요일" } }
                                    div {
                                        h3 { @if r.tone() == Tone::Good { "좋은 날" } @else { "조심할 날" } }
                                        p { (day_name(d)) "은 " (ZODIAC[d.ganzhi().1].name) "의 날, " (z.name) "띠와는 " (r.label()) " 관계예요. " (r.meaning()) }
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
                p { "날마다 붙는 이름인 일진에는 띠가 하나씩 들어 있어요. 그날의 띠와 내 띠가 전통 명리에서 말하는 육합, 삼합이면 좋은 날로, 충, 해, 형이면 조심할 날로 표시해요. 점수를 지어내거나 무작위로 고르지 않아서 누가 계산해도 같은 결과가 나와요." }
            }
        }
        section.band {
            div {
                h2 { "토요일 " (draw) "회, 띠별 로또 번호" }
                p.pick-line { "이번 주 로또 운이 가장 좋은 띠는 " (best) "예요." }
                p { "오행 숫자로 고른 번호와 고른 이유를 함께 보여 드려요. 추첨이 끝나면 몇 개 맞았는지도 그대로 적어요." }
                a.btn href="lotto.html" { "내 띠 번호 보기" }
            }
            @for (i, z) in ZODIAC.iter().enumerate() {
                div.teaser data-z=(z.slug) { p { (z.name) "띠" } (balls(sat, i)) }
            }
        }
        section.dreams {
            h2 { "어젯밤 꿈에 무엇이 나왔나요?" }
            (animals(dreams, "dream/", None))
            p { a href="dream/index.html" { "모든 꿈 장면 찾아보기" } }
        }
    })
}

fn balls(sat: Date, z: usize) -> Markup {
    html! { ol.balls { @for p in lotto::picks(sat, z) { li class={ "c" ((p.number - 1) / 10) } { (p.number) } } } }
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
    let title = format!("{draw}회 띠별 로또 번호 | 운세연구소");
    let desc = format!("{}월 {}일 추첨 로또 {draw}회, 쥐띠부터 돼지띠까지 띠별 번호 6개와 고른 이유를 정리했어요. 추첨 뒤에는 맞은 개수도 공개해요.", sat.m, sat.d);
    let day_el = crate::zodiac::Element::of_stem(sat.ganzhi().0);
    layout(ctx, Head { path: "lotto.html", title: &title, description: &desc, active: "lotto.html" }, html! {
        section.hero.draw {
            div.wall { div.pad {
                div.bind aria-hidden="true" {}
                div.leaves { article.leaf.sat.on { (leaf_top(sat, Some(&format!("로또 {draw}회 추첨일")))) } }
            } }
            div.ask {
                h1 { span { (draw) "회" } " " span { "띠별 로또 번호" } }
                p { "띠를 고르면 번호 여섯 개와 그 번호를 고른 이유가 나와요." }
                (picker())
            }
        }
        (lucky(ctx))
        section.sheet {
            @for (i, z) in ZODIAC.iter().enumerate() {
                article.read data-z=(z.slug) {
                    (read_head(html! { (draw) "회 " (z.name) "띠 번호" }))
                    ol.why { @for p in lotto::picks(sat, i) {
                        li { span class={ "ball c" ((p.number - 1) / 10) } { (p.number) } span { (p.why) br; b { (p.element.name()) } } }
                    } }
                    p { (z.name) "띠는 오행으로 " b { (z.element.name()) } "이고, " b { (z.element.mother().name()) } "의 도움을 받아요. 추첨일인 " (day_name(sat)) "은 " b { (day_el.name()) } "의 날이에요." }
                }
            }
        }
        section.almanac {
            h2 { (draw) "회 열두 띠 번호 모아보기" }
            table.nums {
                thead { tr { th scope="col" { "띠" } th scope="col" { "번호" } } }
                tbody { @for (i, z) in ZODIAC.iter().enumerate() {
                    tr data-row=(z.slug) { th scope="row" { (z.name) } td { (balls(sat, i)) } }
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
                p.empty { (sat.m) "월 " (sat.d) "일 " (draw) "회 추첨 뒤에 첫 기록이 올라와요." }
                p.small { "어떤 번호를 고르든 1등 확률은 8,145,060분의 1로 같아요. 만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
            }
        }
    })
}

/// 동물 그림 목록. `skip`은 지금 보고 있는 동물
fn animals(dreams: &[Dream], up: &str, skip: Option<&str>) -> Markup {
    html! {
        ul.animals { @for d in dreams.iter().filter(|d| Some(d.slug.as_str()) != skip) {
            li { a href={ (up) (d.slug) ".html" } { (PreEscaped(&d.art)) b { (d.name) " 꿈" } } }
        } }
    }
}

pub fn dream_index(ctx: &Ctx, dreams: &[Dream]) -> Markup {
    let title = "꿈해몽: 동물과 행동으로 찾기 | 운세연구소";
    let desc = "뱀, 돼지, 개, 여우, 곰, 문어, 두꺼비 꿈을 따라오는, 무는, 감는, 집에 들어오는 장면으로 나눠 찾아보세요.";
    layout(ctx, Head { path: "dream/index.html", title, description: desc, active: "dream/index.html" }, html! {
        section.dream-hero.finder {
            div {
                h1 { span { "어젯밤 꿈에" } " " span { "무엇이 나왔나요?" } }
                label for="q" { "꿈을 짧게 적어 보세요" }
                input #q type="search" placeholder="예: 여우가 따라오는 꿈" autocomplete="off";
            }
            div #zoo { (animals(dreams, "", None)) }
        }
        section.acts #scenes {
            h2 { "무슨 일이 있었는지로 찾기" }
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
                input #q type="search" placeholder="예: 따라오는, 물린, 검은" autocomplete="off";
                ul #scenes { @for s in &d.scenes {
                    li data-keys={ (d.name) " " (s.title) " " (s.keys) } { a href={ "#" (s.id) } { (s.title) } }
                } }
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
        section.dreams {
            h2 { "다른 동물 꿈" }
            (animals(dreams, "", Some(&d.slug)))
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
