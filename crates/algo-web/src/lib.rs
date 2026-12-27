//! The algorithms for the web page. A call and its answer are JSON; pictures of fractals are handed over as bytes.
//!
//! The page writes a call into the buffer of [`algo_request`], runs [`algo_call`] and reads [`algo_answer`]. What
//! lives longer than a call (films, structures, games) stays here and is known by a number until it is closed.

mod films;
mod games;
mod pages;
mod session;

pub use session::Session;

use std::cell::RefCell;

#[derive(Default)]
struct Bridge {
    request: Vec<u8>,
    answer: Vec<u8>,
    session: Session,
}

thread_local! {
    static BRIDGE: RefCell<Bridge> = RefCell::default();
}

/// Where a call of this length goes.
#[unsafe(no_mangle)]
pub extern "C" fn algo_request(length: usize) -> *mut u8 {
    BRIDGE.with_borrow_mut(|b| {
        b.request.clear();
        b.request.resize(length, 0);
        b.request.as_mut_ptr()
    })
}

/// Runs the call and returns the length of the answer.
#[unsafe(no_mangle)]
pub extern "C" fn algo_call() -> usize {
    BRIDGE.with_borrow_mut(|b| {
        b.answer = b.session.answer(&b.request);
        b.answer.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn algo_answer() -> *const u8 {
    BRIDGE.with_borrow(|b| b.answer.as_ptr())
}

/// Red, green, blue and alpha of the last fractal.
#[unsafe(no_mangle)]
pub extern "C" fn algo_pixels() -> *const u8 {
    BRIDGE.with_borrow(|b| b.session.pixels().as_ptr())
}
