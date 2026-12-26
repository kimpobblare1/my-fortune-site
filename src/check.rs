//! 고른 번호 여섯 개를 지난 모든 회차와 맞춰 본다. 사이트 생성기와 브라우저가 함께 쓴다.
use crate::zodiac::{Element, ZODIAC};
use maud::{html, Markup};

pub type Six = [u32; 6];

pub struct Row<'a> { pub no: usize, pub date: &'a str, pub nums: [u32; 6], pub bonus: u32, pub prizes: Option<[i64; 5]>, pub winners: Option<[i64; 5]> }

/// 회차,날짜,번호1~6,보너스[,1등~5등 당첨금[,1등~5등 당첨자 수]]
pub fn row(line: &str) -> Option<Row<'_>> {
    let f: Vec<&str> = line.trim().split(',').collect();
    let mut nums = [0; 6];
    for (n, s) in nums.iter_mut().zip(f.get(2..8)?) { *n = s.parse().ok()?; }
    let five = |r| f.get(r).and_then(|p: &[&str]| p.iter().map(|x| x.parse().ok()).collect::<Option<Vec<i64>>>()?.try_into().ok());
    let (prizes, winners) = (five(9..14), five(14..19));
    Some(Row { no: f[0].parse().ok()?, date: f[1], nums, bonus: f[8].parse().ok()?, prizes, winners })
}

pub fn place(hits: usize, bonus: bool) -> Option<usize> {
    match (hits, bonus) { (6, _) => Some(1), (5, true) => Some(2), (5, false) => Some(3), (4, _) => Some(4), (3, _) => Some(5), _ => None }
}

/// 1~87회는 한 게임에 2,000원, 88회부터 1,000원
pub fn price(no: usize) -> i64 { if no <= 87 { 2000 } else { 1000 } }

/// 매주 한 게임씩 살 때 등수마다 몇 해에 한 번꼴로 맞는지 (확률의 역수를 한 해 52.18주로 나눈 값)
const OFTEN: [&str; 5] = ["약 15만 6천 년에 한 번꼴", "약 2만 6천 년에 한 번꼴", "약 680년에 한 번꼴", "약 14년에 한 번꼴", "약 10달에 한 번꼴"];

pub fn valid(mut n: Six) -> Option<Six> {
    n.sort_unstable();
    (n[0] >= 1 && n[5] <= 45 && n.windows(2).all(|w| w[0] < w[1])).then_some(n)
}

pub fn comma(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    out
}

/// 하도에서 끝자리로 나눈 오행
pub fn element(n: u32) -> Element {
    match n % 5 { 1 => Element::Water, 2 => Element::Fire, 3 => Element::Wood, 4 => Element::Metal, _ => Element::Earth }
}

pub fn balls(nums: &[u32], mine: Option<&Six>, bonus: Option<u32>) -> Markup {
    let hit = |n: &u32| mine.is_some_and(|m| m.contains(n));
    html! { ol.balls {
        @for n in nums { li class={ "c" ((n - 1) / 10) @if hit(n) { " hit" } } { (n) @if hit(n) { span.vh { " 맞음" } } } }
        @if let Some(b) = bonus { li.plus aria-hidden="true" { "+" } li class={ "c" ((b - 1) / 10) @if hit(&b) { " hit" } } { span.vh { "보너스 " } (b) } }
    } }
}

pub fn day(iso: &str) -> String {
    let mut p = iso.split('-').map(|x| x.trim_start_matches('0'));
    format!("{}년 {}월 {}일", p.next().unwrap_or(""), p.next().unwrap_or(""), p.next().unwrap_or(""))
}

pub fn view(data: &str, mine: Six) -> Markup {
    let Some(mine) = valid(mine) else { return html! { p.error role="alert" { "1부터 45까지 서로 다른 번호 여섯 개를 골라 주세요." } } };
    let rows: Vec<Row> = data.lines().filter_map(row).collect();
    let total = rows.len();
    let spent: i64 = rows.iter().map(|r| price(r.no)).sum();
    let mut won = 0;
    let mut wins: Vec<(usize, &Row, Option<i64>)> = Vec::new();
    for r in rows.iter().rev() {
        let hits = r.nums.iter().filter(|n| mine.contains(n)).count();
        if let Some(p) = place(hits, mine.contains(&r.bonus)) {
            // 1등이 없던 회차는 0원으로 적혀 있어서 금액을 비워 둔다
            let prize = r.prizes.map(|x| x[p - 1]).filter(|x| *x > 0).or((p == 5).then_some(5000));
            won += prize.unwrap_or(0);
            wins.push((p, r, prize));
        }
    }
    wins.sort_by_key(|w| w.0);
    let count = |p: usize| wins.iter().filter(|w| w.0 == p).count();
    let all = 8_145_060.0;
    let expect = [1.0, 6.0, 228.0, 11_115.0, 182_780.0].map(|w| w / all * total as f64);
    let best = wins.first().map(|w| w.0);
    let (top, rest): (Vec<_>, Vec<_>) = wins.iter().partition(|w| w.0 <= 4);
    let mut five = [Element::Wood, Element::Fire, Element::Earth, Element::Metal, Element::Water].map(|e| (e, mine.iter().filter(|n| element(**n) == e).count()));
    five.sort_by_key(|x| std::cmp::Reverse(x.1));
    let strong: Vec<_> = five.iter().filter(|x| x.1 == five[0].1).map(|x| x.0).collect();
    let item = |w: &&(usize, &Row, Option<i64>)| html! { li {
        b { (w.0) "등" }
        div { p { (w.1.no) "회, " (day(w.1.date)) @if let Some(p) = w.2 { ", " (comma(p)) "원" } } (balls(&w.1.nums, Some(&mine), Some(w.1.bonus))) }
    } };
    html! {
        section.past {
            h2 { @match best {
                Some(5) => { "가장 좋은 성적은 5등이에요" }
                Some(p) => { (p) "등에 든 적이 있어요" }
                None => { "아직 5등에도 든 적이 없어요" }
            } }
            (balls(&mine, None, None))
            p { "1회부터 " (total) "회까지 매주 한 게임씩 이 번호를 샀다면 이런 결과가 나왔어요." }
            table.ranks {
                thead { tr { th scope="col" { "등수" } th scope="col" { "내 번호" } th scope="col" { "아무 번호나 골랐을 때" } } }
                tbody { @for p in 1..=5 { tr { th scope="row" { (p) "등" } td { b { (count(p)) "번" } } td { @if p >= 4 { "평균 " (format!("{:.1}", expect[p - 1])) "번" br; span.often { (OFTEN[p - 1]) } } @else { (OFTEN[p - 1]) } } } } }
            }
            dl.sum {
                div { dt { "쓴 돈" } dd { (comma(spent)) "원" } }
                div { dt { "받은 당첨금" } dd { (comma(won)) "원" } }
            }
            p.small { "‘몇 년에 한 번꼴’은 매주 한 게임씩 살 때의 평균이에요. 당첨금은 세금을 떼기 전 1인당 금액이에요." }
        }
        @if !top.is_empty() { section.past { h2 { "4등 이상 맞은 회차" } ol.hits { @for w in &top { (item(w)) } } } }
        @if !rest.is_empty() { section.past { details { summary { "5등 " (rest.len()) "번 모두 보기" } ol.hits { @for w in &rest { (item(w)) } } } } }
        section.past {
            h2 { "이 번호에 담긴 오행" }
            ul.five { @for (e, n) in five { @if n > 0 { li { b { (e.name()) } span { (n) "개" } } } } }
            p {
                @if strong.len() == 1 {
                    @let kin: Vec<_> = ZODIAC.iter().filter(|z| z.element == strong[0]).map(|z| z.name).collect();
                    (strong[0].name()) "의 숫자가 가장 많아요. 띠로는 " (kin.join(", ")) "띠와 같은 기운이에요."
                } @else { (strong.iter().map(|e| e.name()).collect::<Vec<_>>().join(", ")) "의 숫자가 똑같이 많아요. 한쪽으로 치우치지 않은 번호예요." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DATA: &str = include_str!("../data/history.csv");

    #[test]
    fn past_wins() {
        // 1255회 당첨번호를 그대로 넣으면 1등이 나와야 한다
        let page = view(DATA, [45, 4, 14, 16, 23, 31]).into_string();
        assert!(page.contains("1등에 든 적이 있어요") && page.contains("1255회, 2026년 12월 19일"));
        assert!(page.contains("1,342,000원"));
        // 번호 하나를 보너스 27로 바꾸면 2등
        assert!(view(DATA, [4, 14, 16, 23, 31, 27]).into_string().contains("2등에 든 적이 있어요"));
        assert!(view(DATA, [4, 14, 16, 23, 31, 1]).into_string().contains("3등에 든 적이 있어요"));
        assert!(view(DATA, [1, 1, 2, 3, 4, 5]).into_string().contains("서로 다른"));
    }

    #[test]
    fn rows_without_prizes() {
        let r = row("1256,2026-12-26,1,2,3,4,5,6,7").unwrap();
        assert!(r.prizes.is_none() && r.bonus == 7);
        assert_eq!(DATA.lines().filter_map(row).count(), 1255);
        assert_eq!((comma(5), comma(1000), comma(2038660849)), ("5".into(), "1,000".into(), "2,038,660,849".into()));
    }
}
