//! 사주와 띠 찾기 결과 화면. 브라우저 안에서 실행되며 입력값은 밖으로 나가지 않는다.
use crate::calendar::{Date, STEMS};
use crate::lunar::{self, Lunar};
use crate::saju::{branch_god, god, ipchun, saju, Pillar, Strength, GROUPS, HOURS};
use crate::zodiac::{relation, Tone, ZODIAC};
use maud::{html, Markup};

const STEM_HANJA: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCH_HANJA: [&str; 12] = ["子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥"];
const ELEMENTS: [(&str, &str); 5] = [
    ("목", "나무처럼 자라는 기운. 시작하고 배우고 넓히는 힘이에요."),
    ("화", "불처럼 드러나는 기운. 표현하고 이끌고 분위기를 바꾸는 힘이에요."),
    ("토", "흙처럼 받쳐 주는 기운. 약속을 지키고 사람을 모으는 힘이에요."),
    ("금", "쇠처럼 다듬는 기운. 정리하고 판단하고 끝맺는 힘이에요."),
    ("수", "물처럼 흐르는 기운. 생각하고 알아채고 맞춰 가는 힘이에요."),
];
/// 일간 열 가지: (비유, 풀이)
const DAY_STEMS: [(&str, &str); 10] = [
    ("곧게 자라는 큰 나무", "한번 정한 방향으로 쭉 뻗어 나가는 사람이에요. 앞장서는 일에 어울리고 자존심이 세요. 부러지기 전에 굽히는 법을 익히면 훨씬 멀리 가요."),
    ("바람을 타는 풀과 덩굴", "부드럽지만 끈질긴 사람이에요. 환경에 맞춰 길을 찾는 재주가 있고 사람을 통해 기회를 얻어요. 기댈 곳을 잘 고르는 것이 관건이에요."),
    ("하늘에 뜬 해", "숨기는 것이 없고 어디서나 눈에 띄어요. 밝은 기운으로 사람을 모으지만 금세 달아올랐다 식기도 해요. 끝까지 챙겨 줄 짝과 일하면 좋아요."),
    ("어둠을 밝히는 촛불", "가까운 사람을 세심하게 살피는 따뜻한 사람이에요. 집중하면 무섭게 파고들어요. 마음을 태우며 참는 버릇이 있으니 서운함은 작을 때 말하세요."),
    ("자리를 지키는 큰 산", "믿음직하고 쉽게 흔들리지 않아요. 사람들이 의지하러 와요. 속을 잘 보여 주지 않아 오해를 사기도 하니 먼저 한마디 건네 보세요."),
    ("곡식을 키우는 밭", "받아들이고 길러 내는 재주가 있어요. 꼼꼼하고 실속을 챙겨요. 남의 짐까지 떠안기 쉬우니 내 밭에 심을 것부터 정하세요."),
    ("다듬기 전의 무쇠", "결단이 빠르고 의리가 있어요. 어려운 일일수록 힘을 내요. 말이 직선이라 상처를 줄 수 있으니 옳은 말일수록 천천히 하세요."),
    ("빛나는 보석과 칼날", "기준이 높고 감각이 섬세해요. 맡은 일을 깔끔하게 끝내요. 작은 흠에 오래 마음을 쓰니 충분히 잘했다는 말을 스스로에게 해 주세요."),
    ("쉬지 않고 흐르는 큰 강", "생각의 폭이 넓고 새로운 곳에 겁이 없어요. 여러 일을 한꺼번에 굴리는 재주가 있어요. 둑이 없으면 흩어지니 마감과 순서를 정해 두세요."),
    ("조용히 스미는 비", "눈치가 빠르고 상상력이 풍부해요. 드러나지 않게 큰일을 돕는 사람이에요. 걱정을 미리 당겨 하는 편이니 생각은 적어서 밖으로 꺼내세요."),
];
/// 십성 묶음: (이름풀이, 많을 때)
const GROUP_TEXT: [(&str, &str); 5] = [
    ("나와 어깨를 나란히 하는 기운", "스스로 정하고 스스로 책임질 때 힘이 나요. 동료와 역할을 분명히 나누면 다툼이 줄어요."),
    ("내가 만들고 드러내는 기운", "말, 글, 손재주로 나를 보여 줄 때 길이 열려요. 시작만큼 마무리에 신경 쓰면 결과가 커져요."),
    ("내가 다루고 거두는 기운", "현실 감각이 좋고 결과를 만들어 내요. 들어온 것을 지키는 규칙을 하나 정해 두면 든든해요."),
    ("나를 다듬는 규칙의 기운", "책임이 있는 자리에서 자라요. 스스로를 너무 몰아붙이지 않도록 쉬는 날을 먼저 적어 두세요."),
    ("나를 채워 주는 기운", "배우고 이해하는 힘이 커요. 생각에 머물지 말고 작게라도 해 보면 배운 것이 내 것이 돼요."),
];
const DECADE_TEXT: [&str; 5] = [
    "독립하고 동료를 얻는 시기", "재능을 펼치고 표현하는 시기", "일의 결과와 돈을 다루는 시기",
    "책임과 자리가 생기는 시기", "배우고 도움을 받는 시기",
];

pub struct Input {
    pub y: i64, pub m: i64, pub d: i64,
    pub lunar: bool, pub leap: bool,
    /// HOURS의 번호. 모르면 None
    pub hour: Option<usize>,
    pub male: bool,
    pub today: Date,
}

fn solar(i: &Input) -> Result<Date, &'static str> {
    let date = if i.lunar {
        lunar::to_solar(Lunar { y: i.y, m: i.m, d: i.d, leap: i.leap })
            .ok_or(if i.leap { "그해에는 그 달이 윤달이 아니에요. 윤달 표시를 빼고 다시 해 보세요." } else { "음력에 없는 날짜예요. 음력 한 달은 29일이나 30일까지예요." })?
    } else {
        Date::parse(&format!("{}-{}-{}", i.y, i.m, i.d)).ok_or("달력에 없는 날짜예요. 월과 일을 다시 확인해 주세요.")?
    };
    if date.y < 1901 { return Err("1901년 이후에 태어난 날짜만 볼 수 있어요."); }
    if date.jdn() > i.today.jdn() { return Err("아직 오지 않은 날짜예요. 태어난 해를 다시 확인해 주세요."); }
    Ok(date)
}

fn error(msg: &str) -> Markup { html! { p.error role="alert" { (msg) } } }

fn long(d: Date) -> String { format!("{}년 {}월 {}일", d.y, d.m, d.d) }
fn lunar_long(l: Lunar) -> String { format!("{}년 {}{}월 {}일", l.y, if l.leap { "윤" } else { "" }, l.m, l.d) }
fn name(p: Pillar) -> String { format!("{}{}", STEMS[p.0], ZODIAC[p.1].branch) }
fn clock(min: u32) -> String { format!("{}시 {:02}분", min / 60, min % 60) }

/// 설날로 나눈 띠 번호
fn zodiac_of(date: Date) -> usize {
    (lunar::from_solar(date).map_or(date.y, |l| l.y) - 4).rem_euclid(12) as usize
}

/// 생일로 띠 찾기, 음력·양력 바꾸기
pub fn birthday(i: &Input) -> Markup {
    let date = match solar(i) { Ok(d) => d, Err(e) => return error(e) };
    let Some(l) = lunar::from_solar(date) else { return error("음력을 계산할 수 없는 날짜예요.") };
    let z = &ZODIAC[zodiac_of(date)];
    let (ip, ip_min) = ipchun(date.y);
    let by_ipchun = (if date.jdn() >= ip.jdn() { date.y } else { date.y - 1 } - 4).rem_euclid(12) as usize;
    let had = (i.today.m, i.today.d) >= (date.m, date.d);
    let age = i.today.y - date.y - if had { 0 } else { 1 };
    html! {
        div.found {
            p.big { (z.name) "띠" }
            dl {
                div { dt { "양력 생일" } dd { (long(date)) " " (date.weekday_name()) "요일" } }
                div { dt { "음력 생일" } dd { (lunar_long(l)) } }
                div { dt { "태어난 해" } dd { (name(((l.y - 4).rem_euclid(10) as usize, (l.y - 4).rem_euclid(12) as usize))) "년" } }
                div { dt { "만 나이" } dd { (age) "세" } }
            }
            @if z.name != ZODIAC[by_ipchun].name {
                p.notice { "설날과 입춘 사이에 태어났어요. 생활에서 쓰는 띠는 " (z.name) "띠지만, 사주에서는 입춘(" (ip.m) "월 " (ip.d) "일 " (clock(ip_min)) ")을 기준으로 " (ZODIAC[by_ipchun].name) "띠로 봐요." }
            }
            p.links {
                a href={ "2027/" (z.slug) ".html" } { "2027년 " (z.name) "띠 운세" }
                a href={ "zodiac/" (z.slug) ".html" } { (z.name) "띠 성격과 궁합" }
            }
        }
    }
}

fn pillar(label: &str, p: Option<Pillar>, me: usize, is_day: bool) -> Markup {
    let Some((s, b)) = p else {
        return html! { li.unknown { p.when { (label) } p.char { "?" } p.char { "?" } p.gods { "시간을 몰라요" } } };
    };
    html! {
        li class=[is_day.then_some("me")] {
            p.when { (label) }
            p class={ "char e" (s / 2) } { (STEMS[s]) span { (STEM_HANJA[s]) } }
            p class={ "char e" (ZODIAC[b].element.index()) } { (ZODIAC[b].branch) span { (BRANCH_HANJA[b]) } }
            p.gods { @if is_day { "나" } @else { (god(me, s).1) } ", " (branch_god(me, b).1) }
        }
    }
}

/// 사주 풀이
pub fn reading(i: &Input) -> Markup {
    let date = match solar(i) { Ok(d) => d, Err(e) => return error(e) };
    let s = saju(date, i.hour);
    let me = s.day.0;
    let counts = s.elements();
    let total: usize = counts.iter().sum();
    let most = (0..5).rev().max_by_key(|&k| counts[k]).unwrap_or(0);
    let missing: Vec<usize> = (0..5).filter(|&k| counts[k] == 0).collect();
    let groups = s.groups();
    let top = (0..5).rev().max_by_key(|&k| groups[k]).unwrap_or(0);
    let (help, strength) = s.strength();
    let had = (i.today.m, i.today.d) >= (date.m, date.d);
    let age = i.today.y - date.y - if had { 0 } else { 1 };
    let year27 = god(me, 3);
    let today = i.today.ganzhi().1;
    let tie = relation(s.day.1, today);
    html! {
        section.chart {
            h2 { (name(s.day)) "일에 태어난 나" }
            p { "양력 " (long(date)) @if let Some(l) = lunar::from_solar(date) { ", 음력 " (lunar_long(l)) } @if let Some(h) = i.hour { ", " (HOURS[h].0) } }
            ol.pillars {
                (pillar("태어난 해", Some(s.year), me, false))
                (pillar("태어난 달", Some(s.month), me, false))
                (pillar("태어난 날", Some(s.day), me, true))
                (pillar("태어난 시", s.hour, me, false))
            }
            @if let Some(m) = s.term_today {
                p.notice { "태어난 날 " (clock(m)) " 무렵에 절기가 바뀌었어요. 태어난 시각이 그 앞뒤라면 태어난 달의 두 글자가 달라질 수 있어요." }
            }
        }
        section.answers {
            article {
                h2 { (DAY_STEMS[me].0) " 같은 사람" }
                p { (DAY_STEMS[me].1) }
            }
            article {
                h2 { (GROUPS[top]) "이 가장 힘이 세요" }
                p { (GROUP_TEXT[top].0) "이에요. " (GROUP_TEXT[top].1) }
            }
            article {
                h2 { @match strength { Strength::Strong => "혼자서도 밀고 나가는 사주", Strength::Even => "균형이 잡힌 사주", Strength::Weak => "함께할 때 커지는 사주" } }
                p {
                    "나를 돕는 기운이 " (help) "%라서 "
                    @match strength {
                        Strength::Strong => "신강한 편이에요. 힘을 쌓기보다 쓰는 일, 곧 표현하고 벌고 책임지는 일에서 균형이 맞아요.",
                        Strength::Even => "어느 쪽으로도 크게 기울지 않은 편이에요. 상황에 따라 앞장설 수도, 뒤에서 받칠 수도 있어요.",
                        Strength::Weak => "신약한 편이에요. 약하다는 뜻이 아니라 쓰는 곳이 많다는 뜻이에요. 배움과 좋은 동료가 힘을 채워 줘요.",
                    }
                }
            }
        }
        section.elements {
            h2 { "여덟 글자의 오행" }
            ul { @for (k, n) in counts.iter().enumerate() {
                li { b { (ELEMENTS[k].0) } span.bar { span class={ "fill b" (k) } style={ "width:" (n * 100 / total) "%" } {} } span { (n) "글자" } }
            } }
            p { b { (ELEMENTS[most].0) } (if matches!(most, 0 | 3) { "이" } else { "가" }) " 가장 많아요. " (ELEMENTS[most].1) }
            @if let Some(last) = missing.last() { p { (missing.iter().map(|&k| ELEMENTS[k].0).collect::<Vec<_>>().join(", ")) (if matches!(last, 0 | 3) { "은" } else { "는" }) " 겉으로 드러나지 않았어요. 없다고 나쁜 것이 아니라 의식해서 챙기면 좋은 쪽이라는 뜻이에요." } }
        }
        section.flow {
            h2 { "열 해마다 바뀌는 흐름" }
            ol { @for (from, p) in s.decades(i.male) {
                @let now = age >= from && age < from + 10;
                li class=[now.then_some("now")] {
                    b { (from) "~" (from + 9) "세" } span { (name(p)) ", " (god(me, p.0).1) }
                    p { (DECADE_TEXT[god(me, p.0).0]) @if now { " (지금)" } }
                }
            } }
            p.small { "만 나이로 셈했고, 시작 나이는 한 살 안팎으로 다를 수 있어요." }
        }
        section.answers {
            article {
                h2 { "2027년은 " (year27.1) "의 해" }
                p { "정미년의 ‘정’이 나에게는 " (GROUP_TEXT[year27.0].0) "이에요. " (DECADE_TEXT[year27.0]) "로 보고 계획을 세워 보세요." }
                a href={ "2027/" (ZODIAC[zodiac_of(date)].slug) ".html" } { (ZODIAC[zodiac_of(date)].name) "띠 신년운세 이어 보기" }
            }
            article {
                h2 { "오늘은 " @match tie.tone() { Tone::Good => "손발이 맞는 날", Tone::Care => "한 번 더 살필 날", Tone::Plain => "평소처럼 지낼 날" } }
                p { "오늘은 " (name(i.today.ganzhi())) "일이에요. 태어난 날의 ‘" (ZODIAC[s.day.1].branch) "’와 오늘의 ‘" (ZODIAC[today].branch) "’는 " (tie.label()) " 관계예요. " (tie.meaning()) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(y: i64, m: i64, d: i64, lunar: bool) -> Input {
        Input { y, m, d, lunar, leap: false, hour: None, male: true, today: Date { y: 2026, m: 12, d: 23 } }
    }

    #[test]
    fn finds_zodiac() {
        // 통계에 있던 검색어: 67년 음력 1월 2일생 띠
        let h = birthday(&input(1967, 1, 2, true)).into_string();
        assert!(h.contains("양띠") && h.contains("1967년 2월 10일"), "{h}");
        // 1967년 1월생은 말띠
        assert!(birthday(&input(1967, 1, 20, false)).into_string().contains("말띠"));
        assert!(birthday(&input(2026, 12, 25, false)).into_string().contains("아직 오지 않은"));
        assert!(birthday(&input(1990, 2, 31, false)).into_string().contains("없는 날짜"));
    }

    #[test]
    fn every_reading_renders() {
        let mut d = Date { y: 1930, m: 1, d: 1 };
        while d.y < 2026 {
            for hour in [None, Some(0), Some(12)] {
                let h = reading(&Input { hour, ..input(d.y, d.m, d.d, false) }).into_string();
                assert!(h.contains("에 태어난 나"));
            }
            d = d.plus(17);
        }
    }
}
