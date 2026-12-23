//! 추첨이 끝난 회차의 당첨번호를 data/draws.csv에 더한다.
//!   cargo run -p fetch-draw                               빠진 회차를 찾아 자동으로 받기
//!   cargo run -p fetch-draw -- 1256 1 2 3 4 5 6 7         직접 적기 (회차, 번호 6개, 보너스)
//! 자동으로 받지 못하면 파일을 그대로 두고 끝낸다. 틀린 번호를 올리는 것보다 늦는 편이 낫다.
use serde_json::Value;
use std::{error::Error, fs, io::Write, process::Command, time::{SystemTime, UNIX_EPOCH}};
use unselab::calendar::Date;

const FILE: &str = "data/draws.csv";
/// 기록을 시작하는 회차
const START: i64 = 1256;
const FIRST_DRAW: Date = Date { y: 2002, m: 12, d: 7 };

type Balls = [u32; 7];

fn valid(b: &[u32]) -> Option<Balls> {
    let mut b: Balls = b.try_into().ok()?;
    b[..6].sort_unstable();
    let ok = b.iter().all(|n| (1..=45).contains(n)) && b[..6].windows(2).all(|w| w[0] < w[1]) && !b[..6].contains(&b[6]);
    ok.then_some(b)
}

fn draw_date(no: i64) -> Date { FIRST_DRAW.plus((no - 1) * 7) }

/// 지금까지 추첨이 끝난 마지막 회차. 토요일 저녁 8시 50분 이후를 끝난 것으로 본다.
fn last_done() -> i64 {
    let kst = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64 + 9 * 3600;
    let shifted = kst - (20 * 3600 + 50 * 60);
    (2_440_588 + shifted.div_euclid(86_400) - FIRST_DRAW.jdn()).div_euclid(7) + 1
}

fn get(url: &str) -> Option<Value> {
    let r = Command::new("curl").args(["-sfL", "-m", "20", url]).output().ok()?;
    serde_json::from_slice(&r.stdout).ok()
}

/// 동행복권 당첨결과
fn official(no: i64) -> Option<Balls> {
    let v = get(&format!("https://www.dhlottery.co.kr/lt645/selectPstLt645Info.do?srchLtEpsd={no}"))?;
    let row = v["data"]["list"].as_array()?.iter().find(|r| num(&r["ltEpsd"]) == Some(no as u32))?;
    let keys = ["tm1WnNo", "tm2WnNo", "tm3WnNo", "tm4WnNo", "tm5WnNo", "tm6WnNo", "bnsWnNo"];
    valid(&keys.iter().map(|k| num(&row[*k])).collect::<Option<Vec<_>>>()?)
}

/// 동행복권 결과를 옮겨 두는 공개 저장소
fn mirror(no: i64) -> Option<Balls> {
    let v = get(&format!("https://raw.githubusercontent.com/smok95/lotto/main/results/{no}.json"))?;
    if num(&v["draw_no"])? as i64 != no || !v["date"].as_str()?.starts_with(&draw_date(no).iso()) { return None; }
    let mut b = v["numbers"].as_array()?.iter().map(num).collect::<Option<Vec<_>>>()?;
    b.push(num(&v["bonus_no"])?);
    valid(&b)
}

fn num(v: &Value) -> Option<u32> {
    v.as_u64().map(|n| n as u32).or_else(|| v.as_str()?.parse().ok())
}

fn main() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(FILE)?;
    let have: Vec<i64> = text.lines().skip(1).filter_map(|l| l.split(',').next()?.parse().ok()).collect();
    let args: Vec<u32> = std::env::args().skip(1).map(|a| a.trim_matches(',').parse()).collect::<Result<_, _>>().map_err(|_| "숫자만 적어 주세요")?;

    let mut found: Vec<(i64, Balls)> = Vec::new();
    if let Some((no, rest)) = args.split_first() {
        let no = *no as i64;
        if have.contains(&no) { return Err(format!("{no}회는 이미 있어요").into()); }
        if no < START || no > last_done() { return Err(format!("{no}회는 아직 추첨 전이거나 기록 대상이 아니에요").into()); }
        found.push((no, valid(rest).ok_or("번호 6개와 보너스 1개를 1~45에서 겹치지 않게 적어 주세요")?));
    } else {
        for no in (START..=last_done()).filter(|n| !have.contains(n)) {
            match (official(no), mirror(no)) {
                (Some(a), Some(b)) if a != b => return Err(format!("{no}회 번호가 두 곳에서 서로 달라요: {a:?}, {b:?}").into()),
                (Some(a), _) | (None, Some(a)) => found.push((no, a)),
                (None, None) => println!("{no}회 번호를 아직 받지 못했어요"),
            }
        }
    }

    let mut f = fs::OpenOptions::new().append(true).open(FILE)?;
    for (no, b) in found {
        let nums: Vec<String> = b.iter().map(u32::to_string).collect();
        writeln!(f, "{no},{},{}", draw_date(no).iso(), nums.join(","))?;
        println!("{no}회 추가: {}", nums.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_numbers() {
        assert!(valid(&[4, 14, 16, 23, 31, 45, 27]).is_some());
        assert!(valid(&[4, 4, 16, 23, 31, 45, 27]).is_none());
        assert!(valid(&[4, 14, 16, 23, 31, 46, 27]).is_none());
        assert!(valid(&[4, 14, 16, 23, 31, 45, 45]).is_none());
        assert!(valid(&[4, 14, 16]).is_none());
    }

    #[test]
    fn dates() { assert_eq!(draw_date(1255).iso(), "2026-12-19"); }
}
