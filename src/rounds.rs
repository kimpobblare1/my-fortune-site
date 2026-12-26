//! 역대 당첨번호: 한 회차의 결과와 띠별 번호가 몇 개 맞았는지. 사이트 생성기와 브라우저가 함께 쓴다.
use crate::calendar::Date;
use crate::check::{balls, comma, day, place, row, Row};
use crate::lotto;
use crate::zodiac::ZODIAC;
use maud::{html, Markup};

/// 띠별 번호를 추첨 전에 올리기 시작한 회차
pub const START: usize = 1256;

fn picks(r: &Row, z: usize) -> [u32; 6] {
    let mut out = [0; 6];
    if let Some(d) = Date::parse(r.date) { for (o, p) in out.iter_mut().zip(lotto::picks(d, z)) { *o = p.number; } }
    out
}

/// 많이 맞은 띠부터: (띠, 번호, 맞은 개수)
fn ranking(r: &Row) -> Vec<(usize, [u32; 6], usize)> {
    let mut v: Vec<_> = (0..12).map(|z| { let p = picks(r, z); (z, p, p.iter().filter(|n| r.nums.contains(n)).count()) }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.2));
    v
}

fn best(v: &[(usize, [u32; 6], usize)]) -> String {
    let top = v[0].2;
    if top == 0 { return "맞은 띠가 없었어요".into(); }
    let names: Vec<_> = v.iter().filter(|x| x.2 == top).map(|x| ZODIAC[x.0].name).collect();
    if names.len() > 4 { format!("{}띠 등 {}개 띠가 {top}개", names[..2].join(", "), names.len()) } else { format!("{}띠 {top}개", names.join(", ")) }
}

pub fn detail(r: &Row) -> Markup {
    let v = ranking(r);
    html! {
        h2 { (r.no) "회 당첨번호" }
        p.when-drawn { (day(r.date)) " 추첨" }
        (balls(&r.nums, None, Some(r.bonus)))
        @if let (Some(prize), Some(won)) = (r.prizes, r.winners) {
            table.ranks {
                thead { tr { th scope="col" { "등수" } th scope="col" { "당첨" } th scope="col" { "한 게임 당첨금" } } }
                tbody { @for i in 0..5 { tr { th scope="row" { (i + 1) "등" } td { (comma(won[i])) "게임" } td { @if won[i] == 0 { "당첨 없음" } @else { (comma(prize[i])) "원" } } } } }
            }
        }
        h3 { "띠별 번호는 몇 개 맞았을까요?" }
        p { @if v[0].2 == 0 { "이 회차는 맞은 띠가 없었어요." } @else { "가장 많이 맞은 띠는 " b { (best(&v)) } "예요." } }
        table.nums.by-zodiac {
            thead { tr { th scope="col" { "띠" } th scope="col" { "번호" } th scope="col" { "맞음" } } }
            tbody { @for (z, n, hit) in &v { tr { th scope="row" { (ZODIAC[*z].name) } td { (balls(n, Some(&r.nums), None)) } td.count {
                b { (hit) "개" } @if let Some(p) = place(*hit, n.contains(&r.bonus)) { br; (p) "등" }
            } } } }
        }
        p.small { @if r.no >= START { "추첨 전에 띠별 로또에 올린 번호예요. 보너스 번호는 맞은 개수에 넣지 않았어요." } @else { (START) "회부터 번호를 올렸어요. 이 회차는 지금과 같은 방법으로 계산해 본 번호예요." } }
    }
}

pub fn list(rows: &[Row]) -> Markup {
    html! { @for r in rows { li {
        div { b { (r.no) "회" } span { (r.date.replace('-', ".")) } }
        (balls(&r.nums, None, Some(r.bonus)))
        p { (best(&ranking(r))) " " a href={ "#" (r.no) } { "띠별 결과 보기" span.vh { " " (r.no) "회" } } }
    } } }
}

/// 한 회차. 없으면 안내를 돌려준다
pub fn find(data: &str, no: usize) -> Markup {
    match data.lines().filter_map(row).find(|r| r.no == no) {
        Some(r) => detail(&r),
        None => html! { p.error role="alert" { (no) "회 결과가 없어요. 1회부터 " (data.lines().filter_map(row).map(|r| r.no).max().unwrap_or(0)) "회까지 볼 수 있어요." } },
    }
}

/// `before`보다 앞선 회차를 최근 순서로 `count`개
pub fn before(data: &str, before: usize, count: usize) -> Markup {
    let mut v: Vec<Row> = data.lines().filter_map(row).filter(|r| r.no < before).collect();
    v.sort_by_key(|r| std::cmp::Reverse(r.no));
    v.truncate(count);
    list(&v)
}

#[cfg(test)]
mod tests {
    use super::*;
    const L: &str = "1256,2026-12-26,9,10,15,21,23,40,28,2011547200,66169316,1687540,50000,5000,15,76,2980,160184,2729927";

    #[test]
    fn hits_of_1256() {
        let r = row(L).unwrap();
        let v = ranking(&r);
        // 용띠 2 10 22 23 25 40, 원숭이띠 4 9 18 25 35 39
        assert_eq!(v.iter().find(|x| x.0 == 4).unwrap().2, 3);
        assert_eq!(v.iter().find(|x| x.0 == 8).unwrap().2, 1);
        assert_eq!(v[0].0, 4);
        let page = detail(&r).into_string();
        assert!(page.contains("용띠 3개") && page.contains("2,011,547,200원") && page.contains("추첨 전에 띠별 로또에 올린"));
        assert!(find(L, 3).into_string().contains("1256회까지"));
        assert!(before(L, 1256, 5).into_string().is_empty());
    }
}
