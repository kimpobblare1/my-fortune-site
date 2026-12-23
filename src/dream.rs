//! content/dreams/*.toml 읽기
use crate::calendar::Date;
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dream {
    pub slug: String,
    /// 공개하는 날. 이 날짜가 되면 저절로 나타난다
    pub date: String,
    pub kind: Kind,
    pub name: String,
    pub title: String,
    pub description: String,
    pub lead: String,
    pub rule_title: String,
    pub rules: Vec<Rule>,
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub faq: Vec<Rule>,
    /// 같은 이름의 .svg 그림
    #[serde(skip)]
    pub art: String,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
pub enum Kind {
    #[serde(rename = "animal")] Animal,
    #[serde(rename = "thing")] Thing,
}

#[derive(Deserialize)]
pub struct Rule { pub q: String, pub a: String }

#[derive(Deserialize, Clone, Copy, PartialEq)]
pub enum Lean {
    #[serde(rename = "길몽")] Good,
    #[serde(rename = "흉몽")] Bad,
    #[serde(rename = "갈림")] Split,
}
impl Lean {
    pub fn text(self) -> &'static str {
        match self { Lean::Good => "대체로 좋게 봐요", Lean::Bad => "대체로 조심하라고 봐요", Lean::Split => "상황에 따라 갈려요" }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub id: String,
    pub title: String,
    pub keys: String,
    /// 꿈속에서 일어난 일. ACTS 가운데 하나
    pub act: String,
    pub lean: Lean,
    pub old: String,
    pub mind: String,
    #[serde(rename = "do")]
    pub todo: String,
}

/// 해몽 첫 화면에서 장면을 묶는 순서
pub const ACTS: [&str; 14] = [
    "따라와요", "물어요", "감거나 안겨요", "집에 들어와요", "만나거나 말해요", "얻거나 먹어요", "묻거나 만져요",
    "빠지거나 부서져요", "타거나 번져요", "넘치거나 잠겨요", "죽이거나 쫓아내요", "떠나거나 사라져요", "찾거나 헤매요", "모습이 특별해요",
];

fn load_one(p: &Path) -> Result<Dream, Box<dyn Error>> {
    let mut d: Dream = toml::from_str(&fs::read_to_string(p)?).map_err(|e| format!("{}: {e}", p.display()))?;
    if let Some(s) = d.scenes.iter().find(|s| !ACTS.contains(&s.act.as_str())) {
        return Err(format!("{}: 모르는 act예요: {}", p.display(), s.act).into());
    }
    if Date::parse(&d.date).is_none() { return Err(format!("{}: date는 2026-12-28처럼 적어 주세요", p.display()).into()); }
    let mut ids: Vec<&str> = d.scenes.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    if ids.windows(2).any(|w| w[0] == w[1]) { return Err(format!("{}: 같은 id가 두 번 나와요", p.display()).into()); }
    let svg = p.with_extension("svg");
    d.art = fs::read_to_string(&svg).map_err(|e| format!("{}: {e}", svg.display()))?;
    Ok(d)
}

/// 공개한 해몽을 새것부터. `until`보다 뒤의 날짜는 아직 내보내지 않는다.
pub fn load(dir: &Path, until: Option<Date>) -> Result<Vec<Dream>, Box<dyn Error>> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|x| x == "toml"));
    paths.sort();
    let mut all = paths.iter().map(|p| load_one(p)).collect::<Result<Vec<_>, _>>()?;
    all.retain(|d| until.is_none_or(|u| d.date <= u.iso()));
    all.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(all)
}
