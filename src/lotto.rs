//! 띠별 로또 번호. 오행 숫자로 후보를 좁히고, 회차로 고정한 무작위로 여섯 개를 고른다.
use crate::calendar::Date;
use crate::zodiac::{Element, ZODIAC};

pub struct Pick {
    pub number: u32,
    pub element: Element,
    pub why: &'static str,
}

const FIRST_DRAW: Date = Date { y: 2002, m: 12, d: 7 };

/// 그 주 토요일의 회차
pub fn draw_no(saturday: Date) -> i64 {
    (saturday.jdn() - FIRST_DRAW.jdn()) / 7 + 1
}

/// splitmix64: 같은 회차·같은 띠면 언제 실행해도 같은 번호가 나온다.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ (x >> 31)) % n as u64) as usize
    }
}

pub fn picks(saturday: Date, zodiac: usize) -> Vec<Pick> {
    let mine = ZODIAC[zodiac].element;
    let day = Element::of_stem(saturday.ganzhi().0);
    let mut rng = Rng(draw_no(saturday) as u64 * 100 + zodiac as u64);
    let mut out: Vec<Pick> = Vec::with_capacity(6);
    for (element, count, why) in [
        (mine, 3, "내 띠의 오행"),
        (mine.mother(), 2, "내 띠를 돕는 오행"),
        (day, 1, "추첨일의 오행"),
    ] {
        for _ in 0..count {
            let pool: Vec<u32> = (1..=45)
                .filter(|n| element.digits().contains(&(n % 10)) && out.iter().all(|p| p.number != *n))
                .collect();
            out.push(Pick { number: pool[rng.below(pool.len())], element, why });
        }
    }
    out.sort_by_key(|p| p.number);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_numbers() {
        assert_eq!(draw_no(FIRST_DRAW), 1);
        assert_eq!(draw_no(Date { y: 2026, m: 12, d: 26 }), 1256);
    }

    #[test]
    fn six_distinct_numbers_in_range() {
        for week in 0..520 {
            let sat = FIRST_DRAW.plus(week * 7);
            for z in 0..12 {
                let n: Vec<u32> = picks(sat, z).iter().map(|p| p.number).collect();
                assert_eq!(n.len(), 6);
                assert!(n.windows(2).all(|w| w[0] < w[1]) && n[0] >= 1 && n[5] <= 45);
            }
        }
    }
}

#[cfg(test)]
mod frozen {
    use super::*;
    /// 이미 내보낸 번호가 바뀌면 적중 기록이 거짓이 된다. 고르는 방법을 바꾸려면 새 회차부터 적용할 것.
    #[test]
    fn published_numbers_never_change() {
        let sat = Date { y: 2026, m: 12, d: 26 };
        let n = |z| picks(sat, z).iter().map(|p| p.number).collect::<Vec<_>>();
        assert_eq!(n(0), [1, 26, 29, 33, 34, 36]);
        assert_eq!(n(6), [2, 8, 17, 23, 37, 43]);
    }
}
