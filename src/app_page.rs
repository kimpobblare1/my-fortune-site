//! 앱인토스 미니앱 '띠별 로또번호 추천' 안내 글
use crate::pages::{layout, Ctx, Head, ZODIAC_ART};
use crate::zodiac::ZODIAC;
use maud::{html, Markup, PreEscaped};

pub const PATH: &str = "lotto-app.html";
pub const DATE: &str = "2026-12-26";
/// static/assets/app-qr.svg와 app-qr-small.svg에도 같은 주소가 들어 있다. 바꿀 때는 QR도 다시 만든다.
const APP: &str = "https://tossminiapp.com/d/unselab-lucky/launch?referrer=appsintoss.common_module_share";

/// 첫 화면 가로 배너. QR이 필요한 PC에서는 옆에 QR을 붙이고 안내 글로, 휴대폰에서는 앱으로 바로 보낸다.
pub fn banner() -> Markup {
    let alt = "띠별 로또번호 추천, 만약 이 번호로 계속 찍었다면? 토스에서 확인하기";
    html! { aside.app-banner aria-label="앱인토스 띠별 로또번호 추천" {
        div.on-pc { a href=(PATH) { img src="assets/app-banner-pc.png" width="1200" height="200" loading="lazy" alt=(alt); }
            div.scan { img src="assets/app-qr-small.svg" width="150" height="150" loading="lazy" alt="앱인토스 띠별 로또번호 추천을 여는 QR 코드"; p { "카메라로 비춰 보세요" } }
        }
        a.on-phone href=(APP) target="_blank" rel="noopener" { picture {
            source media="(min-width:641px)" srcset="assets/app-banner-pc.png" width="1200" height="200";
            img src="assets/app-banner-mobile.png" width="640" height="200" loading="lazy" alt=(alt);
        } }
    } }
}

pub fn page(ctx: &Ctx) -> Markup {
    let title = "띠별 로또번호 추천, 앱인토스에서 쉽게 확인하세요 | 운세연구소";
    let desc = "띠별 로또 번호를 앱인토스에서도 볼 수 있어요. 토스 앱에서 ‘띠별 로또번호 추천’을 열고 내 띠를 고르면 이번 주 번호가 바로 나와요.";
    layout(ctx, Head { path: PATH, title, description: desc, active: "lotto.html" }, html! {
        section.hero.app {
            div.ask {
                h1 { span { "띠별 로또 번호," } " " span { "앱인토스에서 쉽게" } }
                p { "토스 앱에서 ‘띠별 로또번호 추천’을 열면 이번 주 번호를 바로 확인할 수 있어요." }
                p { a.go href=(APP) target="_blank" rel="noopener" { "앱인토스에서 열기" } }
            }
            div.qr {
                img src="assets/app-qr.svg" width="240" height="240" alt="앱인토스 띠별 로또번호 추천을 여는 QR 코드";
                p { "휴대폰 카메라로 비춰 보세요" }
            }
        }
        article.prose {
            h2 { "내 띠만 고르면 돼요" }
            p { "앱인토스는 토스 앱 안에서 바로 쓰는 서비스예요. 따로 설치하지 않아도 토스 앱이 있으면 열 수 있어요." }
            ul.zodiacs aria-label="열두 띠" { @for (i, z) in ZODIAC.iter().enumerate() { li { (PreEscaped(ZODIAC_ART[i])) b { (z.name) } } } }
            p { "열두 띠 가운데 내 띠를 고르면 번호 여섯 개가 나와요. 매주 토요일 추첨 전에 가볍게 확인해 보세요." }
            p { "번호를 고른 이유가 궁금하면 " a href="lotto.html" { "이번 주 띠별 로또 번호" } "에서 자세히 볼 수 있어요." }
            p.small { "재미로 보는 번호예요. 어떤 번호든 당첨 확률은 같아요. 만 19세 미만은 복권을 살 수 없어요. 복권이 부담이 된다면 도박문제 상담전화 1336에서 도움을 받을 수 있어요." }
        }
    })
}
