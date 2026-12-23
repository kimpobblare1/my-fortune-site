//! 운세연구소 정적 사이트 생성기
//!   cargo run --release                      오늘 날짜로 dist/ 생성
//!   cargo run --release -- --date 2026-12-23  날짜 지정
//!   cargo run --release -- --all              아직 공개 전인 해몽까지 모두 생성
//!   cargo run --release -- --preview          광고 없이, 검색 제외로 생성

use unselab::{calendar, lunar, saju, zodiac};

mod draws;
mod check_page;
mod dream;
mod lab;
mod lotto;
mod luck;
mod more;
mod newyear;
mod pages;
mod rss;
mod stores;
mod weekly;


use unselab::calendar::Date;
use std::{error::Error, fs, path::Path};

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let dest = to.join(e.file_name());
        if e.file_type()?.is_dir() { copy_dir(&e.path(), &dest)? } else { fs::copy(e.path(), dest)?; }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut ctx = pages::Ctx { today: Date::today_kst(), preview: false, draws: draws::load(Path::new("data/draws.csv"))?, lab: false, check: false, stores: false };
    let mut all = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--preview" => ctx.preview = true,
            "--all" => all = true,
            "--date" => ctx.today = args.next().as_deref().and_then(Date::parse).ok_or("--date 뒤에는 2026-12-23 같은 날짜가 필요해요")?,
            _ => return Err(format!("모르는 옵션이에요: {a}").into()),
        }
    }

    let out = Path::new("dist");
    ctx.lab = all || lab::OPEN.is_some_and(|d| d <= ctx.today.iso().as_str());
    ctx.check = all || check_page::OPEN.is_some_and(|d| d <= ctx.today.iso().as_str());
    ctx.stores = all || stores::OPEN.is_some_and(|d| d <= ctx.today.iso().as_str());
    if out.exists() { fs::remove_dir_all(out)?; }
    copy_dir(Path::new("static"), out)?;
    let wasm = std::env::var("UNSELAB_WASM").unwrap_or_else(|_| "target/wasm32-unknown-unknown/release/unselab_wasm.wasm".into());
    fs::copy(&wasm, out.join("assets/saju.wasm")).map_err(|_| "사주 계산기 파일이 없어요. 먼저 실행해 주세요: cargo build --release -p unselab-wasm --target wasm32-unknown-unknown")?;
    for dir in ["dream", "2027", "saju", "zodiac", "lab", "blog", "daily"] { fs::create_dir_all(out.join(dir))?; }

    let dreams = dream::load(Path::new("content/dreams"), (!all).then_some(ctx.today))?;
    let words = weekly::load(Path::new("content/weekly.toml"))?;
    let fortunes = newyear::load(Path::new("content/year2027"))?;
    let people = more::load_personalities(Path::new("content/personality"))?;
    let guides = more::load_guides(Path::new("content/guides"))?;
    let mut files = vec![
        ("index.html".to_string(), pages::home(&ctx, &dreams, &words)),
        ("lotto.html".to_string(), pages::lotto_page(&ctx)),
        ("dream/index.html".to_string(), pages::dream_index(&ctx, &dreams)),
        ("2027/index.html".to_string(), pages::year_index(&ctx, &fortunes)),
    ];
    files.extend([
        ("saju-fortune.html".to_string(), more::saju(&ctx, &guides)),
        ("zodiac.html".to_string(), more::finder(&ctx, &people)),
        ("about.html".to_string(), more::about(&ctx)),
        ("contact.html".to_string(), more::contact(&ctx)),
        ("privacy.html".to_string(), more::privacy(&ctx)),
    ]);
    files.extend(people.iter().enumerate().map(|(i, p)| (format!("zodiac/{}.html", zodiac::ZODIAC[i].slug), more::personality(&ctx, i, p))));
    files.extend(guides.iter().enumerate().map(|(i, g)| (format!("saju/{}.html", g.slug), more::guide(&ctx, &guides, i))));
    files.extend(dreams.iter().map(|d| (format!("dream/{}.html", d.slug), pages::dream_page(&ctx, d, &dreams))));

    files.extend(fortunes.iter().enumerate().map(|(i, f)| (format!("2027/{}.html", zodiac::ZODIAC[i].slug), pages::year_page(&ctx, i, f))));

    if ctx.check {
        files.push((check_page::PATH.to_string(), check_page::page(&ctx)));
        // 지난 회차와 새로 받은 회차를 한 파일로 이어 브라우저가 읽게 한다
        let past = fs::read_to_string("data/history.csv")?;
        let new = fs::read_to_string("data/draws.csv")?;
        let body: Vec<&str> = past.lines().skip(1).chain(new.lines().skip(1)).filter(|l| !l.trim().is_empty()).collect();
        fs::write(out.join("assets/draws.csv"), body.join("\n") + "\n")?;
    }
    if ctx.stores {
        let st = stores::load(Path::new("data/stores.tsv"))?;
        files.push((stores::PATH.to_string(), stores::page(&ctx, &st)));
        fs::write(out.join("assets/stores.tsv"), &st.table)?;
    }
    if ctx.lab {
        files.push((lab::PATH.to_string(), lab::page(&ctx, &lab::run(Path::new("data/history.csv"))?)));
    }

    let mut map = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for (path, body) in &files {
        fs::write(out.join(path), body.clone().into_string())?;
        let url = if path == "index.html" { "" } else { path };
        // 바뀐 날을 확실히 아는 페이지에만 적는다
        let changed = match path.as_str() {
            "index.html" | "lotto.html" => Some(ctx.today.monday().iso()),
            "dream/index.html" => dreams.first().map(|d| d.date.clone()),
            _ => dreams.iter().find(|d| *path == format!("dream/{}.html", d.slug)).map(|d| d.date.clone()),
        };
        let lastmod = changed.map(|d| format!("<lastmod>{d}</lastmod>")).unwrap_or_default();
        map += &format!("  <url><loc>{}{url}</loc>{lastmod}</url>\n", pages::BASE);
    }
    fs::write(out.join("rss.xml"), rss::feed(&ctx, &dreams, &fortunes))?;
    fs::write(out.join("404.html"), more::not_found(&ctx).into_string())?;
    for (old, new) in more::moves() {
        if files.iter().all(|(p, _)| *p != new) { return Err(format!("{old}: 옮겨 갈 {new}가 없어요").into()); }
        fs::write(out.join(old), more::moved(&new).into_string())?;
    }
    fs::write(out.join("sitemap.xml"), map + "</urlset>\n")?;
    println!("{} 기준으로 {}쪽을 만들었어요", ctx.today.iso(), files.len());
    Ok(())
}
