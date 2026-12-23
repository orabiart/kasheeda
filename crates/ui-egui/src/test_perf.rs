//! What the interface's parts cost a frame, in unit tests only.
//!
//! The app's own readouts (`Perf`) are constants in unit tests, so a harness that measures frames
//! cannot read them: it reads these instead. Every panel's body is timed here, by panel id, so a
//! frame's milliseconds can be named rather than guessed at.

use std::cell::RefCell;

thread_local! {
    /// Each panel's running total this thread: its id, the milliseconds spent in it, the frames.
    static PANELS: RefCell<Vec<(String, f64, u32)>> = const { RefCell::new(Vec::new()) };
}

/// Adds `ms` spent in the body of panel `id`.
pub(crate) fn panel_ms(id: &str, ms: f64) {
    PANELS.with_borrow_mut(|v| match v.iter_mut().find(|(name, _, _)| name == id) {
        Some((_, total, frames)) => {
            *total += ms;
            *frames += 1;
        }
        None => v.push((id.to_string(), ms, 1)),
    });
}

/// Every panel's total since the last call: its id, milliseconds and frames, the dearest first.
pub(crate) fn take_panels() -> Vec<(String, f64, u32)> {
    let mut panels: Vec<(String, f64, u32)> = PANELS.with_borrow_mut(std::mem::take);
    panels.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    panels
}
