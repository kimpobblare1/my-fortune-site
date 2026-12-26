//! lotto-data/results/회차.json: 추첨이 끝난 회차의 당첨번호와 당첨금. 미니앱도 같은 자료를 읽는다.
use crate::calendar::Date;
use crate::lotto;
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

/// 띠별 번호를 사이트에 올리기 시작한 회차. 적중 기록은 여기서부터 쌓는다.
pub const START: i64 = unselab::rounds::START as i64;

#[derive(Deserialize)]
struct Prize { prize: i64, winners: i64 }
#[derive(Deserialize)]
struct Raw { draw_no: i64, date: String, numbers: Vec<u32>, bonus_no: u32, divisions: Vec<Prize> }

pub struct Draw { pub no: i64, pub date: Date, pub numbers: Vec<u32>, pub bonus: u32, prizes: Vec<i64>, winners: Vec<i64> }

/// `today`까지 추첨한 회차를 오래된 순서로 읽는다
pub fn load(dir: &Path, today: Date) -> Result<Vec<Draw>, Box<dyn Error>> {
    let mut all = Vec::new();
    for e in fs::read_dir(dir)? {
        let path = e?.path();
        let d = parse(&fs::read_to_string(&path)?).ok_or_else(|| format!("{}: 읽을 수 없는 회차예요", path.display()))?;
        if d.date.jdn() <= today.jdn() { all.push(d); }
    }
    all.sort_by_key(|d| d.no);
    Ok(all)
}

fn parse(text: &str) -> Option<Draw> {
    let r: Raw = serde_json::from_str(text).ok()?;
    let date = Date::parse(&r.date)?;
    let mut n = r.numbers.clone();
    n.push(r.bonus_no);
    n.sort_unstable();
    n.dedup();
    if n.len() != 7 || n[0] < 1 || n[6] > 45 || r.divisions.len() != 5 || lotto::draw_no(date) != r.draw_no || date.weekday() != 5 { return None; }
    Some(Draw { no: r.draw_no, date, numbers: r.numbers, bonus: r.bonus_no, prizes: r.divisions.iter().map(|d| d.prize).collect(), winners: r.divisions.iter().map(|d| d.winners).collect() })
}

impl Draw {
    /// 그 회차에 이 띠 번호가 몇 개 맞았는지
    pub fn hits(&self, zodiac: usize) -> usize {
        lotto::picks(self.date, zodiac).iter().filter(|p| self.numbers.contains(&p.number)).count()
    }

    /// 브라우저가 읽는 한 줄: 회차,날짜,번호6개,보너스,1~5등 당첨금,1~5등 당첨자 수
    pub fn line(&self) -> String {
        let n = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        format!("{},{},{},{},{},{}\n", self.no, self.date.iso(), self.numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(","), self.bonus, n(&self.prizes), n(&self.winners))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_round() {
        let all = load(Path::new("lotto-data/results"), Date { y: 2026, m: 12, d: 26 }).unwrap();
        assert_eq!(all.len(), 1256);
        assert!(all.iter().enumerate().all(|(i, d)| d.no == i as i64 + 1));
        assert_eq!((all[1255].numbers.as_slice(), all[1255].bonus), (&[9, 10, 15, 21, 23, 40][..], 28));
        // 오래된 자료와도 같아야 한다
        let old = fs::read_to_string("data/history.csv").unwrap();
        for (l, d) in old.lines().skip(1).zip(&all) { assert!(d.line().starts_with(l), "{l}"); }
        assert_eq!(load(Path::new("lotto-data/results"), Date { y: 2026, m: 12, d: 25 }).unwrap().len(), 1255);
    }
}
