//! content/dreams/*.toml 읽기
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dream {
    pub slug: String,
    pub name: String,
    pub title: String,
    pub description: String,
    pub lead: String,
    pub rule_title: String,
    pub rules: Vec<Rule>,
    pub scenes: Vec<Scene>,
    /// 같은 이름의 .svg 그림
    #[serde(skip)]
    pub art: String,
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
pub const ACTS: [&str; 8] = [
    "따라와요", "물어요", "감거나 안겨요", "집에 들어와요",
    "죽이거나 쫓아내요", "떠나거나 사라져요", "얻거나 먹어요", "모습이 특별해요",
];

fn load_one(p: &Path) -> Result<Dream, Box<dyn Error>> {
    let mut d: Dream = toml::from_str(&fs::read_to_string(p)?).map_err(|e| format!("{}: {e}", p.display()))?;
    if let Some(s) = d.scenes.iter().find(|s| !ACTS.contains(&s.act.as_str())) {
        return Err(format!("{}: 모르는 act예요: {}", p.display(), s.act).into());
    }
    let svg = p.with_extension("svg");
    d.art = fs::read_to_string(&svg).map_err(|e| format!("{}: {e}", svg.display()))?;
    Ok(d)
}

pub fn load(dir: &Path) -> Result<Vec<Dream>, Box<dyn Error>> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|x| x == "toml"));
    paths.sort();
    paths.iter().map(|p| load_one(p)).collect()
}
