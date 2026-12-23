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
    pub lean: Lean,
    pub old: String,
    pub mind: String,
    #[serde(rename = "do")]
    pub todo: String,
}

pub fn load(dir: &Path) -> Result<Vec<Dream>, Box<dyn Error>> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|x| x == "toml"));
    paths.sort();
    paths.iter()
        .map(|p| toml::from_str(&fs::read_to_string(p)?).map_err(|e| format!("{}: {e}", p.display()).into()))
        .collect()
}
