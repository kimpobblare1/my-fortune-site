//! 사주, 띠 찾기, 띠 성격, 안내 페이지
use crate::pages::{layout, Ctx, Head, ZODIAC_ART};
use crate::saju::HOURS;
use crate::zodiac::{birth_years, relation, Relation, ZODIAC};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use serde::Deserialize;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Personality {
    pub hook: String,
    pub lead: String,
    pub good: Vec<String>,
    pub care: Vec<String>,
    pub parts: Vec<Part>,
}
#[derive(Deserialize)]
pub struct Part { pub h: String, pub p: String }

pub fn load_personalities(dir: &Path) -> Result<Vec<Personality>, Box<dyn Error>> {
    ZODIAC.iter().map(|z| {
        let p = dir.join(format!("{}.toml", z.slug));
        toml::from_str(&fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?).map_err(|e| format!("{}: {e}", p.display()).into())
    }).collect()
}

/// 읽는 순서대로
const GUIDES: [&str; 6] = ["what-is-saju", "ten-stems-twelve-branches", "five-elements", "ten-gods", "strength-and-decades", "how-we-calculate"];

pub struct Guide { pub slug: &'static str, pub title: String, pub description: String, pub html: String }

pub fn load_guides(dir: &Path) -> Result<Vec<Guide>, Box<dyn Error>> {
    #[derive(Deserialize)]
    struct Front { title: String, description: String }
    GUIDES.iter().map(|slug| {
        let p = dir.join(format!("{slug}.md"));
        let text = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let (front, body) = text.strip_prefix("+++\n").and_then(|t| t.split_once("+++\n")).ok_or_else(|| format!("{}: 맨 위에 +++ 로 감싼 제목이 필요해요", p.display()))?;
        let f: Front = toml::from_str(front).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, pulldown_cmark::Parser::new_ext(body, pulldown_cmark::Options::ENABLE_TABLES));
        let html = html.replace("<table>", "<div class=\"wide\"><table>").replace("</table>", "</table></div>");
        Ok(Guide { slug, title: f.title, description: f.description, html })
    }).collect()
}

fn birthday_form(kind: u8, button: &str) -> Markup {
    html! {
        form.birth data-kind=(kind) novalidate {
            fieldset.pick {
                legend { "생일 달력" }
                label { input type="radio" name="cal" value="solar" checked; span { "양력" } }
                label { input type="radio" name="cal" value="lunar"; span { "음력" } }
            }
            div.ymd {
                label { "태어난 해" input #year name="y" inputmode="numeric" maxlength="4" placeholder="예) 1967" autocomplete="off"; }
                label { "월" input #month name="m" inputmode="numeric" maxlength="2" placeholder="예) 1" autocomplete="off"; }
                label { "일" input #day name="d" inputmode="numeric" maxlength="2" placeholder="예) 2" autocomplete="off"; }
            }
            label.leap hidden { input #leap type="checkbox" name="leap"; " 윤달에 태어났어요" }
            @if kind == 0 {
                label { "태어난 시"
                    select #hour name="hour" {
                        option value="-1" { "몰라요" }
                        @for (i, (name, span, _)) in HOURS.iter().enumerate() { option value=(i) { (name) " (" (span) ")" } }
                    }
                }
                fieldset.pick {
                    legend { "성별 (열 해 흐름의 방향에 써요)" }
                    label { input type="radio" name="sex" value="f" checked; span { "여자" } }
                    label { input type="radio" name="sex" value="m"; span { "남자" } }
                }
            }
            button type="submit" { (button) }
            p.small { "계산은 이 기기 안에서 끝나요. 생일은 저장하거나 보내지 않아요." }
            noscript { p.error { "이 계산기는 자바스크립트가 켜져 있어야 움직여요." } }
        }
    }
}

pub fn saju(ctx: &Ctx, guides: &[Guide]) -> Markup {
    let title = "무료 사주 보기: 내 사주팔자와 대운 | 운세연구소";
    let desc = "생일을 넣으면 사주 여덟 글자, 오행, 타고난 성향, 열 해마다 바뀌는 대운, 2027년 흐름까지 무료로 풀어 드려요. 음력과 윤달도 돼요.";
    layout(ctx, Head { path: "saju-fortune.html", title, description: desc, active: "saju-fortune.html" }, html! {
        section.hero.form-hero {
            div.ask {
                h1 { span { "내 사주" } " " span { "여덟 글자 보기" } }
                p { "생일을 넣으면 여덟 글자를 세우고, 어떤 사람인지와 지금이 어떤 때인지 풀어 드려요. 태어난 시를 몰라도 괜찮아요." }
                ul.pals aria-hidden="true" { @for i in [1, 4, 7, 9] { li { (PreEscaped(ZODIAC_ART[i])) } } }
            }
            (birthday_form(0, "내 사주 보기"))
        }
        div.result #result tabindex="-1" {}
        section.guides {
            h2 { "사주가 처음이라면" }
            p { "여섯 편을 차례로 읽으면 내 여덟 글자를 스스로 읽을 수 있어요." }
            ol { @for g in guides { li { a href={ "saju/" (g.slug) ".html" } { b { (g.title) } span { (g.description) } } } } }
        }
    })
}

pub fn finder(ctx: &Ctx, all: &[Personality]) -> Markup {
    let title = "내 띠 찾기, 음력 양력 생일 변환 | 운세연구소";
    let desc = "음력 생일이나 1월, 2월생도 헷갈리지 않게 띠를 찾아 드려요. 음력과 양력 생일, 태어난 해의 이름, 만 나이를 한 번에 확인하세요.";
    layout(ctx, Head { path: "zodiac.html", title, description: desc, active: "zodiac.html" }, html! {
        section.hero.form-hero {
            div.ask {
                h1 { span { "내 띠 찾기" } }
                p { "띠는 1월 1일이 아니라 설날에 바뀌어요. 음력이든 양력이든 아는 생일을 넣으면 띠와 반대쪽 생일을 함께 알려 드려요." }
                ul.pals aria-hidden="true" { @for i in [0, 2, 3, 11] { li { (PreEscaped(ZODIAC_ART[i])) } } }
            }
            (birthday_form(1, "내 띠 찾기"))
        }
        div.result #result tabindex="-1" {}
        section.verdicts {
            h2 { "열두 띠의 성격과 궁합" }
            div.verdict.all { ul { @for (i, z) in ZODIAC.iter().enumerate() {
                li { a href={ "zodiac/" (z.slug) ".html" } { (PreEscaped(ZODIAC_ART[i])) span { b { (z.name) "띠" } (all[i].hook) } } }
            } } }
        }
        section.years-table {
            h2 { "태어난 해로 보는 띠" }
            p { "설날 전에 태어났다면 한 해 앞의 띠예요." }
            div.wide { table {
                thead { tr { th scope="col" { "띠" } th scope="col" { "태어난 해" } } }
                tbody { @for (i, z) in ZODIAC.iter().enumerate() { tr {
                    th scope="row" { (z.name) }
                    td { (birth_years(i).iter().map(|y| y.to_string()).collect::<Vec<_>>().join(", ")) }
                } } }
            } }
        }
    })
}

fn with(r: Relation) -> &'static str {
    match r {
        Relation::Pair => "육합이에요. 서로 다른 점이 부딪히지 않고 맞물려요. 오래 볼수록 편해지는 짝이에요.",
        Relation::Trio => "삼합이에요. 같은 곳을 보고 걷는 사이라 함께 일을 벌이기 좋아요.",
        Relation::Clash => "충이에요. 정반대라 끌리기도 하고 부딪히기도 해요. 역할을 나누면 서로에게 없는 것을 배워요.",
        Relation::Harm => "해예요. 악의 없는 말이 서운하게 들리기 쉬워요. 짐작하지 말고 물어보면 풀려요.",
        Relation::Friction => "형이에요. 서로의 예민한 곳을 건드리기 쉬워요. 급할 때 중요한 이야기를 하지 않는 것이 요령이에요.",
        Relation::Same => "같은 띠예요. 척하면 척이지만 단점도 닮아서, 한 사람은 브레이크를 맡아야 해요.",
        Relation::Plain => "",
    }
}

pub fn personality(ctx: &Ctx, i: usize, p: &Personality) -> Markup {
    let z = &ZODIAC[i];
    let path = format!("zodiac/{}.html", z.slug);
    let title = format!("{}띠 성격과 궁합: {} | 운세연구소", z.name, p.hook);
    let of = |rs: &[Relation]| (0..12).filter(|&j| rs.contains(&relation(i, j))).collect::<Vec<_>>();
    let good = of(&[Relation::Pair, Relation::Trio]);
    let care = of(&[Relation::Clash, Relation::Harm, Relation::Friction]);
    let list = |v: &[usize]| v.iter().map(|&j| ZODIAC[j].name).collect::<Vec<_>>().join(", ");
    let desc = format!("{}띠의 성격과 강점, 일과 돈, 사랑 방식을 풀었어요. 잘 맞는 띠는 {}, 조심할 띠는 {}예요.", z.name, list(&good), list(&care));
    let row = |v: &[usize]| html! { ul { @for &j in v {
        li { a href={ (ZODIAC[j].slug) ".html" } { (PreEscaped(ZODIAC_ART[j])) span { b { (z.name) "띠와 " (ZODIAC[j].name) "띠" } (with(relation(i, j))) } } }
    } } };
    layout(ctx, Head { path: &path, title: &title, description: &desc, active: "zodiac.html" }, html! {
        section.dream-hero.year-hero {
            div.portrait { (PreEscaped(ZODIAC_ART[i])) }
            div {
                h1 { span { (z.name) "띠" } " " span { "성격과 궁합" } }
                p.hook { (p.hook) }
                p { (p.lead) }
                dl {
                    div { dt { "오행" } dd { (z.element.name()) } }
                    div { dt { "잘 맞는 띠" } dd { (list(&good)) } }
                    div { dt { "조심할 띠" } dd { (list(&care)) } }
                }
            }
        }
        section.sides {
            div { h2 { "이런 점이 빛나요" } ul { @for t in &p.good { li { (t) } } } }
            div { h2 { "이런 점은 살펴요" } ul { @for t in &p.care { li { (t) } } } }
        }
        section.parts { @for x in &p.parts { article { h2 { (x.h) } p { (x.p) } } } }
        section.verdicts {
            h2 { (z.name) "띠의 궁합" }
            div.verdict { div { h3 { "잘 맞는 띠" } p { "육합 하나와 삼합 둘이에요." } } (row(&good)) }
            div.verdict { div { h3 { "조심할 띠" } p { "피하라는 뜻이 아니라 방법이 필요한 사이예요." } } (row(&care)) }
            div.verdict { div { h3 { "같은 띠" } } (row(&[i])) }
            p.small { "띠 궁합은 여덟 글자 가운데 한 글자만 견준 것이에요. 여기 없는 띠는 특별히 돕거나 막지 않는 사이예요." }
        }
        section.dreams {
            h2 { (z.name) "띠 더 보기" }
            p.links {
                a href={ "../2027/" (z.slug) ".html" } { "2027년 " (z.name) "띠 운세" }
                a href={ "../index.html#" (z.slug) } { "이번 주 " (z.name) "띠 운세" }
                a href="../zodiac.html" { "다른 띠 보기" }
            }
        }
    })
}

pub fn guide(ctx: &Ctx, all: &[Guide], i: usize) -> Markup {
    let g = &all[i];
    let path = format!("saju/{}.html", g.slug);
    layout(ctx, Head { path: &path, title: &format!("{} | 운세연구소", g.title), description: &g.description, active: "saju-fortune.html" }, html! {
        article.prose {
            p.small { "사주 익히기 " (i + 1) "번째, 모두 " (all.len()) "편" }
            h1 { (g.title) }
            (PreEscaped(&g.html))
        }
        section.band {
            div { h2 { "내 여덟 글자로 확인해 보세요" } p { "생일을 넣으면 방금 읽은 내용이 내 사주에서는 어떻게 나타나는지 볼 수 있어요." } a.btn href="../saju-fortune.html" { "내 사주 보기" } }
            @if let Some(n) = all.get(i + 1) { div { h2 { "다음 글" } p { a href={ (n.slug) ".html" } { (n.title) } } } }
        }
    })
}

const EMAIL: &str = "unselabcontact@gmail.com";

pub fn about(ctx: &Ctx) -> Markup {
    layout(ctx, Head { path: "about.html", title: "운세연구소 소개 | 운세연구소", description: "운세연구소가 어떤 곳인지, 운세와 로또 번호를 어떤 기준으로 만드는지 소개해요.", active: "" }, html! {
        article.prose {
            h1 { "운세연구소를 소개해요" }
            p { "운세연구소는 어려운 말 없이, 이유를 숨기지 않고 운세를 읽어 주는 곳이에요. 유통업계에서 일해 온 운영자 한 사람이 만들고 있어요." }
            h2 { "이렇게 만들어요" }
            div.wide { table { thead { tr { th { "내용" } th { "기준" } } } tbody {
                tr { th scope="row" { "주간 띠별 운세" } td { "그날의 일진과 띠가 맺는 육합, 삼합, 충, 해, 형 관계" } }
                tr { th scope="row" { "띠별 로또 번호" } td { "오행 숫자로 후보를 좁힌 뒤 회차로 정해지는 무작위. 추첨 뒤 맞은 개수를 공개해요" } }
                tr { th scope="row" { "사주 풀이" } td { "태양의 위치로 구한 절기와 한국 음력. " a href="saju/how-we-calculate.html" { "계산 방법과 한계" } } }
                tr { th scope="row" { "꿈해몽" } td { "널리 전해 오는 풀이와, 그 장면을 마음으로 읽는 풀이를 나눠서 적어요" } }
            } } }
            h2 { "지키는 약속" }
            ul {
                li { "당첨이나 성공을 장담하지 않아요." }
                li { "겁을 주어 부적이나 상담을 팔지 않아요." }
                li { "틀린 내용을 알려 주시면 확인하고 고쳐요." }
                li { "입력한 생일은 저장하지도 보내지도 않아요." }
            }
            p { "이곳의 풀이는 하루를 돌아보기 위한 읽을거리예요. 건강, 투자, 법률처럼 중요한 결정은 전문가와 상의해 주세요." }
            p { a href="contact.html" { "문의하기" } }
        }
    })
}

pub fn contact(ctx: &Ctx) -> Markup {
    layout(ctx, Head { path: "contact.html", title: "문의하기 | 운세연구소", description: "오류 제보, 내용 제안, 제휴 문의를 보내는 방법이에요.", active: "" }, html! {
        article.prose {
            h1 { "문의하기" }
            p { "틀린 내용, 보고 싶은 꿈풀이, 제휴 제안까지 무엇이든 메일로 보내 주세요." }
            p.mail { a href={ "mailto:" (EMAIL) } { (EMAIL) } }
            h2 { "이렇게 적어 주시면 빨라요" }
            ul {
                li { "오류 제보: 어느 페이지에서 무엇이 달랐는지" }
                li { "꿈풀이 제안: 무엇이 나와서 어떤 행동을 했는지" }
                li { "제휴와 광고: 회사 이름과 제안 내용" }
            }
            p { "주민등록번호나 비밀번호 같은 개인정보는 적지 말아 주세요. 개인 사주 상담이나 번호 추천은 메일로 하지 않아요." }
        }
    })
}

pub fn privacy(ctx: &Ctx) -> Markup {
    layout(ctx, Head { path: "privacy.html", title: "개인정보처리방침 | 운세연구소", description: "운세연구소가 다루는 정보와 광고 쿠키, 거부하는 방법을 안내해요.", active: "" }, html! {
        article.prose {
            h1 { "개인정보처리방침" }
            p { "시행일: 2026년 12월 23일" }
            h2 { "1. 입력한 생일" }
            p { "사주와 띠 찾기에 넣은 생일, 태어난 시, 성별은 이용자의 기기 안에서만 계산에 쓰여요. 운세연구소는 이 정보를 받거나 저장하지 않아요. 회원가입도 없어요." }
            h2 { "2. 기기에 저장하는 것" }
            p { "고른 띠를 다음에도 보여 드리려고 띠 이름 하나를 브라우저 저장 공간에 남겨요. 브라우저에서 사이트 데이터를 지우면 사라져요." }
            h2 { "3. 광고와 쿠키" }
            p { "이 사이트는 Google AdSense를 사용하거나 사용할 예정이에요. Google을 비롯한 제3자 광고 사업자는 쿠키를 사용해 이용자가 이 사이트나 다른 사이트를 방문한 기록을 바탕으로 광고를 보여 줄 수 있어요." }
            ul {
                li { a href="https://adssettings.google.com" { "Google 광고 설정" } "에서 맞춤 광고를 끌 수 있어요." }
                li { a href="https://www.aboutads.info/choices" { "aboutads.info" } "에서 다른 광고 사업자의 맞춤 광고 쿠키를 거부할 수 있어요." }
                li { a href="https://policies.google.com/technologies/partner-sites" { "Google이 파트너 사이트의 정보를 사용하는 방식" } "도 확인할 수 있어요." }
            }
            h2 { "4. 접속 기록" }
            p { "이 사이트는 GitHub Pages에서 제공돼요. GitHub는 보안과 운영을 위해 방문자의 IP 주소 같은 접속 기록을 남길 수 있어요. 자세한 내용은 " a href="https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement" { "GitHub 개인정보 보호정책" } "에 있어요." }
            h2 { "5. 메일로 보낸 정보" }
            p { "문의 메일의 주소와 내용은 답변에만 쓰고, 문의가 끝나면 지워요. 먼저 지워 달라고 요청하셔도 돼요." }
            h2 { "6. 책임자와 문의" }
            p { "개인정보에 관한 일은 운세연구소 운영자가 맡고 있어요. " a href={ "mailto:" (EMAIL) } { (EMAIL) } "으로 연락해 주세요." }
            h2 { "7. 바뀔 때" }
            p { "내용이 바뀌면 이 페이지에 시행일과 함께 알려 드려요." }
        }
    })
}

pub fn not_found(ctx: &Ctx) -> Markup {
    layout(ctx, Head { path: "404.html", title: "페이지를 찾을 수 없어요 | 운세연구소", description: "주소가 바뀌었거나 없어진 페이지예요.", active: "" }, html! {
        article.prose.lost {
            (PreEscaped(ZODIAC_ART[8]))
            h1 { "여기에는 아무것도 없어요" }
            p { "주소가 바뀌었거나 없어진 페이지예요. 찾으시던 것이 아래에 있을지도 몰라요." }
            p.links { a href="/index.html" { "이번 주 띠별 운세" } a href="/lotto.html" { "띠별 로또 번호" } a href="/dream/index.html" { "꿈해몽" } a href="/saju-fortune.html" { "내 사주 보기" } }
        }
    })
}

/// 옛 주소에서 새 주소로 넘기는 페이지
pub fn moved(to: &str) -> Markup {
    let url = format!("{}{to}", crate::pages::BASE);
    html! {
        (DOCTYPE)
        html lang="ko" { head {
            meta charset="utf-8"; title { "주소가 바뀌었어요 | 운세연구소" }
            link rel="canonical" href=(url); meta http-equiv="refresh" content={ "0; url=/" (to) };
        } body { p { "주소가 바뀌었어요. " a href={ "/" (to) } { "새 페이지로 가기" } } } }
    }
}

/// (옛 주소, 새 주소)
pub fn moves() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = [
        ("blog/saju-what-is-it.html", "saju/what-is-saju.html"), ("blog/saju-basic-02.html", "saju/ten-stems-twelve-branches.html"),
        ("blog/saju-basic-03.html", "saju/ten-stems-twelve-branches.html"), ("blog/saju-basic-04.html", "saju/five-elements.html"),
        ("blog/saju-basic-05.html", "saju/how-we-calculate.html"), ("blog/saju-basic-06.html", "saju/ten-gods.html"),
        ("blog/saju-basic-07.html", "saju/strength-and-decades.html"), ("blog/saju-basic-08.html", "saju/strength-and-decades.html"),
        ("blog/saju-basic-09.html", "saju/five-elements.html"), ("blog/saju-basic-10.html", "saju/ten-gods.html"),
        ("blog/saju-basic-11.html", "saju/what-is-saju.html"), ("blog/saju-basic-12.html", "saju/what-is-saju.html"),
        ("blog/index.html", "index.html"), ("blog/category-daily.html", "index.html"), ("blog/category-weekly.html", "index.html"),
        ("blog/category-lotto.html", "lotto.html"), ("blog/category-zodiac.html", "zodiac.html"), ("blog/category-saju-basic.html", "saju-fortune.html"),
        ("wealth-index.html", "index.html"), ("my-fortune.html", "index.html"), ("daily/index.html", "index.html"),
    ].map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    v.extend(ZODIAC.iter().map(|z| (format!("blog/zodiac-{}-personality.html", z.slug), format!("zodiac/{}.html", z.slug))));
    v
}
