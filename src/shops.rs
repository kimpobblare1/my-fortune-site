//! 로또 1등이 나온 자리 목록을 고르고 그린다. 사이트 생성기와 브라우저가 함께 쓴다.
use maud::{html, Markup};

pub struct Shop<'a> {
    pub sido: usize, pub gu: usize,
    pub wins: usize, pub auto: usize, pub manual: usize,
    pub last: usize, pub lat: f64, pub lng: f64,
    pub name: &'a str, pub addr: &'a str, pub before: &'a str,
}

pub fn shop(line: &str) -> Option<Shop<'_>> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != 11 { return None; }
    let n = |i: usize| f[i].parse::<usize>().ok();
    Some(Shop { sido: n(0)?, gu: n(1)?, wins: n(2)?, auto: n(3)?, manual: n(4)?, last: n(5)?, lat: f[6].parse().ok()?, lng: f[7].parse().ok()?, name: f[8], addr: f[9], before: f[10] })
}

/// 두 곳 사이의 거리(km)와 방향. 나라 안의 가까운 거리에는 평면 계산으로 충분하다.
pub fn way(from: (f64, f64), to: (f64, f64)) -> (f64, &'static str) {
    let north = (to.0 - from.0) * 111.0;
    let east = (to.1 - from.1) * 111.32 * ((from.0 + to.0) / 2.0).to_radians().cos();
    let turn = (east.atan2(north).to_degrees() + 360.0 + 22.5) % 360.0;
    (north.hypot(east), ["북쪽", "북동쪽", "동쪽", "남동쪽", "남쪽", "남서쪽", "서쪽", "북서쪽"][(turn / 45.0) as usize % 8])
}

fn far(km: f64) -> String { if km < 1.0 { format!("{}m", ((km * 100.0).round() * 10.0) as i64) } else { format!("{km:.1}km") } }

/// 등이 같으면 최근에 나온 곳을 앞에 둔다
pub fn list(shops: &[Shop], here: Option<(f64, f64)>) -> Markup {
    html! { ol.shops { @for s in shops { li {
        div.many { b { (s.wins) } "번" }
        div {
            h3 { (s.name) }
            @if let Some(h) = here { @let (km, dir) = way(h, (s.lat, s.lng)); p.way { (dir) "으로 " (far(km)) } }
            p { (s.addr) }
            p.small {
                "자동 " (s.auto) ", 수동 " (s.manual) @if s.wins > s.auto + s.manual { ", 반자동 " (s.wins - s.auto - s.manual) } ". 마지막 1등은 " (s.last) "회"
                @if !s.before.is_empty() { ". 전에는 " (s.before) }
            }
            @if s.lat > 0.0 { a href={ "https://map.kakao.com/link/map/" (s.lat) "," (s.lng) } target="_blank" rel="noopener" { "지도에서 보기" span.vh { " " (s.name) } } }
        }
    } } } }
}

fn order(v: &mut [Shop]) { v.sort_by_key(|s| std::cmp::Reverse((s.wins, s.last))); }

const MOST: usize = 30;

/// `gu`가 없으면 시도 전체
pub fn area(data: &str, title: &str, sido: usize, gu: Option<usize>) -> Markup {
    let mut v: Vec<Shop> = data.lines().filter_map(shop).filter(|s| s.sido == sido && gu.is_none_or(|g| g == s.gu)).collect();
    order(&mut v);
    let (n, wins) = (v.len(), v.iter().map(|s| s.wins).sum::<usize>());
    v.truncate(MOST);
    html! { section.past {
        h2 { (title) " 명당" }
        p { "1등이 나온 자리는 " (n) "곳이고, 모두 " (wins) "번 나왔어요." @if n > MOST { " 많이 나온 " (MOST) "곳을 보여 드려요." } }
        (list(&v, None))
    } }
}

/// 다섯 곳 이상 찾을 때까지 둘레를 넓힌다
pub fn near(data: &str, here: (f64, f64)) -> Markup {
    let all: Vec<Shop> = data.lines().filter_map(shop).filter(|s| s.lat > 0.0).collect();
    let within = |km: f64| all.iter().filter(|s| way(here, (s.lat, s.lng)).0 <= km).count();
    let round = [1.0, 2.0, 3.0, 5.0, 10.0, 30.0].into_iter().find(|r| within(*r) >= 5).unwrap_or(30.0);
    let mut v: Vec<Shop> = all.into_iter().filter(|s| way(here, (s.lat, s.lng)).0 <= round).collect();
    if v.is_empty() { return html! { p.error role="alert" { "둘레 30km 안에서 1등이 나온 곳을 찾지 못했어요. 지역을 직접 골라 보세요." } }; }
    order(&mut v);
    let n = v.len();
    v.truncate(MOST);
    html! { section.past {
        h2 { "내 둘레 " (round) "km 안의 명당" }
        p { "1등이 나온 자리가 " (n) "곳 있어요. 많이 나온 순서예요." }
        (list(&v, Some(here)))
    } }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "0\t1\t3\t2\t1\t900\t37.5700\t126.9800\t행운복권\t서울 종로구 종로 1\t옛이름";
    const B: &str = "0\t2\t5\t3\t1\t1200\t37.5700\t127.0500\t대박\t서울 동대문구 왕산로 1\t";

    #[test]
    fn distance_and_direction() {
        let here = (37.5700, 126.9800);
        let (km, dir) = way(here, (37.5700, 127.0500));
        assert!((km - 6.18).abs() < 0.05 && dir == "동쪽");
        assert_eq!(way(here, (37.60, 126.98)).1, "북쪽");
        assert_eq!(way(here, (37.54, 126.94)).1, "남서쪽");
    }

    #[test]
    fn picks() {
        let data = format!("{A}\n{B}\n");
        let seoul = area(&data, "서울", 0, None).into_string();
        assert!(seoul.find("대박").unwrap() < seoul.find("행운복권").unwrap() && seoul.contains("모두 8번"));
        assert!(!area(&data, "종로구", 0, Some(1)).into_string().contains("대박"));
        assert!(near(&data, (37.57, 126.98)).into_string().contains("동쪽으로 6.2km"));
        assert!(near(&data, (33.0, 126.0)).into_string().contains("찾지 못했어요"));
    }
}
