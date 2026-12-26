//! KASHEEDA: startup timings for the phase-0 measurements.
//!
//! Silent unless `KASHEEDA_STARTUP_TIMING` is set: then the process says when it reached main and
//! when the first frame was drawn, on stderr, so a runner can time a launch without a profiler.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// The moment this process reached `main`.
static START: OnceLock<Instant> = OnceLock::new();
/// The first frame has been reported.
static FIRST_FRAME: AtomicBool = AtomicBool::new(false);

/// Whether the timings are asked for.
fn on() -> bool {
    std::env::var_os("KASHEEDA_STARTUP_TIMING").is_some()
}

/// Record the process's start; the first call wins, and every later one reads it.
pub fn start() -> Instant {
    *START.get_or_init(Instant::now)
}

/// Say how long the process took to reach `main`.
pub fn reached_main() {
    if on() {
        eprintln!("[startup] main={:.1} ms", start().elapsed().as_secs_f64() * 1000.0);
    }
}

/// Say how long the process took to draw its first frame: the end of a launch.
pub fn first_frame() {
    if on() && !FIRST_FRAME.swap(true, Ordering::Relaxed) {
        eprintln!("[startup] first_frame={:.1} ms", start().elapsed().as_secs_f64() * 1000.0);
    }
}
