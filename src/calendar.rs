//! 날짜와 일진(그날의 간지) 계산

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Date {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}

pub const STEMS: [&str; 10] = ["갑", "을", "병", "정", "무", "기", "경", "신", "임", "계"];
const WEEKDAYS: [&str; 7] = ["월", "화", "수", "목", "금", "토", "일"];

impl Date {
    pub fn parse(s: &str) -> Option<Date> {
        let p: Vec<i64> = s.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
        match p[..] {
            [y, m, d] => Some(Date { y, m, d }).filter(|x| Date::from_jdn(x.jdn()) == *x),
            _ => None,
        }
    }

    /// 한국 시간 기준 오늘
    pub fn today_kst() -> Date {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("시계가 1970년 이전입니다")
            .as_secs() as i64;
        Date::from_jdn(2_440_588 + (secs + 9 * 3600).div_euclid(86_400))
    }

    /// 율리우스 적일. 날짜 사이의 간격과 일진 계산의 기준이 된다.
    pub fn jdn(self) -> i64 {
        let a = (14 - self.m) / 12;
        let y = self.y + 4800 - a;
        let m = self.m + 12 * a - 3;
        self.d + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
    }

    pub fn from_jdn(j: i64) -> Date {
        let a = j + 32044;
        let b = (4 * a + 3) / 146_097;
        let c = a - 146_097 * b / 4;
        let d = (4 * c + 3) / 1461;
        let e = c - 1461 * d / 4;
        let m = (5 * e + 2) / 153;
        Date { y: 100 * b + d - 4800 + m / 10, m: m + 3 - 12 * (m / 10), d: e - (153 * m + 2) / 5 + 1 }
    }

    pub fn plus(self, days: i64) -> Date {
        Date::from_jdn(self.jdn() + days)
    }

    /// 월요일 = 0, 일요일 = 6
    pub fn weekday(self) -> usize {
        self.jdn().rem_euclid(7) as usize
    }

    pub fn weekday_name(self) -> &'static str {
        WEEKDAYS[self.weekday()]
    }

    pub fn monday(self) -> Date {
        self.plus(-(self.weekday() as i64))
    }

    /// 일진: (천간 0~9, 지지 0~11)
    pub fn ganzhi(self) -> (usize, usize) {
        let i = (self.jdn() + 49).rem_euclid(60) as usize;
        (i % 10, i % 12)
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_days() {
        // 2000-01-01은 토요일, 무오일
        let d = Date { y: 2000, m: 1, d: 1 };
        assert_eq!(d.weekday_name(), "토");
        assert_eq!(d.ganzhi(), (4, 6));
        assert_eq!(Date::from_jdn(d.jdn()), d);
        assert!(Date::parse("2026-02-30").is_none());
    }
}
