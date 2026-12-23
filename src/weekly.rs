//! 주간 운세 문장: 띠와 날의 조합마다 한 문장, 그날 천간이 정하는 주제 다섯 가지
use crate::calendar::Date;
use crate::zodiac::{relation, Tone, ZODIAC};
use serde::Deserialize;
use std::{collections::HashMap, error::Error, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weekly { themes: Vec<Theme>, days: HashMap<String, HashMap<String, String>> }

#[derive(Deserialize)]
struct Theme { title: String, yang: String, yin: String, care_title: String, care: String }

/// 주제별로 고르기 좋은 일
const TOPICS: [&str; 5] = ["만남과 부탁", "발표와 제안", "돈과 흥정", "서류와 예약", "배움과 휴식"];

pub fn load(path: &Path) -> Result<Weekly, Box<dyn Error>> {
    let w: Weekly = toml::from_str(&fs::read_to_string(path)?)?;
    if w.themes.len() != 5 { return Err("weekly.toml: 주제는 다섯 개여야 해요".into()); }
    for (i, z) in ZODIAC.iter().enumerate() {
        for (j, day) in ZODIAC.iter().enumerate() {
            let has = w.days.get(z.slug).is_some_and(|d| d.contains_key(day.slug));
            if has != (relation(i, j).tone() != Tone::Plain) { return Err(format!("weekly.toml: {}띠와 {}의 날 문장을 확인해 주세요", z.name, day.name).into()); }
        }
    }
    Ok(w)
}

fn theme(zodiac: usize, day: Date) -> usize {
    (day.ganzhi().0 / 2 + 5 - ZODIAC[zodiac].element.index()) % 5
}

impl Weekly {
    pub fn day(&self, zodiac: usize, day: Date) -> &str {
        &self.days[ZODIAC[zodiac].slug][ZODIAC[day.ganzhi().1].slug]
    }

    /// 그날의 (주제, 풀이)
    pub fn theme(&self, zodiac: usize, day: Date) -> (&str, &str) {
        let t = &self.themes[theme(zodiac, day)];
        if relation(zodiac, day.ganzhi().1).tone() == Tone::Care { return (&t.care_title, &t.care); }
        (&t.title, if day.ganzhi().0 % 2 == 0 { &t.yang } else { &t.yin })
    }
}

/// 이번 주에 (무엇을, 언제) 하면 좋은지. 조심할 날은 고르지 않는다.
pub fn picks(zodiac: usize, week: &[Date]) -> Vec<(&'static str, Date)> {
    (0..5).filter_map(|t| {
        week.iter().filter(|d| theme(zodiac, **d) == t)
            .filter(|d| relation(zodiac, d.ganzhi().1).tone() != Tone::Care)
            .max_by_key(|d| (relation(zodiac, d.ganzhi().1).tone() == Tone::Good, -d.jdn()))
            .map(|d| (TOPICS[t], *d))
    }).collect()
}

/// 한 주를 한마디로
pub fn summary(zodiac: usize, week: &[Date]) -> &'static str {
    let count = |t: Tone| week.iter().filter(|d| relation(zodiac, d.ganzhi().1).tone() == t).count();
    match (count(Tone::Good), count(Tone::Care)) {
        (0, 0) => "크게 돕는 날도 막는 날도 없는 고른 한 주예요. 평소의 순서대로 움직이면 돼요.",
        (0, _) => "서두르면 부딪히기 쉬운 한 주예요. 새로 벌이기보다 하던 일을 지키는 데 힘을 쓰세요.",
        (_, 0) => "걸리는 날 없이 바람을 타는 한 주예요. 미뤄 둔 일을 앞으로 당겨 보세요.",
        (g, c) if g > c => "밀어 주는 날이 더 많은 한 주예요. 중요한 일은 좋은 날에 몰고 나머지는 가볍게 하세요.",
        (g, c) if g < c => "한 번 더 확인할 날이 많은 한 주예요. 결정은 좋은 날에 하고 다른 날은 준비에 쓰세요.",
        _ => "좋은 날과 살필 날이 반반인 한 주예요. 날을 골라 움직이면 결과가 달라져요.",
    }
}
