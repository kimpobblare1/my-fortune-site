//! 역대 로또 당첨번호와 띠별 번호의 적중 개수를 보는 페이지
use crate::pages::{layout, Ctx, Head};
use maud::{html, Markup};
use unselab::{check::row, rounds};

pub const PATH: &str = "lotto-results.html";
const FIRST: usize = 10;

pub fn page(ctx: &Ctx, table: &str) -> Markup {
    let last = table.lines().filter_map(row).map(|r| r.no).max().unwrap_or(1);
    let title = format!("역대 로또 당첨번호 조회: 1회부터 {last}회까지 | 운세연구소");
    let desc = format!("로또 {last}회 당첨번호와 1회부터의 역대 당첨번호, 등수별 당첨금을 볼 수 있어요. 회차마다 띠별 로또 번호가 몇 개 맞았는지도 알려 드려요.");
    layout(ctx, Head { path: PATH, title: &title, description: &desc, active: PATH }, html! {
        section.hero.checker {
            div.ask {
                h1 { span { "역대 로또" } " " span { "당첨번호" } }
                p { "1회부터 " (last) "회까지 당첨번호와, 띠별 번호가 몇 개 맞았는지 볼 수 있어요." }
            }
            form.pad45.find #find {
                label for="no" { "보고 싶은 회차" }
                div { input #no type="text" inputmode="numeric" maxlength="5" autocomplete="off" placeholder=" " aria-describedby="hint"; button type="submit" { "결과 보기" } }
                p.small #hint { "1부터 " (last) "까지 적어 주세요. 예) 1000" }
                noscript { p { "회차를 찾으려면 자바스크립트를 켜 주세요. 최근 결과는 아래에서 볼 수 있어요." } }
            }
        }
        section.past.round {
            div #round tabindex="-1" data-last=(last) { (rounds::find(table, last)) }
            div.tools hidden { button #older type="button" { "이전 회차" } button #newer type="button" { "다음 회차" } }
        }
        section.past { h2 { "회차별 당첨번호" }
            ol.record.rounds #list { (rounds::before(table, last + 1, FIRST)) }
            div.tools hidden { button #more type="button" data-before=(last + 1 - FIRST) { "더 보기" } }
        }
        article.prose { p.small { "당첨번호와 당첨금은 동행복권이 발표한 결과이고, 세금을 떼기 전 금액이에요. 당첨금을 찾기 전에는 동행복권에서 한 번 더 확인하세요. 띠별 번호는 재미로 보는 번호라 당첨 확률을 높여 주지 않아요. 만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." } }
    })
}
