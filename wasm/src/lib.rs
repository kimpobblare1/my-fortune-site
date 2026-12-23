//! 브라우저에서 사주와 띠를 계산하는 창구.
//! 숫자만 받아 결과 HTML을 메모리에 두고, `result_ptr`과 `result_len`으로 읽게 한다.
use std::cell::RefCell;
use unselab::{calendar::Date, saju::HOURS, saju_view::{birthday, reading, Input}};

thread_local!(static OUT: RefCell<String> = const { RefCell::new(String::new()) });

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

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }

#[no_mangle]
pub extern "C" fn result_len() -> usize { OUT.with(|o| o.borrow().len()) }
