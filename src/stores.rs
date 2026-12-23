//! 로또 1등 판매점: data/stores.tsv를 '자리'로 묶고 명당 페이지를 만든다.
use crate::pages::{layout, Ctx, Head};
use maud::{html, Markup};
use std::{collections::{BTreeMap, HashMap}, error::Error, fs, path::Path};
use unselab::shops::{self, Shop};

pub const PATH: &str = "lotto-stores.html";
/// 공개할 날짜. `None`이면 `--all`로 만들 때만 나온다.
pub const OPEN: Option<&str> = None;

pub const SIDO: [&str; 17] = ["서울", "부산", "대구", "인천", "광주", "대전", "울산", "세종", "경기", "강원", "충북", "충남", "전북", "전남", "경북", "경남", "제주"];

struct Win { no: usize, kind: String, name: String, addr: String, lat: f64, lng: f64 }

pub struct Stores {
    /// 브라우저가 읽는 목록
    pub table: String,
    gus: Vec<Vec<String>>,
    online: usize,
    wins: usize,
    first: usize,
    last: usize,
    latest: Vec<(String, String, String)>,
}

fn metres(a: &Win, b: &Win) -> f64 { shops::way((a.lat, a.lng), (b.lat, b.lng)).0 * 1000.0 }
fn bare(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase() }

fn region(addr: &str) -> Option<(usize, String)> {
    let mut w = addr.split_whitespace();
    let (a, b) = (w.next()?, w.next()?);
    // 2026년에 합친 전남광주는 구 이름으로 나눈다
    let a = if a == "전남광주" { if ["동구", "서구", "남구", "북구", "광산구"].contains(&b) { "광주" } else { "전남" } } else { a };
    let sido = SIDO.iter().position(|s| *s == a)?;
    Some((sido, if b.ends_with(['시', '군', '구']) { b.to_string() } else { "세종시".to_string() }))
}

pub fn load(path: &Path) -> Result<Stores, Box<dyn Error>> {
    let mut all = Vec::new();
    for l in fs::read_to_string(path)?.lines().skip(1) {
        let bad = || format!("{}: 읽을 수 없는 줄이에요: {l}", path.display());
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 6 { return Err(bad().into()); }
        all.push(Win { no: f[0].parse().map_err(|_| bad())?, kind: f[1].into(), name: if f[2].len() < 2 { "이름을 알 수 없는 판매점".into() } else { f[2].into() }, addr: f[3].into(), lat: f[4].parse()?, lng: f[5].parse()? });
    }
    let wins = all.len();
    let (first, last) = (all.iter().map(|w| w.no).min().unwrap_or(0), all.iter().map(|w| w.no).max().unwrap_or(0));
    let latest = all.iter().filter(|w| w.no == last).map(|w| (w.name.clone(), w.addr.clone(), w.kind.clone())).collect();
    let (shops, online): (Vec<Win>, Vec<Win>) = all.into_iter().partition(|w| !w.addr.contains("dhlottery"));

    // 15m 안이면 이름이 바뀌었어도 같은 자리, 이름이 같으면 150m 안까지 같은 자리로 본다.
    let mut spots: Vec<Vec<Win>> = Vec::new();
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for w in shops {
        let cell = ((w.lat * 500.0) as i64, (w.lng * 500.0) as i64);
        let same = (w.lat > 0.0).then(|| (-1..=1).flat_map(|a| (-1..=1).map(move |b| (cell.0 + a, cell.1 + b))).filter_map(|c| grid.get(&c)).flatten().copied()
            .filter_map(|i| spots[i].iter().map(|x| { let m = metres(x, &w); if m <= 15.0 { Some(m) } else if m <= 150.0 && bare(&x.name) == bare(&w.name) && !x.name.starts_with("이름을") { Some(m) } else { None } }).flatten().min_by(f64::total_cmp).map(|m| (m, i)))
            .min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)).flatten();
        match same {
            Some(i) => { let cells = grid.entry(cell).or_default(); if !cells.contains(&i) { cells.push(i); } spots[i].push(w); }
            None => { if w.lat > 0.0 { grid.entry(cell).or_default().push(spots.len()); } spots.push(vec![w]); }
        }
    }

    let mut gus: Vec<BTreeMap<String, usize>> = vec![BTreeMap::new(); SIDO.len()];
    let mut placed = Vec::new();
    for s in &spots {
        let now = s.iter().max_by_key(|w| w.no).expect("빈 자리는 없다");
        let (sido, gu) = region(&now.addr).ok_or_else(|| format!("지역을 알 수 없는 주소예요: {}", now.addr))?;
        gus[sido].insert(gu.clone(), 0);
        placed.push((sido, gu, now, s));
    }
    for g in &mut gus { for (i, v) in g.values_mut().enumerate() { *v = i; } }
    let mut table = String::new();
    for (sido, gu, now, s) in placed {
        let count = |k: &str| s.iter().filter(|w| w.kind == k).count();
        let mut before: Vec<&str> = Vec::new();
        for w in s.iter().rev() { if bare(&w.name) != bare(&now.name) && !before.iter().any(|b| bare(b) == bare(&w.name)) && !w.name.starts_with("이름을") { before.push(&w.name); } }
        before.truncate(2);
        table += &format!("{sido}\t{}\t{}\t{}\t{}\t{}\t{:.5}\t{:.5}\t{}\t{}\t{}\n", gus[sido][&gu], s.len(), count("자동"), count("수동"), now.no, now.lat, now.lng, now.name, now.addr, before.join(", "));
    }
    Ok(Stores { table, gus: gus.into_iter().map(|g| g.into_keys().collect()).collect(), online: online.len(), wins, first, last, latest })
}

pub fn page(ctx: &Ctx, st: &Stores) -> Markup {
    let mut all: Vec<Shop> = st.table.lines().filter_map(shops::shop).collect();
    all.sort_by_key(|s| std::cmp::Reverse((s.wins, s.last)));
    let n = all.len();
    let bands = [("1번", 1, 1), ("2번", 2, 2), ("3~4번", 3, 4), ("5~9번", 5, 9), ("10번 이상", 10, 999)].map(|(t, a, b)| (t, all.iter().filter(|s| (a..=b).contains(&s.wins)).count()));
    let once = bands[0].1 as f64 / n as f64 * 100.0;
    all.truncate(20);
    let title = "로또 명당 찾기: 내 주변 1등 판매점과 지역별 순위 | 운세연구소";
    let desc = format!("{}회부터 {}회까지 로또 1등이 나온 판매점을 자리별로 모았어요. 내 주변 명당과 지역별 순위, 이번 회차 1등 판매점을 볼 수 있어요.", st.first, st.last);
    layout(ctx, Head { path: PATH, title, description: &desc, active: PATH }, html! {
        section.hero.checker {
            div.ask {
                h1 { span { "우리 동네" } " " span { "로또 명당 찾기" } }
                p { (st.first) "회부터 " (st.last) "회까지 1등이 나온 자리 " (unselab::check::comma(n as i64)) "곳을 모았어요." }
            }
            div.pad45.where {
                button #nearby type="button" { "내 주변 명당 찾기" }
                p.small { "위치는 이 기기 안에서 거리를 잴 때만 쓰고 어디에도 보내지 않아요." }
                label for="sido" { "지역으로 찾기" }
                select #sido autocomplete="off" { option value="" { "시도를 고르세요" } @for (i, s) in SIDO.iter().enumerate() { option value=(i) data-gu=(st.gus[i].join(",")) { (s) } } }
                select #gu aria-label="시군구" autocomplete="off" hidden {}
                noscript { p { "이 기능은 자바스크립트를 켜야 쓸 수 있어요." } }
            }
        }
        div.result #shops tabindex="-1" {}
        section.past { h2 { "전국에서 1등이 많이 나온 자리" }
            (shops::list(&all, None))
            p.small { "동행복권 인터넷 구매로 나온 1등 " (st.online) "번은 순위에서 뺐어요." }
        }
        section.past { h2 { (st.last) "회 1등 판매점" }
            div.wide { table.ranks { thead { tr { th { "판매점" } th { "방식" } } } tbody { @for (name, addr, kind) in &st.latest { tr { td { b { (name) } br; (addr) } td { (kind) } } } } } }
        }
        article.prose.lab {
            h2 { "1등이 많이 나온 곳에서 사면 더 잘 맞을까요?" }
            p { "아니요. 어디서 사든 한 게임의 1등 확률은 8,145,060분의 1로 같아요. 1등이 많이 나온 곳은 그만큼 많이 팔린 곳일 가능성이 커요. 이름난 가게에는 사람이 더 몰리고, 많이 팔리니 1등도 더 자주 나와요." }
            figure {
                figcaption { b { "한 자리에서 1등이 나온 횟수" } span { "1등이 나온 자리 " (unselab::check::comma(n as i64)) "곳을 횟수로 나눴어요" } }
                div.bars.shopbars { @for (t, c) in bands { div.row { b { (t) } div.track { span.fillbar style={ "width:" (format!("{:.2}%", c as f64 / bands[0].1 as f64 * 100.0)) } {} } span.val { (unselab::check::comma(c as i64)) "곳" } } } }
            }
            p { "열 곳 가운데 " (format!("{:.0}", once / 10.0)) "곳은 1등이 딱 한 번 나왔어요. 가까운 곳에서 편하게, 정한 만큼만 사는 것이 가장 좋아요." }
            h2 { "내 띠에 힘이 되는 방향" }
            p { "오행에는 저마다 방향이 있어요. 내 띠의 오행을 돕는 방향을 재미로 골라 보세요. 내 주변 명당을 찾으면 방향도 함께 나와요." }
            div.wide { table {
                thead { tr { th { "띠" } th { "오행" } th { "힘이 되는 방향" } } }
                tbody {
                    tr { td { "호랑이, 토끼" } td { "목" } td { "북쪽 (수)" } }
                    tr { td { "뱀, 말" } td { "화" } td { "동쪽 (목)" } }
                    tr { td { "소, 용, 양, 개" } td { "토" } td { "남쪽 (화)" } }
                    tr { td { "원숭이, 닭" } td { "금" } td { "가운데 (토), 지금 있는 곳 가까이" } }
                    tr { td { "쥐, 돼지" } td { "수" } td { "서쪽 (금)" } }
                }
            } }
            details { summary { "이렇게 모았어요" } ul {
                li { "동행복권이 발표한 1등 판매점을 정리한 공개 자료를 썼어요. 모두 " (unselab::check::comma(st.wins as i64)) "건이고, 1198회는 자료가 없어 빠졌어요." }
                li { "15m 안에 있으면 가게 이름이 바뀌었어도 같은 자리로 묶었어요. 큰 건물에서는 다른 가게가 함께 묶일 수 있어요." }
                li { "주소는 당첨 당시의 것이라 가게가 옮겼거나 문을 닫았을 수 있어요. 가기 전에 지도에서 확인해 주세요." }
                li { "틀린 곳이 있으면 " a href="contact.html" { "알려 주세요" } "." }
            } }
            p.small { "만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots() {
        let st = load(Path::new("data/stores.tsv")).unwrap();
        let all: Vec<Shop> = st.table.lines().map(|l| shops::shop(l).unwrap()).collect();
        assert_eq!(all.iter().map(|s| s.wins).sum::<usize>() + st.online, st.wins);
        let top = all.iter().max_by_key(|s| s.wins).unwrap();
        assert_eq!((top.name, SIDO[top.sido], st.gus[top.sido][top.gu].as_str()), ("스파", "서울", "노원구"));
        assert_eq!(region("전남광주 북구 어디로 1").unwrap(), (4, "북구".into()));
        assert_eq!(region("전남광주 여수시 어디로 1").unwrap(), (13, "여수시".into()));
    }
}
