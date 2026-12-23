//! "정말 그럴까?" 직접 세어 보는 글. 숫자와 그래프는 data/history.csv로 만들 때마다 다시 계산한다.
use crate::calendar::Date;
use crate::lotto;
use crate::pages::{layout, Ctx, Head, ZODIAC_ART};
use crate::zodiac::ZODIAC;
use maud::{html, Markup, PreEscaped};
use std::{error::Error, fs, path::Path};

pub const PATH: &str = "lab/zodiac-lotto.html";
/// 운영자가 확인하기 전까지는 `--all`로 만들 때만 나온다. 공개할 날짜를 적으면 그날부터 나온다.
pub const OPEN: Option<&str> = None;

/// 1~87회는 한 게임에 2,000원, 88회부터 1,000원
fn price(no: i64) -> i64 { if no <= 87 { 2000 } else { 1000 } }

struct Tally { hits: Vec<usize>, prizes: [usize; 5], won: i64 }
impl Tally {
    fn mean(&self, from: usize, to: usize) -> f64 { self.hits[from..to].iter().sum::<usize>() as f64 / (to - from) as f64 }
    fn all(&self) -> f64 { self.mean(0, self.hits.len()) }
}

pub struct Lab { draws: usize, spent: i64, by: Vec<Tally> }

pub fn run(path: &Path) -> Result<Lab, Box<dyn Error>> {
    let mut lab = Lab { draws: 0, spent: 0, by: (0..12).map(|_| Tally { hits: vec![], prizes: [0; 5], won: 0 }).collect() };
    for line in fs::read_to_string(path)?.lines().skip(1) {
        let bad = || format!("{}: {line}", path.display());
        let f: Vec<&str> = line.split(',').collect();
        let date = f.get(1).and_then(|d| Date::parse(d)).ok_or_else(bad)?;
        let n: Vec<i64> = f[2..].iter().map(|x| x.parse()).collect::<Result<_, _>>().map_err(|_| bad())?;
        lab.draws += 1;
        if n.len() != 12 || lotto::draw_no(date) != lab.draws as i64 { return Err(bad().into()); }
        lab.spent += price(lab.draws as i64);
        for (z, t) in lab.by.iter_mut().enumerate() {
            let p = lotto::picks(date, z);
            let hit = p.iter().filter(|p| n[..6].contains(&(p.number as i64))).count();
            let bonus = p.iter().any(|p| p.number as i64 == n[6]);
            t.hits.push(hit);
            let place = match (hit, bonus) { (6, _) => 0, (5, true) => 1, (5, false) => 2, (4, _) => 3, (3, _) => 4, _ => continue };
            t.prizes[place] += 1;
            t.won += n[7 + place];
        }
    }
    Ok(lab)
}

fn comma(n: i64) -> String {
    let s = n.to_string();
    s.bytes().rev().collect::<Vec<_>>().chunks(3).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(",").chars().rev().collect()
}
fn man(n: i64) -> String { format!("{:.1}만 원", n as f64 / 10_000.0).replace(".0만", "만") }

/// 아무 번호나 골랐을 때 k개 맞을 확률
fn chance(k: u64) -> f64 {
    let c = |n: u64, r: u64| (0..r).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64);
    c(6, k) * c(39, 6 - k) / c(45, 6)
}

pub fn page(ctx: &Ctx, lab: &Lab) -> Markup {
    let n = lab.draws;
    let games = n * 12;
    let half = n.div_ceil(2);
    let mut order: Vec<usize> = (0..12).collect();
    order.sort_by(|&a, &b| lab.by[b].all().total_cmp(&lab.by[a].all()));
    let (top, last) = (order[0], order[11]);
    let name = |z: usize| ZODIAC[z].name;
    // 무작위로 고른 사람 100명 가운데 95명이 들어가는 범위
    let spread = 1.96 * (6.0 * 6.0 / 45.0 * (39.0 / 45.0) * (39.0 / 44.0) / n as f64).sqrt();
    let (low, high) = (0.8 - spread, 0.8 + spread);
    let outside: Vec<usize> = order.iter().copied().filter(|&z| !(low..=high).contains(&lab.by[z].all())).collect();
    let count = |k: usize| lab.by.iter().flat_map(|t| &t.hits).filter(|h| **h == k).count();
    let prize = |k: usize| lab.by.iter().map(|t| t.prizes[k]).sum::<usize>();
    let big: usize = (0..3).map(prize).sum();
    let best = (0..12).max_by_key(|&z| lab.by[z].won).unwrap_or(0);
    let worst = (0..12).min_by_key(|&z| lab.by[z].won).unwrap_or(0);
    let mean_won = lab.by.iter().map(|t| t.won).sum::<i64>() / 12;
    let best_names = (0..12).filter(|&z| lab.by[z].won == lab.by[best].won).map(|z| format!("{}띠", name(z))).collect::<Vec<_>>().join(", ");
    let first = |z: usize| lab.by[z].mean(0, half);
    let second = |z: usize| lab.by[z].mean(half, n);
    let rank = |z: usize, f: &dyn Fn(usize) -> f64| 1 + (0..12).filter(|&k| f(k) > f(z) + 1e-9).count();
    let hero = (0..12).min_by_key(|&z| rank(z, &first)).unwrap_or(0);
    let comeback = (0..12).min_by_key(|&z| rank(z, &second)).unwrap_or(0);

    // 그래프 1: 0.70~0.90 사이의 자리
    let at = |v: f64| format!("{:.2}%", (v - 0.70) / 0.20 * 100.0);
    // 그래프 3: 기울기
    let y = |v: f64| 250.0 - (v - 0.70) / 0.17 * 220.0;
    let title = format!("띠별 번호로 1회부터 {n}회까지 로또를 샀다면?");
    let desc = format!("열두 띠 번호를 지난 로또 {n}회에 모두 맞춰 봤어요. 가장 많이 맞힌 띠, 돌려받은 돈, 무작위와의 차이를 그래프로 정리했어요.");
    layout(ctx, Head { path: PATH, title: &format!("{title} | 운세연구소"), description: &desc, active: "lotto.html" }, html! {
        article.prose.lab {
            h1 { (title) }
            p { "운세연구소는 매주 띠별 로또 번호를 올려요. 그런데 이 방법, 정말 쓸모가 있을까요? 궁금해서 1회부터 " (comma(n as i64)) "회까지 지난 당첨번호에 모두 맞춰 봤어요." }
            div.answer {
                p { "결론부터 말하면, " b { "아무 번호나 고른 것과 다르지 않았어요." } }
                dl {
                    div { dt { "맞춰 본 게임" } dd { (comma(games as i64)) "개" } }
                    div { dt { "1등부터 3등까지" } dd { (big) "번" } }
                    div { dt { "돌려받은 돈" } dd { "쓴 돈의 " (format!("{:.0}", mean_won as f64 / lab.spent as f64 * 100.0)) "%" } }
                }
            }

            h2 { (name(top)) "띠가 가장 많이 맞혔어요. 그런데…" }
            p { "한 회에 여섯 개를 고르면 평균 0.8개가 맞는 것이 정상이에요. " (name(top)) "띠는 " (format!("{:.3}", lab.by[top].all())) "개로 1위, " (name(last)) "띠는 " (format!("{:.3}", lab.by[last].all())) "개로 꼴찌였어요." }
            figure {
                figcaption { b { "한 회에 맞은 번호 개수의 평균" } span { "노란 구간은 아무 번호나 고른 사람 100명 중 95명이 들어가는 범위예요" } }
                div.dots role="img" aria-label={ "띠별 평균. " @for &z in &order { (name(z)) " " (format!("{:.3}", lab.by[z].all())) "개, " } } {
                    @for &z in &order {
                        @let v = lab.by[z].all();
                        div.row { b { (name(z)) } div.track {
                            span.band-x style={ "left:" (at(low)) ";right:calc(100% - " (at(high)) ")" } {}
                            span.mid style={ "left:" (at(0.8)) } {}
                            span class={ "dot" @if z == top { " hot" } } style={ "left:" (at(v)) } {}
                        } span.val { (format!("{v:.3}")) } }
                    }
                    div.row.axis { b {} div.track { span style={ "left:" (at(0.75)) } { "0.75" } span style={ "left:" (at(0.8)) } { "0.8" } span style={ "left:" (at(0.85)) } { "0.85" } } span.val {} }
                }
            }
            p {
                @if outside.is_empty() { "열두 띠가 모두 노란 구간 안에 들어 있어요." }
                @else { (outside.iter().map(|&z| format!("{}띠", name(z))).collect::<Vec<_>>().join(", ")) "만 노란 구간을 살짝 벗어났어요. 스무 명이 뽑으면 한 명쯤은 벗어나는 범위라서, 열두 띠 가운데 하나가 벗어난 것은 이상한 일이 아니에요." }
                " 1위와 꼴찌의 차이는 한 회에 " (format!("{:.2}", lab.by[top].all() - lab.by[last].all())) "개예요. 열네 번쯤 사야 번호 하나를 더 맞히는 셈이에요."
            }

            h2 { "앞 절반의 1위는 뒤 절반에서 " (rank(hero, &second)) "위가 됐어요" }
            p { "정말 잘 맞는 띠가 있다면 계속 잘 맞아야 해요. 그래서 " (comma(n as i64)) "회를 앞뒤로 나눠 봤어요." }
            figure {
                figcaption { b { "앞 절반과 뒤 절반의 평균" } span { "앞은 1~" (half) "회, 뒤는 " (half + 1) "~" (n) "회예요" } }
                svg.slope viewBox="0 0 360 290" role="img" aria-label={ (name(hero)) "띠는 " (format!("{:.3}", first(hero))) "개에서 " (format!("{:.3}", second(hero))) "개로 내려가고, " (name(comeback)) "띠는 " (format!("{:.3}", first(comeback))) "개에서 " (format!("{:.3}", second(comeback))) "개로 올라갔어요" } {
                    g stroke="#c9d0d8" stroke-width="1" { line x1="98" y1="20" x2="98" y2="256" {} line x1="262" y1="20" x2="262" y2="256" {} }
                    @for z in (0..12).filter(|z| *z != hero && *z != comeback) { line x1="98" x2="262" y1=(format!("{:.1}", y(first(z)))) y2=(format!("{:.1}", y(second(z)))) stroke="#b4bcc7" stroke-width="2" {} }
                    @for (z, c) in [(hero, "#c8281c"), (comeback, "#2f56c0")] {
                        line x1="98" x2="262" y1=(format!("{:.1}", y(first(z)))) y2=(format!("{:.1}", y(second(z)))) stroke=(c) stroke-width="4" stroke-linecap="round" {}
                        circle cx="98" cy=(format!("{:.1}", y(first(z)))) r="6" fill=(c) stroke="#fff" stroke-width="2" {}
                        circle cx="262" cy=(format!("{:.1}", y(second(z)))) r="6" fill=(c) stroke="#fff" stroke-width="2" {}
                        text x="86" y=(format!("{:.1}", y(first(z)) + 5.0)) text-anchor="end" { (name(z)) "띠 " (rank(z, &first)) "위" }
                        text x="274" y=(format!("{:.1}", y(second(z)) + 5.0)) { (name(z)) "띠 " (rank(z, &second)) "위" }
                    }
                    text.foot x="98" y="280" text-anchor="middle" { "앞 절반" } text.foot x="262" y="280" text-anchor="middle" { "뒤 절반" }
                }
                p.key { "회색 선은 나머지 열 띠예요." }
            }
            p { "앞에서 1위였던 " (name(hero)) "띠는 " (rank(hero, &second)) "위로 떨어졌고, " (rank(comeback, &first)) "위였던 " (name(comeback)) "띠가 1위로 올라섰어요. 지난 성적은 다음 성적을 알려 주지 않았어요. 많이 나온 번호를 좇는 방법도 같은 이유로 믿기 어려워요." }

            h2 { "열 번 중 네 번은 하나도 못 맞혀요" }
            p { "평균 0.8개라고 하면 매번 하나쯤 맞을 것 같지만 실제로는 이렇게 나뉘어요." }
            figure {
                figcaption { b { (comma(games as i64)) "게임에서 맞은 개수" } span { "막대는 띠별 번호의 결과, 빨간 선은 계산으로 나온 무작위의 예상이에요" } }
                div.bars { @for k in 0..=4usize {
                    @let share = count(k) as f64 / games as f64 * 100.0;
                    div.row { b { (k) "개" } div.track {
                        span.fillbar style={ "width:" (format!("{:.2}%", share / 45.0 * 100.0)) } {}
                        span.expect style={ "left:" (format!("{:.2}%", chance(k as u64) * 100.0 / 45.0 * 100.0)) } {}
                    } span.val { (format!("{share:.1}")) "%" } }
                } }
                p.key { "다섯 개 이상은 " (games - (0..=4).map(count).sum::<usize>()) "번이었어요." }
            }
            p { "막대 끝과 빨간 선이 거의 붙어 있어요. 5등이 되는 세 개 맞기는 " (prize(4)) "번, 4등인 네 개 맞기는 " (prize(3)) "번 나왔어요." }

            h2 { (man(lab.spent)) "을 쓰고 평균 " (man(mean_won)) "을 돌려받았어요" }
            p { "띠마다 매주 한 게임씩 샀다고 치면 " (comma(n as i64)) "주 동안 " (comma(lab.spent)) "원이 들어요. 87회까지는 한 게임이 2,000원이었던 것도 넣어서 셈했어요." }
            figure {
                figcaption { b { "쓴 돈과 돌려받은 돈" } span { "세금을 떼기 전 금액이에요" } }
                div.bars.money { @for (label, v, class) in [("쓴 돈", lab.spent, "fillbar grey"), ("가장 많이", lab.by[best].won, "fillbar"), ("평균", mean_won, "fillbar"), ("가장 적게", lab.by[worst].won, "fillbar")] {
                    div.row { b { (label) } div.track { span class=(class) style={ "width:" (format!("{:.2}%", v as f64 / lab.spent as f64 * 100.0)) } {} } span.val { (man(v)) } }
                } }
                p.key { "가장 많이 돌려받은 것은 " (best_names) ", 가장 적은 것은 " (name(worst)) "띠예요." }
            }
            p { "로또는 판매액의 절반을 당첨금으로 나눠 주는데 왜 이만큼밖에 못 받았을까요? 당첨금의 대부분이 1등에서 3등에게 가기 때문이에요. 그 셋 가운데 하나라도 맞지 않으면 돌아오는 돈은 훨씬 적어요. 스물네 해 동안 매주 사도 그런 일은 좀처럼 일어나지 않아요." }

            h2 { "그럼 왜 계속 번호를 올리나요?" }
            p { "재미있으니까요. 띠와 오행으로 번호를 고르고 토요일 저녁에 맞춰 보는 시간은 그대로 즐거워요. 다만 어떤 방법도 확률을 바꾸지는 못해요. 번호를 비싸게 파는 곳이 있다면 이 글을 떠올려 주세요." }
            p { "앞으로의 결과는 " a href="../lotto.html" { "띠별 로또 번호" } "의 적중 기록에 매주 그대로 쌓을게요." }

            details {
                summary { "띠별 숫자를 표로 보기" }
                div.wide { table {
                    thead { tr { th { "띠" } th { "평균" } th { "앞 절반" } th { "뒤 절반" } th { "4등" } th { "5등" } th { "돌려받은 돈" } } }
                    tbody { @for &z in &order { @let t = &lab.by[z]; tr { td { (name(z)) } td { (format!("{:.3}", t.all())) } td { (format!("{:.3}", first(z))) } td { (format!("{:.3}", second(z))) } td { (t.prizes[3]) } td { (t.prizes[4]) } td { (comma(t.won)) "원" } } } }
                } }
            }
            details {
                summary { "이렇게 계산했어요" }
                ul {
                    li { "지금 쓰는 번호 고르기 방법을 지난 회차에 그대로 넣은 가상 실험이에요. 실제로 산 것이 아니에요." }
                    li { "당첨번호와 당첨금은 동행복권이 발표한 1회(2002년 12월 7일)부터 " (n) "회까지의 결과를 썼어요." }
                    li { "평균 0.8개는 6 × 6 ÷ 45로 나온 값이에요." }
                    li { "혹시 결과가 이상하면 " a href="../contact.html" { "알려 주세요" } ". 다시 세어 볼게요." }
                }
            }
            p.small { "만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
        }
        section.dreams { h2 { "내 띠는 이번 주 어떤가요?" }
            ul.animals.twelve.full { @for (i, z) in ZODIAC.iter().enumerate() { li { a href={ "../index.html#" (z.slug) } { (PreEscaped(ZODIAC_ART[i])) b { (z.name) "띠" } } } } }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_the_article() {
        let lab = run(Path::new("data/history.csv")).unwrap();
        assert_eq!((lab.draws, lab.spent), (1255, 1_342_000));
        let count = |k| lab.by.iter().flat_map(|t| &t.hits).filter(|h| **h == k).count();
        assert_eq!([count(0), count(1), count(2), count(3), count(4), count(5)], [6126, 6350, 2246, 313, 25, 0]);
        assert_eq!(lab.by[3].won, 365_000); // 토끼
        assert!(((0..=6).map(chance).sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(comma(1342000), "1,342,000");
    }
}
