//! data/draws.csv: 추첨이 끝난 회차의 당첨번호
use crate::calendar::Date;
use crate::lotto;
use std::{error::Error, fs, path::Path};

pub struct Draw { pub no: i64, pub date: Date, pub numbers: Vec<u32>, pub bonus: u32 }

pub fn load(path: &Path) -> Result<Vec<Draw>, Box<dyn Error>> {
    let mut all = fs::read_to_string(path)?.lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| parse(l).ok_or_else(|| format!("{}: 읽을 수 없는 줄이에요: {l}", path.display()).into())).collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    all.sort_by_key(|d| d.no);
    Ok(all)
}

fn parse(line: &str) -> Option<Draw> {
    let mut f = line.trim().split(',');
    let no = f.next()?.parse().ok()?;
    let date = Date::parse(f.next()?)?;
    let mut numbers = f.map(|n| n.parse().ok()).collect::<Option<Vec<u32>>>()?;
    if numbers.len() != 7 || lotto::draw_no(date) != no || date.weekday() != 5 { return None; }
    let bonus = numbers.pop()?;
    Some(Draw { no, date, numbers, bonus })
}

impl Draw {
    /// 그 회차에 이 띠 번호가 몇 개 맞았는지
    pub fn hits(&self, zodiac: usize) -> usize {
        lotto::picks(self.date, zodiac).iter().filter(|p| self.numbers.contains(&p.number)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_hits() {
        // 쥐띠 1256회 번호는 1, 26, 29, 33, 34, 36
        let d = parse("1256,2026-12-26,1,26,30,33,44,45,36").unwrap();
        assert_eq!(d.hits(0), 3);
        assert!(parse("1256,2026-12-25,1,2,3,4,5,6,7").is_none());
    }
}
