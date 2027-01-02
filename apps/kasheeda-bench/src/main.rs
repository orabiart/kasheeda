//! KASHEEDA: phase-0 measurements.
//!
//! Opens, edits, exports and remembers: the numbers a performance plan is built on. Every line is a
//! measurement of the engine as it stands, or `ERR` with the engine's own message, so a wrong guess
//! about a command's parameters shows up in the log instead of passing silently.
//!
//! Run it with `cargo run --release -p kasheeda-bench`. It measures three times and prints the mean,
//! because the same step on two runners of one kind differs by more than half.
//!
//! It writes its documents under the temporary folder.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use vectorcraft_engine::Session;

/// How many times every step is measured: the mean is what a plan is built on.
const RUNS: usize = 3;

/// One measured step: what it was, how long it took, and what it found.
struct Step {
    name: &'static str,
    took: Option<Duration>,
    note: String,
}

impl Step {
    fn done(name: &'static str, took: Duration, note: String) -> Self {
        Self { name, took: Some(took), note }
    }

    fn failed(name: &'static str, why: impl std::fmt::Display) -> Self {
        Self { name, took: None, note: format!("ERR: {why}") }
    }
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

/// One pass over every step.
fn run_once(dir: &std::path::Path) -> Vec<Step> {
    let mut steps = Vec::new();

    // The engine alone: a session and its first document.
    let start = Instant::now();
    let mut s = Session::new();
    match s.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 })) {
        Ok(_) => steps.push(Step::done("session + new document", start.elapsed(), String::new())),
        Err(e) => steps.push(Step::failed("session + new document", e)),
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
    steps.push(Step::done("create 10 000 objects", build, format!("{:.0} objects/s, {made} made", made as f64 / build.as_secs_f64())));

    // KASHEEDA: is the per-call cost constant, or does it grow with the document? Three sizes in
    // fresh sessions answer that with numbers: a flat ms/call is the command layer's own price, a
    // rising one is the document being read or copied on every call.
    for n in [100usize, 1_000, 10_000] {
        let mut fresh = Session::new();
        let _ = fresh.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 }));
        let start = Instant::now();
        let mut made = 0usize;
        for i in 0..n {
            let x = 20.0 + (i % 100) as f64 * 9.0;
            let y = 20.0 + (i / 100) as f64 * 7.0;
            if fresh.execute("shape.rectangle", &json!({ "x": x, "y": y, "width": 8.0, "height": 6.0 })).is_ok() {
                made += 1;
            }
        }
        let took = start.elapsed();
        let per = took.as_secs_f64() * 1000.0 / n as f64;
        steps.push(Step::done(
            match n {
                100 => "per call at 100 objects",
                1_000 => "per call at 1 000 objects",
                _ => "per call at 10 000 objects",
            },
            took,
            format!("{per:.3} ms per call, {made} made"),
        ));
    }

    // KASHEEDA: where that time goes. A fresh document, so the build above is not measured twice:
    // first the params the caller builds, then the same call with one param object reused. What is
    // left between the two totals is the command layer and the work itself.
    {
        let mut fresh = Session::new();
        let _ = fresh.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 }));
        let start = Instant::now();
        for i in 0..OBJECTS {
            let x = 20.0 + (i % 100) as f64 * 9.0;
            let y = 20.0 + (i / 100) as f64 * 7.0;
            std::hint::black_box(json!({ "x": x, "y": y, "width": 8.0, "height": 6.0 }));
        }
        steps.push(Step::done("  params alone (10 000)", start.elapsed(), String::new()));
        let params = json!({ "x": 20.0, "y": 20.0, "width": 8.0, "height": 6.0 });
        let start = Instant::now();
        let mut made = 0usize;
        for _ in 0..OBJECTS {
            if fresh.execute("shape.rectangle", &params).is_ok() {
                made += 1;
            }
        }
        steps.push(Step::done("  the call, params reused (10 000)", start.elapsed(), format!("{made} made")));

        // The same 10 000 objects from one command: a per-call cost, not a per-object one.
        let mut grid = Session::new();
        let _ = grid.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 }));
        let start = Instant::now();
        match grid.execute("shape.rectangularGrid", &json!({ "x": 20.0, "y": 20.0, "width": 900.0, "height": 700.0, "rows": 100, "columns": 100, "fill": true })) {
            Ok(_) => steps.push(Step::done("  the same 10 000 in one grid command", start.elapsed(), String::new())),
            Err(e) => steps.push(Step::failed("  the same 10 000 in one grid command", e)),
        }
        // A command that changes nothing: the floor a call costs before any work.
        let start = Instant::now();
        for _ in 0..OBJECTS {
            let _ = grid.execute("document.info", &json!({}));
        }
        steps.push(Step::done("  10 000 calls that only read", start.elapsed(), String::new()));
    }

    // KASHEEDA: does a command's cost grow with the document? `object.move` on two hundred
    // selected objects, sixty times, at three document sizes. A flat number is a command layer
    // whose price does not care how much is around it; a rising one is the document being read,
    // copied or re-drawn on every call, which is what a differential edit would avoid. This is the
    // number that decides whether differential execution is needed or a luxury.
    for n in [1_000usize, 5_000, 10_000] {
        let mut fresh = Session::new();
        let _ = fresh.execute("file.new", &json!({ "width": 1000.0, "height": 800.0 }));
        let mut ids = Vec::new();
        for i in 0..n {
            let x = 20.0 + (i % 100) as f64 * 9.0;
            let y = 20.0 + (i / 100) as f64 * 7.0;
            if let Ok(made) = fresh.execute("shape.rectangle", &json!({ "x": x, "y": y, "width": 8.0, "height": 6.0 })) {
                if i < 200 {
                    ids.push(made["id"].clone());
                }
            }
        }
        let _ = fresh.execute("select.set", &json!({ "ids": ids }));
        let mut times = Vec::new();
        let mut moved = 0usize;
        for _ in 0..60 {
            let start = Instant::now();
            if fresh.execute("object.move", &json!({ "dx": 0.5, "dy": 0.5 })).is_ok() {
                moved += 1;
            }
            times.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(|a, b| a.partial_cmp(b).expect("a real duration"));
        let p50 = times[times.len() / 2];
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        steps.push(Step::done(
            match n {
                1_000 => "object.move a move, 200 selected, 1 000 paths",
                5_000 => "object.move a move, 200 selected, 5 000 paths",
                _ => "object.move a move, 200 selected, 10 000 paths",
            },
            Duration::from_secs_f64(mean / 1000.0),
            format!("p50 {p50:.2} ms, {moved} moved"),
        ));
    }

    // Saving and exporting the same document.
    for (name, file) in
        [("save .ka (10k objects)", "bench.ka"), ("export .svg (10k objects)", "bench.svg"), ("export .pdf (10k objects)", "bench.pdf")]
    {
        let path = dir.join(file);
        let start = Instant::now();
        match s.execute("document.save", &json!({ "path": path.to_string_lossy() })) {
            Ok(_) => {
                let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                steps.push(Step::done(name, start.elapsed(), format!("{:.1} MB on disk", bytes as f64 / 1_048_576.0)));
            }
            Err(e) => steps.push(Step::failed(name, e)),
        }
    }

    // Opening that document again, in a session of its own: by path, else from its bytes.
    let ka = dir.join("bench.ka");
    let mut fresh = Session::new();
    let start = Instant::now();
    match fresh.execute("document.open", &json!({ "path": ka.to_string_lossy() })) {
        Ok(_) => steps.push(Step::done("open .ka (10k objects)", start.elapsed(), format!("peak RSS {:.0} MB", peak_rss_mb()))),
        Err(e) => {
            let bytes = std::fs::read(&ka).unwrap_or_default();
            let mut again = Session::new();
            let start = Instant::now();
            match again.execute("document.open", &json!({ "name": "bench.ka", "dataBase64": base64(&bytes) })) {
                Ok(_) => steps.push(Step::done("open .ka (bytes, 10k objects)", start.elapsed(), format!("peak RSS {:.0} MB", peak_rss_mb()))),
                Err(e2) => {
                    steps.push(Step::failed("open .ka by path", e));
                    steps.push(Step::failed("open .ka from bytes", e2));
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
            steps.push(Step::failed("path.create (10 000 anchors)", e));
            None
        }
    };
    if let Some(id) = id {
        steps.push(Step::done("path.create (10 000 anchors)", start.elapsed(), String::new()));

        let start = Instant::now();
        let mut inserted = 0;
        for i in 0..100 {
            let params = json!({ "id": id, "subpath": 0, "segment": (i * 3) % 5000, "t": 0.5 });
            if s.execute("path.insertAnchor", &params).is_ok() {
                inserted += 1;
            }
        }
        steps.push(Step::done("path.insertAnchor ×100", start.elapsed(), format!("{inserted} inserted")));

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
        steps.push(Step::done("path.moveAnchor ×1000", drag, format!("{moved} moved, {:.3} ms each", drag.as_secs_f64() * 1000.0 / 1000.0)));
    }

    steps
}

fn main() {
    let dir = std::env::temp_dir().join("kasheeda-bench");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("no bench folder: {e}");
        return;
    }
    println!("== kasheeda bench: {} — {RUNS} runs, then the mean", dir.display());

    // KASHEEDA: the font catalog a launch pays for — the bundled faces registered, then the
    // installed ones cataloged. Measured once, here: the database is process-wide, so a second
    // pass would time a scan that has already happened.
    println!("-- startup: fonts");
    let start = Instant::now();
    let fonts = vectorcraft_text::FontDb::global();
    let bundled = fonts.families().len();
    let t_bundled = start.elapsed();
    let start = Instant::now();
    let installed = fonts.load_system_fonts();
    let t_scan = start.elapsed();
    println!("{:<46}{:>10.2} ms   {bundled} bundled families", "fonts: bundled catalog", t_bundled.as_secs_f64() * 1000.0);
    println!("{:<46}{:>10.2} ms   {installed} installed faces", "fonts: system scan", t_scan.as_secs_f64() * 1000.0);

    let mut passes: Vec<Vec<Step>> = Vec::new();
    for run in 1..=RUNS {
        println!("-- run {run}");
        let steps = run_once(&dir);
        for step in &steps {
            match step.took {
                Some(took) => println!("{:<46}{:>10.2} ms   {}", step.name, took.as_secs_f64() * 1000.0, step.note),
                None => println!("{:<46}{:>10}      {}", step.name, "", step.note),
            }
        }
        passes.push(steps);
    }

    println!("-- mean of {RUNS} runs");
    let first = &passes[0];
    for (i, step) in first.iter().enumerate() {
        let times: Vec<f64> = passes.iter().filter_map(|p| p[i].took).map(|d| d.as_secs_f64() * 1000.0).collect();
        if times.is_empty() {
            println!("{:<46}{:>10}      {}", step.name, "", step.note);
            continue;
        }
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        let low = times.iter().cloned().fold(f64::INFINITY, f64::min);
        let high = times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        println!("{:<46}{mean:>10.2} ms   min {low:.2}, max {high:.2}, {}", step.name, step.note);
    }
    println!("== peak RSS: {:.0} MB", peak_rss_mb());
}
