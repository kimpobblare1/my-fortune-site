//! 미니앱이 읽는 회차 자료(data/app)를 채운다.
//!   draws.csv    회차,날짜,번호 6개,보너스,1~5등 1인당 당첨금
//!   winners.csv  회차,1~5등 당첨자 수
//!   stores/N.json  N백 번대 회차의 1등 판매점 [구분, 이름, 주소]
//! 당첨금이나 판매점은 번호보다 늦게 올라오기도 한다. 다 갖춰진 회차만 더하고, 빠진 판매점은 몇 주 동안 다시 찾는다.
use crate::{draw_date, get, num, valid, Balls, MIRROR};
use serde_json::Value;
use std::{collections::BTreeMap, error::Error, fs, path::Path};

/// 판매점이 덜 올라온 회차를 다시 찾아보는 기간
const RETRY_WEEKS: i64 = 8;
type Store = [String; 3];
type Stores = BTreeMap<i64, Vec<Store>>;

#[derive(Debug, PartialEq)]
struct Round { balls: Balls, prizes: [u64; 5], winners: [u64; 5] }

fn round(v: &Value, no: i64) -> Option<Round> {
    if num(&v["draw_no"])? as i64 != no || !v["date"].as_str()?.starts_with(&draw_date(no).iso()) { return None; }
    let mut b = v["numbers"].as_array()?.iter().map(num).collect::<Option<Vec<_>>>()?;
    b.push(num(&v["bonus_no"])?);
    let div = v["divisions"].as_array().filter(|d| d.len() == 5)?;
    let (mut prizes, mut winners) = ([0; 5], [0; 5]);
    for (i, d) in div.iter().enumerate() {
        // 당첨자가 없는 등수는 빈 칸으로 온다
        prizes[i] = d["prize"].as_u64().unwrap_or(0);
        winners[i] = d["winners"].as_u64().unwrap_or(0);
        if (prizes[i] == 0) != (winners[i] == 0) { return None; }
    }
    // 5등이 비어 있으면 아직 집계 전이다
    (winners[4] > 0).then_some(Round { balls: valid(&b)?, prizes, winners })
}

fn stores(v: &Value) -> Option<Vec<Store>> {
    let tidy = |x: &Value| Some(x.as_str()?.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty());
    v.as_array()?.iter().map(|s| Some([tidy(&s["combination"])?, tidy(&s["name"])?, tidy(&s["address"])?])).collect()
}

fn join<T: ToString>(n: &[T]) -> String { n.iter().map(T::to_string).collect::<Vec<_>>().join(",") }

fn number(line: &str) -> Option<i64> { line.split(',').next()?.parse().ok() }

fn load_stores(path: &Path) -> Result<Stores, Box<dyn Error>> {
    if !path.exists() { return Ok(Stores::new()); }
    let all: BTreeMap<String, Vec<Store>> = serde_json::from_str(&fs::read_to_string(path)?)?;
    all.into_iter().map(|(k, v)| Ok((k.parse()?, v))).collect()
}

fn save_stores(path: &Path, all: &Stores) -> Result<(), Box<dyn Error>> {
    let rows = all.iter().map(|(no, s)| Ok(format!("\"{no}\":{}", serde_json::to_string(s)?))).collect::<Result<Vec<_>, serde_json::Error>>()?;
    Ok(fs::write(path, format!("{{{}}}", rows.join(",\n")))?)
}

pub fn update(dir: &Path, last: i64) -> Result<(), Box<dyn Error>> {
    let (draws, wins) = (dir.join("draws.csv"), dir.join("winners.csv"));
    let read = |p: &Path| -> Result<BTreeMap<i64, String>, Box<dyn Error>> {
        fs::read_to_string(p)?.lines().filter(|l| !l.trim().is_empty()).map(|l| Ok((number(l).ok_or_else(|| format!("{}: 읽을 수 없는 줄이에요: {l}", p.display()))?, l.to_string()))).collect()
    };
    let (mut d, mut w) = (read(&draws)?, read(&wins)?);

    let missing: Vec<i64> = (1..=last).filter(|n| !d.contains_key(n) || !w.contains_key(n)).collect();
    for no in &missing {
        match get(&format!("{MIRROR}/results/{no}.json")).and_then(|v| round(&v, *no)) {
            Some(r) => {
                d.insert(*no, format!("{no},{},{},{}", draw_date(*no).iso(), join(&r.balls), join(&r.prizes)));
                w.insert(*no, format!("{no},{}", join(&r.winners)));
                println!("앱 자료: {no}회 당첨금 추가");
            }
            None => println!("앱 자료: {no}회 당첨금이 아직 없어요"),
        }
    }
    if !missing.is_empty() {
        let text = |m: &BTreeMap<i64, String>| m.values().cloned().collect::<Vec<_>>().join("\n") + "\n";
        fs::write(&draws, text(&d))?;
        fs::write(&wins, text(&w))?;
    }

    for no in (last - RETRY_WEEKS + 1).max(1)..=last {
        let Some(first) = w.get(&no).and_then(|l| l.split(',').nth(1)?.parse::<usize>().ok()) else { continue };
        let path = dir.join(format!("stores/{}.json", no / 100));
        let mut all = load_stores(&path)?;
        let have = all.get(&no).map_or(0, Vec::len);
        if have >= first { continue; }
        match get(&format!("{MIRROR}/winning-stores/{no}.json")).and_then(|v| stores(&v)) {
            Some(s) if s.len() > have && s.len() <= first => {
                println!("앱 자료: {no}회 판매점 {}곳 추가 (1등 {first}명)", s.len());
                all.insert(no, s);
                save_stores(&path, &all)?;
            }
            _ => println!("앱 자료: {no}회 판매점이 아직 없어요"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Value {
        json!({"draw_no":1255,"numbers":[4,14,16,23,31,45],"bonus_no":27,"date":"2026-12-19T00:00:00Z","divisions":[{},{"prize":65162676,"winners":73},{"prize":1456484,"winners":3266},{"prize":50000,"winners":165982},{"prize":5000,"winners":2604574}]})
    }

    #[test]
    fn reads_a_round() {
        let r = round(&sample(), 1255).unwrap();
        assert_eq!((r.prizes[0], r.winners[0], r.winners[1], r.balls[6]), (0, 0, 73, 27));
        assert!(round(&sample(), 1254).is_none());
    }

    #[test]
    fn waits_until_prizes_are_complete() {
        let mut v = sample();
        v["divisions"] = json!([{}, {}, {}, {}, {}]);
        assert!(round(&v, 1255).is_none());
        v["divisions"] = json!([]);
        assert!(round(&v, 1255).is_none());
        let mut v = sample();
        v["divisions"][0] = json!({"winners": 14});
        assert!(round(&v, 1255).is_none());
    }

    #[test]
    fn reads_stores() {
        assert_eq!(stores(&json!([{"combination":"자동","name":" 로또  복권방","address":"경기 양주시"}])).unwrap()[0], ["자동", "로또 복권방", "경기 양주시"]);
        assert!(stores(&json!([{"name":"이름만"}])).is_none());
    }

    #[test]
    fn data_files_agree() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/app");
        let nos = |f: &str| fs::read_to_string(dir.join(f)).unwrap().lines().map(|l| number(l).unwrap()).collect::<Vec<_>>();
        let draws = nos("draws.csv");
        assert!(draws.len() >= 1255 && draws.windows(2).all(|p| p[0] < p[1]));
        assert_eq!(draws, nos("winners.csv"));
        for f in fs::read_dir(dir.join("stores")).unwrap() { assert!(!load_stores(&f.unwrap().path()).unwrap().is_empty()); }
    }
}
