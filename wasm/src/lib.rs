//! 브라우저에서 사주와 띠를 계산하는 창구.
//! 숫자만 받아 결과 HTML을 메모리에 두고, `result_ptr`과 `result_len`으로 읽게 한다.
use std::cell::RefCell;
use unselab::{calendar::Date, saju::HOURS, saju_view::{birthday, reading, Input}};

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    static DATA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// kind: 0 = 사주 풀이, 1 = 띠 찾기. hour가 0~12가 아니면 시간을 모르는 것으로 본다.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn run(kind: i32, y: i32, m: i32, d: i32, lunar: i32, leap: i32, hour: i32, male: i32, ty: i32, tm: i32, td: i32) {
    let input = Input {
        y: y as i64, m: m as i64, d: d as i64,
        lunar: lunar != 0, leap: leap != 0,
        hour: usize::try_from(hour).ok().filter(|h| *h < HOURS.len()),
        male: male != 0,
        today: Date { y: ty as i64, m: tm as i64, d: td as i64 },
    };
    let page = if kind == 0 { reading(&input) } else { birthday(&input) };
    OUT.with(|o| *o.borrow_mut() = page.into_string());
}

/// 지난 당첨번호를 담을 자리. 브라우저가 여기에 파일 내용을 옮겨 적는다.
#[no_mangle]
pub extern "C" fn data_ptr(len: usize) -> *mut u8 {
    DATA.with(|d| { *d.borrow_mut() = vec![0; len]; d.borrow_mut().as_mut_ptr() })
}

/// 고른 번호를 지난 회차와 맞춰 본다. `data_ptr`로 자료를 먼저 넣어야 한다.
#[no_mangle]
pub extern "C" fn check(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) {
    let page = DATA.with(|t| unselab::check::view(&String::from_utf8_lossy(&t.borrow()), [a, b, c, d, e, f]));
    OUT.with(|o| *o.borrow_mut() = page.into_string());
}

fn text(f: impl FnOnce(&str) -> String) {
    let page = DATA.with(|t| f(&String::from_utf8_lossy(&t.borrow())));
    OUT.with(|o| *o.borrow_mut() = page);
}

/// 지역별 명당. gu가 음수면 시도 전체. 자료의 첫 줄에 화면에 보일 지역 이름을 넣는다.
#[no_mangle]
pub extern "C" fn shops_area(sido: usize, gu: i32) {
    text(|t| { let (title, data) = t.split_once('\n').unwrap_or(("", t)); unselab::shops::area(data, title, sido, usize::try_from(gu).ok()).into_string() });
}

/// 내 주변 명당
#[no_mangle]
pub extern "C" fn shops_near(lat: f64, lng: f64) { text(|t| unselab::shops::near(t, (lat, lng)).into_string()); }

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }

#[no_mangle]
pub extern "C" fn result_len() -> usize { OUT.with(|o| o.borrow().len()) }
