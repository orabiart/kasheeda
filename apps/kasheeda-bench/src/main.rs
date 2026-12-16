//! KASHEEDA: phase-0 measurements.
//!
//! Opens, edits, exports and remembers: the numbers a performance plan is built on. Every line is a
//! measurement of the engine as it stands, or `ERR` with the engine's own message, so a wrong guess
//! about a command's parameters shows up in the log instead of passing silently.
//!
//! Run it with `cargo run --release -p kasheeda-bench`. It writes its documents under the temporary
//! folder and prints one line per step, then the peak resident memory.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use vectorcraft_engine::Session;

/// A step's time, printed as one aligned line.
fn row(name: &str, took: Duration, extra: &str) {
    println!("{name:<46}{:>10.2} ms   {extra}", took.as_secs_f64() * 1000.0);
}

/// A step the engine refused: its own message, so the run says what to fix.
fn fail(name: &str, why: impl std::fmt::Display) {
    println!("{name:<46}{:>10}      ERR: {why}", "");
}

/// The peak resident set of this process in megabytes (`VmHWM`), 0 where the system does not say.
fn peak_rss_mb() -> f64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else { return 0.0 };
    status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|kb| kb.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

/// A path of `anchors` anchors along a zigzag, as `path.create`'s `d` string takes it.
fn zigzag(anchors: usize) -> String {
    let mut d = String::with_capacity(anchors * 18);
    for i in 0..anchors {
        let x = 40.0 + (i % 100) as f64 * 9.0;
        let y = 40.0 + (i / 100) as f64 * 12.0;
        d.push_str(&format!("{}{x} {y}", if i == 0 { "M" } else { " L" }));
    }
    d
}

/// `bytes` in base64, for the command that opens a document from its own bytes.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(TABLE[(n >> (18 - 6 * i) & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn main() {
    let dir = std::env::temp_dir().join("kasheeda-bench");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("no bench folder: {e}");
        return;
    }
    println!("== kasheeda bench: {}", dir.display());

    // The engine alone: a session and its first document.
    let start = Instant::now();
    let mut s = Session::new();
    let new = s.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 }));
    match &new {
        Ok(_) => row("session + new document", start.elapsed(), ""),
        Err(e) => fail("session + new document", e),
    }

    // A large document: 10 000 rectangles, the build every later step reads.
    const OBJECTS: usize = 10_000;
    let start = Instant::now();
    let mut made = 0usize;
    for i in 0..OBJECTS {
        let x = 20.0 + (i % 100) as f64 * 9.0;
        let y = 20.0 + (i / 100) as f64 * 7.0;
        if s.execute("shape.rectangle", &json!({ "x": x, "y": y, "width": 8.0, "height": 6.0 })).is_ok() {
            made += 1;
        }
    }
    let build = start.elapsed();
    row("create 10 000 objects", build, &format!("{:.0} objects/s, {made} made", made as f64 / build.as_secs_f64()));

    // Saving and exporting the same document.
    for (name, file) in [("save .ka (10k objects)", "bench.ka"), ("export .svg (10k objects)", "bench.svg"), ("export .pdf (10k objects)", "bench.pdf")] {
        let path = dir.join(file);
        let start = Instant::now();
        match s.execute("document.save", &json!({ "path": path.to_string_lossy() })) {
            Ok(_) => {
                let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                row(name, start.elapsed(), &format!("{:.1} MB on disk", bytes as f64 / 1_048_576.0));
            }
            Err(e) => fail(name, e),
        }
    }

    // Opening that document again, in a session of its own: by path, else from its bytes.
    let ka = dir.join("bench.ka");
    let mut fresh = Session::new();
    let start = Instant::now();
    let by_path = fresh.execute("document.open", &json!({ "path": ka.to_string_lossy() }));
    match by_path {
        Ok(_) => row("open .ka (10k objects)", start.elapsed(), &format!("peak RSS {:.0} MB", peak_rss_mb())),
        Err(e) => {
            let bytes = std::fs::read(&ka).unwrap_or_default();
            let mut again = Session::new();
            let start = Instant::now();
            match again.execute("document.open", &json!({ "name": "bench.ka", "dataBase64": base64(&bytes) })) {
                Ok(_) => row("open .ka (bytes, 10k objects)", start.elapsed(), &format!("peak RSS {:.0} MB", peak_rss_mb())),
                Err(e2) => {
                    fail("open .ka by path", e);
                    fail("open .ka from bytes", e2);
                }
            }
        }
    }

    // One long path: 10 000 anchors, then the two edits a person makes most.
    let start = Instant::now();
    let long = s.execute("path.create", &json!({ "d": zigzag(10_000) }));
    let id = match &long {
        Ok(v) => v["id"].as_u64(),
        Err(e) => {
            fail("path.create (10 000 anchors)", e);
            None
        }
    };
    if let Some(id) = id {
        row("path.create (10 000 anchors)", start.elapsed(), "");

        let start = Instant::now();
        let mut inserted = 0;
        for i in 0..100 {
            let params = json!({ "id": id, "subpath": 0, "segment": (i * 3) % 5000, "t": 0.5 });
            if s.execute("path.insertAnchor", &params).is_ok() {
                inserted += 1;
            }
        }
        row("path.insertAnchor ×100", start.elapsed(), &format!("{inserted} inserted"));

        let start = Instant::now();
        let mut moved = 0;
        for i in 0..1000 {
            let x = 50.0 + (i % 40) as f64;
            let y = 60.0 + (i % 30) as f64;
            if s.execute("path.moveAnchor", &json!({ "id": id, "subpath": 0, "anchor": 5, "x": x, "y": y })).is_ok() {
                moved += 1;
            }
        }
        let drag = start.elapsed();
        row("path.moveAnchor ×1000", drag, &format!("{moved} moved, {:.3} ms each", drag.as_secs_f64() * 1000.0 / 1000.0));
    }

    println!("== peak RSS: {:.0} MB", peak_rss_mb());
}
