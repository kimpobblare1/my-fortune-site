//! 2027 신년운세 원고와, 해·달·출생연도의 관계 계산
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

use crate::calendar::STEMS;
use crate::zodiac::{birth_years, relation, Relation, ZODIAC};

pub const YEAR: i64 = 2027;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fortune {
    pub hook: String,
    pub description: String,
    pub lead: String,
    pub tips: Vec<String>,
    pub parts: Vec<Part>,
    pub years: Vec<Born>,
}

#[derive(Deserialize)]
pub struct Part { pub h: String, pub p: String }

#[derive(Deserialize)]
pub struct Born { pub y: i64, pub t: String }

/// 띠 순서대로 열두 편
pub fn load(dir: &Path) -> Result<Vec<Fortune>, Box<dyn Error>> {
    ZODIAC.iter().enumerate().map(|(i, z)| {
        let p = dir.join(format!("{}.toml", z.slug));
        let f: Fortune = fs::read_to_string(&p).map_err(|e| e.to_string())
            .and_then(|s| toml::from_str(&s).map_err(|e| e.to_string()))
            .map_err(|e| format!("{}: {e}", p.display()))?;
        match f.years.iter().find(|b| !birth_years(i).contains(&b.y)) {
            Some(b) => Err(format!("{}: {}년은 {}띠가 아니에요", p.display(), b.y, z.name).into()),
            None => Ok(f),
        }
    }).collect()
}

/// 해의 간지: (천간, 지지)
pub fn year_ganzhi(y: i64) -> (usize, usize) {
    ((y - 4).rem_euclid(10) as usize, (y - 4).rem_euclid(12) as usize)
}

pub fn year_name(y: i64) -> String {
    let (s, b) = year_ganzhi(y);
    format!("{}{}", STEMS[s], ZODIAC[b].branch)
}

pub fn with_year(z: usize) -> Relation {
    relation(z, year_ganzhi(YEAR).1)
}

/// 올해 천간(정)이 태어난 해 천간에게 어떤 역할인지. 명리의 십성.
pub fn key(born: i64) -> (&'static str, &'static str) {
    [
        ("상관", "표현과 재주"), ("식신", "여유와 솜씨"), ("겁재", "경쟁과 나눔"), ("비견", "동료와 독립"),
        ("정인", "배움과 문서"), ("편인", "집중과 전문성"), ("정관", "책임과 자리"), ("편관", "도전과 압박"),
        ("정재", "꾸준한 수입"), ("편재", "움직이는 돈"),
    ][year_ganzhi(born).0]
}

/// 양력 달의 지지. 1월은 축월, 2월은 인월이다.
pub fn month_branch(m: usize) -> usize { m % 12 }

/// 삼재 셋째 해(날삼재)인지. 2027년은 해·묘·미.
pub fn last_samjae(z: usize) -> bool { matches!(z, 3 | 7 | 11) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Date;

    #[test]
    fn year_2027() {
        assert_eq!(year_name(2027), "정미");
        assert_eq!(year_name(1967), "정미");
        assert_eq!(year_name(1984), "갑자");
        assert_eq!(with_year(6), Relation::Pair); // 말
        assert_eq!(with_year(1), Relation::Clash); // 소
        assert_eq!(key(1960).0, "정관");
        assert_eq!(key(1973).0, "편재");
        // 설날 2027-02-07은 정사일 (천문연구원 자료와 대조)
        assert_eq!(Date { y: 2027, m: 2, d: 7 }.ganzhi(), (3, 5));
    }
}
