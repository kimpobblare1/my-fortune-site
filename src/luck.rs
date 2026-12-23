//! 띠별 운 순위. 일진과 띠의 관계에 점수를 매겨 더한다.
use crate::calendar::Date;
use crate::zodiac::{relation, Relation, Tone};

pub struct Rank {
    pub place: usize,
    pub zodiac: usize,
    pub score: i32,
}

fn points(r: Relation) -> i32 {
    match r {
        Relation::Pair => 3,
        Relation::Trio => 2,
        Relation::Clash => -3,
        Relation::Harm | Relation::Friction => -1,
        Relation::Same | Relation::Plain => 0,
    }
}

/// 점수가 높은 순서. 같은 점수는 같은 등수다.
pub fn ranking(days: &[Date]) -> Vec<Rank> {
    let mut all: Vec<(usize, i32)> = (0..12)
        .map(|z| (z, days.iter().map(|d| points(relation(z, d.ganzhi().1))).sum()))
        .collect();
    all.sort_by_key(|&(z, s)| (-s, z));
    all.iter()
        .map(|&(zodiac, score)| Rank { place: 1 + all.iter().filter(|x| x.1 > score).count(), zodiac, score })
        .collect()
}

/// 순위의 근거를 한 줄로
pub fn reason(zodiac: usize, days: &[Date]) -> String {
    let list = |tone: Tone| {
        days.iter()
            .map(|d| (d, relation(zodiac, d.ganzhi().1)))
            .filter(|(_, r)| r.tone() == tone)
            .map(|(d, r)| if days.len() == 1 { r.label().to_string() } else { format!("{}일 {}", d.d, r.label()) })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (good, care) = (list(Tone::Good), list(Tone::Care));
    if days.len() == 1 {
        return format!("이날과 {good} 관계예요.");
    }
    let tail = if care.is_empty() { "조심할 날이 없어요.".to_string() } else { format!("조심할 날은 {care}이에요.") };
    if good.is_empty() { tail } else { format!("좋은 날은 {good}. {tail}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_day_and_week() {
        let mon = Date { y: 2026, m: 12, d: 21 };
        // 갑술일(개의 날): 육합은 토끼, 삼합은 호랑이와 말
        let day = ranking(&[mon.plus(5)]);
        assert_eq!((day[0].zodiac, day[0].score, day[1].place, day[2].place), (3, 3, 2, 2));
        assert_eq!((day[1].zodiac, day[2].zodiac), (2, 6));
        // 주간 1위는 말: 23일 육합 3 + 26일 삼합 2
        let days: Vec<Date> = (0..7).map(|i| mon.plus(i)).collect();
        let week = ranking(&days);
        assert_eq!((week[0].zodiac, week[0].score, week[1].place), (6, 5, 2));
    }
}
