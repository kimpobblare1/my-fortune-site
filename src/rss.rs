//! 새 글 알림(RSS 2.0). 네이버 서치어드바이저와 구글에 새 글을 빨리 알린다.
use crate::calendar::Date;
use crate::dream::Dream;
use crate::lotto;
use crate::newyear::Fortune;
use crate::pages::{Ctx, BASE};
use crate::zodiac::ZODIAC;

/// 새 사이트를 연 날
const OPENED: &str = "2026-12-23";

struct Item { title: String, path: String, guid: String, text: String, date: Date }

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// RSS가 쓰는 날짜 모양. 아침 7시로 적는다.
fn stamp(d: Date) -> String {
    let day = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][d.weekday()];
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][d.m as usize - 1];
    format!("{day}, {:02} {month} {} 07:00:00 +0900", d.d, d.y)
}

pub fn feed(ctx: &Ctx, dreams: &[Dream], fortunes: &[Fortune]) -> String {
    let mon = ctx.today.monday();
    let draw = lotto::draw_no(mon.plus(5));
    let opened = Date::parse(OPENED).expect("날짜 상수");
    let monday = if mon.jdn() < opened.jdn() { opened } else { mon };
    let mut items = vec![
        Item { title: format!("{}월 {}일 주간 띠별 운세", mon.m, mon.d), path: String::new(), guid: format!("week-{}", mon.iso()), text: "열두 띠에게 좋은 날과 조심할 날을 일진으로 풀었어요.".into(), date: monday },
        Item { title: format!("{draw}회 운세로또: 띠별 로또운세 번호"), path: "lotto.html".into(), guid: format!("lotto-{draw}"), text: "띠별 번호 여섯 개와 고른 이유, 이번 주 운이 좋은 띠를 정리했어요.".into(), date: monday },
    ];
    items.extend(dreams.iter().map(|d| {
        let path = format!("dream/{}.html", d.slug);
        Item { title: d.title.clone(), guid: path.clone(), path, text: format!("{} {}", d.description, d.lead), date: Date::parse(&d.date).unwrap_or(opened) }
    }));
    items.extend(fortunes.iter().zip(&ZODIAC).map(|(f, z)| {
        let path = format!("2027/{}.html", z.slug);
        Item { title: format!("2027년 {}띠 운세: {}", z.name, f.hook), guid: path.clone(), path, text: f.description.clone(), date: opened }
    }));
    if let (true, Some(date)) = (ctx.lab, crate::lab::OPEN.and_then(Date::parse)) {
        items.insert(0, Item { title: "띠별 번호로 1회부터 1255회까지 로또를 샀다면?".into(), path: crate::lab::PATH.into(), guid: crate::lab::PATH.into(), text: "열두 띠 번호를 지난 로또 1,255회에 모두 맞춰 보고 결과를 그래프로 정리했어요.".into(), date });
    }
    if let Some(date) = Date::parse(crate::app_page::DATE).filter(|d| d.iso() <= ctx.today.iso()) {
        items.insert(0, Item { title: "띠별 로또 번호, 앱인토스에서 쉽게 확인하세요".into(), path: crate::app_page::PATH.into(), guid: crate::app_page::PATH.into(), text: "토스 앱에서 열리는 ‘띠별 로또번호 추천’으로 이번 주 띠별 번호를 확인할 수 있어요.".into(), date });
    }
    items.sort_by_key(|i| -i.date.jdn());
    items.truncate(30);

    let body: String = items.iter().map(|i| format!(
        "    <item>\n      <title>{}</title>\n      <link>{BASE}{}</link>\n      <guid isPermaLink=\"false\">{}</guid>\n      <pubDate>{}</pubDate>\n      <description>{}</description>\n    </item>\n",
        esc(&i.title), i.path, i.guid, stamp(i.date), esc(&i.text)
    )).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n  <channel>\n    <title>운세연구소</title>\n    <link>{BASE}</link>\n    <description>운세로또와 띠별 주간 운세, 꿈해몽, 사주를 이유와 함께 풀어 드려요.</description>\n    <language>ko</language>\n    <lastBuildDate>{}</lastBuildDate>\n    <atom:link href=\"{BASE}rss.xml\" rel=\"self\" type=\"application/rss+xml\"/>\n{body}  </channel>\n</rss>\n",
        stamp(ctx.today)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_format() {
        assert_eq!(stamp(Date { y: 2026, m: 12, d: 28 }), "Mon, 28 Dec 2026 07:00:00 +0900");
        assert_eq!(esc("a<b & c"), "a&lt;b &amp; c");
    }
}
