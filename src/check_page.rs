//! 내 번호가 지난 회차에서 몇 등이었는지 찾아보는 페이지
use crate::lotto;
use crate::pages::{layout, Ctx, Head};
use crate::zodiac::ZODIAC;
use maud::{html, Markup};

pub const PATH: &str = "lotto-check.html";
/// 이 날짜부터 공개한다. `None`이면 `--all`로 만들 때만 나온다.
pub const OPEN: Option<&str> = Some("2026-12-23");

fn dashed(n: &[u32]) -> String { n.iter().map(u32::to_string).collect::<Vec<_>>().join("-") }
pub fn link(n: &[u32]) -> String { format!("{PATH}#n={}", dashed(n)) }

pub fn page(ctx: &Ctx) -> Markup {
    let sat = ctx.saturday();
    let last = ctx.draws.last().map_or(1255, |d| d.no);
    let title = "로또 번호 당첨 이력 조회: 내 번호는 몇 등이었을까? | 운세연구소";
    let desc = format!("로또 번호 여섯 개를 고르면 1회부터 {last}회까지 몇 등에 몇 번 당첨됐을지 바로 찾아 드려요. 번호에 담긴 오행도 함께 볼 수 있어요.");
    layout(ctx, Head { path: PATH, title, description: &desc, active: PATH }, html! {
        section.hero.checker {
            div.ask {
                h1 { span { "내 로또 번호," } " " span { "몇 등이었을까?" } }
                p { "번호 여섯 개를 고르면 1회부터 " (last) "회까지 모두 맞춰 봐요." }
                label for="fill" { "이번 주 띠별 번호로 채우기" }
                select #fill autocomplete="off" {
                    option value="" { "띠를 고르세요" }
                    @for (i, z) in ZODIAC.iter().enumerate() { option value=(dashed(&lotto::picks(sat, i).iter().map(|p| p.number).collect::<Vec<_>>())) { (z.name) "띠 번호" } }
                }
            }
            div.pad45 {
                p #count role="status" { "6개를 더 골라 주세요." }
                div.pick45 role="group" aria-label="1부터 45까지 번호" { @for n in 1..=45u32 { button type="button" value=(n) class={ "c" ((n - 1) / 10) } aria-pressed="false" { (n) } } }
                div.tools {
                    button #random type="button" { "무작위로 고르기" }
                    button #clear type="button" { "모두 지우기" }
                }
                button #go type="button" disabled { "역대 당첨 확인하기" }
                noscript { p { "이 기능은 자바스크립트를 켜야 쓸 수 있어요." } }
            }
        }
        div.result #result tabindex="-1" {}
        article.prose {
            h2 { "등수는 이렇게 정해져요" }
            div.wide { table {
                thead { tr { th { "등수" } th { "맞은 번호" } th { "한 게임이 당첨될 확률" } } }
                tbody {
                    tr { td { "1등" } td { "6개" } td { "8,145,060분의 1" } }
                    tr { td { "2등" } td { "5개와 보너스" } td { "1,357,510분의 1" } }
                    tr { td { "3등" } td { "5개" } td { "35,724분의 1" } }
                    tr { td { "4등" } td { "4개" } td { "733분의 1" } }
                    tr { td { "5등" } td { "3개" } td { "45분의 1" } }
                }
            } }
            h2 { "지난 성적이 좋으면 앞으로도 좋을까요?" }
            p { "그렇지 않아요. 추첨은 매번 새로 하기 때문에 지난 당첨 이력은 다음 추첨에 영향을 주지 않아요. 어떤 번호든 1등이 될 확률은 같아요." }
            @if ctx.lab { p { "열두 띠 번호를 지난 회차에 모두 맞춰 본 결과는 " a href=(crate::lab::PATH) { "띠별 번호로 1회부터 샀다면" } "에 정리했어요." } }
            p.small { "당첨번호와 당첨금은 동행복권이 발표한 결과예요. 고른 번호는 이 기기 안에서만 계산하고 어디에도 보내지 않아요. 만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
        }
    })
}
