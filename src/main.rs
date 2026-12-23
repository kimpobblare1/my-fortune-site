//! 운세연구소 정적 사이트 생성기
//!   cargo run --release                      오늘 날짜로 dist/ 생성
//!   cargo run --release -- --date 2026-12-23  날짜 지정
//!   cargo run --release -- --preview          광고 없이, 검색 제외로 생성
mod calendar;
mod dream;
mod lotto;
mod luck;
mod newyear;
mod pages;
mod zodiac;

use calendar::Date;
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
    let mut ctx = pages::Ctx { today: Date::today_kst(), preview: false };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--preview" => ctx.preview = true,
            "--date" => ctx.today = args.next().as_deref().and_then(Date::parse).ok_or("--date 뒤에는 2026-12-23 같은 날짜가 필요해요")?,
            _ => return Err(format!("모르는 옵션이에요: {a}").into()),
        }
    }

    let out = Path::new("dist");
    if out.exists() { fs::remove_dir_all(out)?; }
    copy_dir(Path::new("static"), out)?;
    for dir in ["dream", "2027"] { fs::create_dir_all(out.join(dir))?; }

    let dreams = dream::load(Path::new("content/dreams"))?;
    let fortunes = newyear::load(Path::new("content/year2027"))?;
    let mut files = vec![
        ("index.html".to_string(), pages::home(&ctx, &dreams)),
        ("lotto.html".to_string(), pages::lotto_page(&ctx)),
        ("dream/index.html".to_string(), pages::dream_index(&ctx, &dreams)),
        ("2027/index.html".to_string(), pages::year_index(&ctx, &fortunes)),
    ];
    files.extend(dreams.iter().map(|d| (format!("dream/{}.html", d.slug), pages::dream_page(&ctx, d, &dreams))));

    files.extend(fortunes.iter().enumerate().map(|(i, f)| (format!("2027/{}.html", zodiac::ZODIAC[i].slug), pages::year_page(&ctx, i, f))));

    let mut map = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for (path, body) in &files {
        fs::write(out.join(path), body.clone().into_string())?;
        let url = if path == "index.html" { "" } else { path };
        map += &format!("  <url><loc>{}{url}</loc></url>\n", pages::BASE);
    }
    fs::write(out.join("sitemap.xml"), map + "</urlset>\n")?;
    println!("{} 기준으로 {}쪽을 만들었어요", ctx.today.iso(), files.len());
    Ok(())
}
