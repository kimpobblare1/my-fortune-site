//! 사주 네 기둥, 십성, 대운
use crate::calendar::Date;
use crate::zodiac::{Element, ZODIAC};

/// (천간, 지지)
pub type Pillar = (usize, usize);

const KST: f64 = 9.0 / 24.0;

/// 태양 황경(도). Meeus의 식으로, 절입 시각 기준 몇 분 안쪽의 오차가 있다.
fn sun_longitude(jd_utc: f64) -> f64 {
    let t = (jd_utc + 65.0 / 86_400.0 - 2_415_020.0) / 36_525.0;
    let sin = |x: f64| x.to_radians().sin();
    let cos = |x: f64| x.to_radians().cos();
    let l = 279.69668 + 36_000.76892 * t + 0.0003025 * t * t;
    let m = 358.47583 + 35_999.04975 * t - 0.00015 * t * t;
    let center = (1.919460 - 0.004789 * t) * sin(m) + (0.020094 - 0.0001 * t) * sin(2.0 * m) + 0.000293 * sin(3.0 * m);
    let planets = 0.00134 * cos(153.23 + 22_518.7541 * t)
        + 0.00154 * cos(216.57 + 45_037.5082 * t)
        + 0.00200 * cos(312.69 + 32_964.3577 * t)
        + 0.00179 * sin(350.74 + 445_267.1142 * t)
        + 0.00178 * sin(231.19 + 20.20 * t);
    (l + center + planets - 0.00569 - 0.00479 * sin(259.18 - 1_934.142 * t)).rem_euclid(360.0)
}

/// 한국 시각을 담은 율리우스 일
fn jd_kst(date: Date, minute: u32) -> f64 {
    date.jdn() as f64 - 0.5 + minute as f64 / 1440.0
}

/// `near` 근처에서 태양 황경이 `lon`이 되는 순간 (한국 시각 율리우스 일)
fn crossing(lon: f64, near: f64) -> f64 {
    let mut jd = near;
    for _ in 0..8 {
        let gap = (lon - sun_longitude(jd - KST) + 180.0).rem_euclid(360.0) - 180.0;
        jd += gap / 360.0 * 365.2422;
    }
    jd
}

/// 율리우스 일을 (날짜, 0시부터 지난 분)으로
fn split(jd: f64) -> (Date, u32) {
    let minutes = ((jd + 0.5) * 1440.0).round() as i64;
    (Date::from_jdn(minutes.div_euclid(1440)), minutes.rem_euclid(1440) as u32)
}

/// 그해 입춘의 (날짜, 분)
pub fn ipchun(y: i64) -> (Date, u32) {
    split(crossing(315.0, jd_kst(Date { y, m: 2, d: 4 }, 720)))
}

/// 태어난 시 선택지. 자시는 자정 전과 후를 나눈다. (이름, 시간대, 대표 시각)
pub const HOURS: [(&str, &str, u32); 13] = [
    ("자시", "0시~1시 30분", 45), ("축시", "1시 30분~3시 30분", 150), ("인시", "3시 30분~5시 30분", 270),
    ("묘시", "5시 30분~7시 30분", 390), ("진시", "7시 30분~9시 30분", 510), ("사시", "9시 30분~11시 30분", 630),
    ("오시", "11시 30분~13시 30분", 750), ("미시", "13시 30분~15시 30분", 870), ("신시", "15시 30분~17시 30분", 990),
    ("유시", "17시 30분~19시 30분", 1110), ("술시", "19시 30분~21시 30분", 1230), ("해시", "21시 30분~23시 30분", 1350),
    ("자시", "23시 30분~24시", 1425),
];

pub struct Saju {
    pub year: Pillar,
    pub month: Pillar,
    pub day: Pillar,
    pub hour: Option<Pillar>,
    /// 태어난 날 절기가 바뀌면 그 시각(분)
    pub term_today: Option<u32>,
    moment: f64,
}

pub fn saju(date: Date, hour: Option<usize>) -> Saju {
    let moment = jd_kst(date, hour.map_or(720, |h| HOURS[h].2));
    let lon = sun_longitude(moment - KST);
    let nth = ((lon - 315.0).rem_euclid(360.0) / 30.0) as usize; // 0 = 인월
    let start = crossing(315.0, jd_kst(Date { y: date.y, m: 2, d: 4 }, 720));
    let y = if moment >= start { date.y } else { date.y - 1 };
    let year = ((y - 4).rem_euclid(10) as usize, (y - 4).rem_euclid(12) as usize);
    let month = ((year.0 % 5 * 2 + 2 + nth) % 10, (2 + nth) % 12);
    // 밤 11시 30분부터는 다음 날로 본다
    let day = if hour == Some(12) { date.plus(1) } else { date }.ganzhi();
    let hour = hour.map(|h| { let b = h % 12; ((day.0 % 5 * 2 + b) % 10, b) });
    let boundary = (lon / 30.0).round() * 30.0 + 15.0;
    let term_today = [boundary - 30.0, boundary]
        .into_iter()
        .map(|l| split(crossing(l.rem_euclid(360.0), moment)))
        .find(|(d, _)| *d == date)
        .map(|x| x.1);
    Saju { year, month, day, hour, term_today, moment }
}

/// 지지 속에서 가장 힘이 센 천간(지장간 본기)
const HIDDEN: [usize; 12] = [9, 5, 0, 1, 4, 2, 3, 5, 6, 7, 4, 8];

const GODS: [[&str; 2]; 5] = [["비견", "겁재"], ["식신", "상관"], ["편재", "정재"], ["편관", "정관"], ["편인", "정인"]];
pub const GROUPS: [&str; 5] = ["비겁", "식상", "재성", "관성", "인성"];

/// 일간에서 본 다른 천간의 (묶음 번호, 십성 이름)
pub fn god(day_stem: usize, other: usize) -> (usize, &'static str) {
    let group = (other / 2 + 5 - day_stem / 2) % 5;
    (group, GODS[group][(day_stem + other) % 2])
}

pub fn branch_god(day_stem: usize, branch: usize) -> (usize, &'static str) {
    god(day_stem, HIDDEN[branch])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strength { Strong, Even, Weak }

impl Saju {
    pub fn pillars(&self) -> impl Iterator<Item = Pillar> + '_ {
        [Some(self.year), Some(self.month), Some(self.day), self.hour].into_iter().flatten()
    }

    /// 목화토금수 글자 수
    pub fn elements(&self) -> [usize; 5] {
        let mut n = [0; 5];
        for (s, b) in self.pillars() {
            n[s / 2] += 1;
            n[ZODIAC[b].element.index()] += 1;
        }
        n
    }

    /// 십성 묶음별 무게. 태어난 달의 지지를 가장 무겁게 본다.
    pub fn groups(&self) -> [u32; 5] {
        let me = self.day.0;
        let mut w = [0; 5];
        for (p, stem, branch) in [(Some(self.year), 10, 10), (Some(self.month), 10, 30), (Some(self.day), 0, 15), (self.hour, 10, 10)] {
            if let Some((s, b)) = p {
                if stem > 0 { w[god(me, s).0] += stem; }
                w[branch_god(me, b).0] += branch;
            }
        }
        w
    }

    /// 나를 돕는 기운(비겁, 인성)의 비율과 판단
    pub fn strength(&self) -> (u32, Strength) {
        let w = self.groups();
        let help = (w[0] + w[4]) * 100 / w.iter().sum::<u32>();
        (help, match help { 56.. => Strength::Strong, 45..=55 => Strength::Even, _ => Strength::Weak })
    }

    /// 대운: (시작 나이, 기둥) 여덟 개
    pub fn decades(&self, male: bool) -> Vec<(i64, Pillar)> {
        let forward = (self.year.0 % 2 == 0) == male;
        let lon = sun_longitude(self.moment - KST);
        let into = (lon - 15.0).rem_euclid(30.0);
        let (target, guess) = if forward { (lon - into + 30.0, 30.0 - into) } else { (lon - into, -into) };
        let days = (crossing(target.rem_euclid(360.0), self.moment + guess) - self.moment).abs();
        let first = ((days / 3.0).round() as i64).max(1);
        (1..=8).map(|k| {
            let step = if forward { k } else { 60 - k };
            (first + (k as i64 - 1) * 10, ((self.month.0 + step) % 10, (self.month.1 + step) % 12))
        }).collect()
    }
}

impl Element {
    pub fn index(self) -> usize {
        [Element::Wood, Element::Fire, Element::Earth, Element::Metal, Element::Water].iter().position(|e| *e == self).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(p: Pillar) -> String { format!("{}{}", crate::calendar::STEMS[p.0], ZODIAC[p.1].branch) }

    #[test]
    fn solar_terms_match_kasi() {
        // 한국천문연구원 2027년 입춘 2월 4일 10:46
        let (d, m) = ipchun(2027);
        assert_eq!(d, Date { y: 2027, m: 2, d: 4 });
        assert!((m as i64 - 646).abs() <= 5, "{m}");
        // 소한 1월 5일 23:10
        let s = saju(Date { y: 2027, m: 1, d: 5 }, None);
        assert!((s.term_today.unwrap() as i64 - 1390).abs() <= 5);
    }

    #[test]
    fn known_chart() {
        // 1990-05-15 14시: 경오년 신사월 경진일 계미시
        let s = saju(Date { y: 1990, m: 5, d: 15 }, Some(7));
        assert_eq!([name(s.year), name(s.month), name(s.day), name(s.hour.unwrap())], ["경오", "신사", "경진", "계미"]);
        assert_eq!(s.term_today, None);
    }

    #[test]
    fn year_turns_at_ipchun() {
        assert_eq!(name(saju(Date { y: 1984, m: 2, d: 3 }, None).year), "계해");
        assert_eq!(name(saju(Date { y: 1984, m: 2, d: 6 }, None).year), "갑자");
    }

    #[test]
    fn ten_gods() {
        assert_eq!(god(0, 3), (1, "상관")); // 갑에게 정
        assert_eq!(god(6, 3), (3, "정관")); // 경에게 정
        assert_eq!(branch_god(0, 0).1, "정인"); // 갑에게 자(계)
    }

    #[test]
    fn decades_go_both_ways() {
        let s = saju(Date { y: 1990, m: 5, d: 15 }, Some(7));
        let (m, f) = (s.decades(true), s.decades(false));
        assert_eq!((name(m[0].1), name(f[0].1)), ("임오".into(), "경진".into()));
        assert_eq!((m[0].0, f[0].0), (7, 3)); // 망종까지 22일, 입하부터 9일
    }
}
