//! Joined Arabic words from the Qalam glyph data (private data, never published).
//!
//! The joining logic is ported from the Qalam-Portable app (forms n/i/m/f, per-letter family
//! fallback, lam-alef ligature). Unlike Qalam's single fixed overlap, each glyph form carries its
//! measured entry and exit points on the baseline band, so every pair of letters meets exactly.

use kurbo::{Affine, BezPath, ParamCurve, PathSeg, Point};
use serde_json::Value;
use std::sync::OnceLock;

const DATA: &str = include_str!("../data/qalam_glyphs.js");
/// Extra overlap (in glyph units) where two joined letters meet.
const DEFAULT_OVERLAP: f64 = 1.5;
/// Per-pair overlap overrides `(previous letter, next letter, overlap)`; empty until needed.
const PAIR_OVERLAPS: &[(char, char, f64)] = &[];
const NON_JOINING: &str = "ادذرزوأإآؤةى";
const HAMZA_ALEF: &str = "اأإآ";

/// One letter form from the data, as filled outlines with measured join points.
#[derive(Clone, Debug)]
pub struct QalamGlyph {
    pub paths: Vec<BezPath>,
    pub width: f64,
    pub top: f64,
    pub bottom: f64,
    /// Right-most ink on the baseline band (where the previous letter joins in).
    pub entry: f64,
    /// Left-most ink on the baseline band (where the next letter joins on).
    pub exit: f64,
}

/// A glyph placed in a word. `x` is the glyph origin, measured from the left edge of the word.
#[derive(Clone, Debug)]
pub struct PlacedGlyph {
    pub ch: char,
    pub key: char,
    pub x: f64,
    pub glyph: QalamGlyph,
}

/// Extra length at one join: `after` is the index of the letter the kashida follows (0 puts it
/// between the first and second letters), and `length` is in the letterforms' own units, where the
/// word is about 50 units to the em. Only a join the two letters really make takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kashida {
    pub after: usize,
    pub length: f64,
}

/// How far either side of the baseline (y = 0) the join stub is looked for, in letterform units. A
/// letter's bowl can cross the same x well above the baseline; the kashida must not take its height.
const JOIN_BAND: f64 = 10.0;

/// The gap a space leaves, in letterform units: about a quarter of the em the letterforms are drawn
/// at, which is what a word space is in naskh. A space also ends the join, so the words around it
/// are drawn as words rather than run into one another.
const SPACE_ADVANCE: f64 = 12.5;

fn data() -> Option<&'static Value> {
    static CELL: OnceLock<Option<Value>> = OnceLock::new();
    CELL.get_or_init(|| {
        let json = DATA.trim().strip_prefix("const GL=")?.trim_end_matches(';');
        serde_json::from_str(json).ok()
    })
    .as_ref()
}

fn family(c: char) -> Option<char> {
    let f = match c {
        'ا' | 'أ' | 'إ' | 'آ' => 'ا',
        'ب' | 'ت' | 'ث' => 'ب',
        'ج' | 'ح' | 'خ' => 'ج',
        'د' | 'ذ' => 'د',
        'ر' | 'ز' => 'ر',
        'س' | 'ش' => 'س',
        'ص' | 'ض' => 'ص',
        'ط' | 'ظ' => 'ط',
        'ع' | 'غ' => 'ع',
        'ه' | 'ة' => 'ه',
        'و' | 'ؤ' => 'و',
        'ي' | 'ى' | 'ئ' => 'ي',
        'ف' | 'ق' | 'ك' | 'ل' | 'م' | 'ن' => c,
        _ => return None,
    };
    Some(f)
}

fn is_dual(token: &str) -> bool {
    token != "لا" && token.chars().next().is_some_and(|c| !NON_JOINING.contains(c))
}

/// Parse the M/L/C path strings used by the data.
fn parse_path(d: &str) -> BezPath {
    let mut path = BezPath::new();
    let mut nums: Vec<f64> = Vec::new();
    let mut cmd = ' ';
    let mut tok = String::new();
    let mut open = false;
    let mut chars = d.chars().peekable();
    let mut flush = |tok: &mut String, nums: &mut Vec<f64>| {
        if !tok.is_empty() {
            if let Ok(v) = tok.parse::<f64>() {
                nums.push(v);
            }
            tok.clear();
        }
    };
    let mut emit = |cmd: char, nums: &mut Vec<f64>, path: &mut BezPath, open: &mut bool| {
        let need = match cmd {
            'M' | 'L' => 2,
            'C' => 6,
            _ => return,
        };
        while nums.len() >= need {
            let v: Vec<f64> = nums.drain(..need).collect();
            match cmd {
                'M' => {
                    if *open {
                        path.close_path();
                    }
                    path.move_to(Point::new(v[0], v[1]));
                    *open = true;
                }
                'L' => path.line_to(Point::new(v[0], v[1])),
                _ => path.curve_to(Point::new(v[0], v[1]), Point::new(v[2], v[3]), Point::new(v[4], v[5])),
            }
        }
    };
    while let Some(c) = chars.next() {
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            flush(&mut tok, &mut nums);
            emit(cmd, &mut nums, &mut path, &mut open);
            cmd = c;
        } else if c.is_whitespace() || c == ',' {
            flush(&mut tok, &mut nums);
        } else if c == '-' && !tok.is_empty() && !tok.ends_with(['e', 'E']) {
            flush(&mut tok, &mut nums);
            tok.push(c);
        } else {
            tok.push(c);
        }
    }
    flush(&mut tok, &mut nums);
    emit(cmd, &mut nums, &mut path, &mut open);
    if open {
        path.close_path();
    }
    path
}

fn sample_band(paths: &[BezPath]) -> (f64, f64) {
    let (mut entry, mut exit) = (f64::MIN, f64::MAX);
    for p in paths {
        for seg in p.segments() {
            let steps = if matches!(seg, PathSeg::Line(_)) { 2 } else { 40 };
            for k in 0..=steps {
                let pt = seg.eval(f64::from(k) / f64::from(steps));
                if (-6.0..=1.5).contains(&pt.y) {
                    entry = entry.max(pt.x);
                    exit = exit.min(pt.x);
                }
            }
        }
    }
    (entry, exit)
}

fn load_form(style: &str, fam: &str, key: char) -> Option<QalamGlyph> {
    let f = data()?.get(style)?.get(fam)?.get(key.to_string())?;
    let paths: Vec<BezPath> = f.get("d")?.as_array()?.iter().filter_map(|d| d.as_str()).map(parse_path).collect();
    let width = f.get("w")?.as_f64()?;
    let (mut entry, mut exit) = sample_band(&paths);
    if entry == f64::MIN {
        entry = width;
    }
    if exit == f64::MAX {
        exit = 0.0;
    }
    Some(QalamGlyph { paths, width, top: f.get("t")?.as_f64()?, bottom: f.get("b")?.as_f64()?, entry, exit })
}

/// The form for a family, with Qalam's fallbacks (nun uses the ba shapes, then any other form).
pub fn pick_form(style: &str, fam: &str, key: char) -> Option<QalamGlyph> {
    if let Some(g) = load_form(style, fam, key) {
        return Some(g);
    }
    if fam == "ن" {
        if let Some(g) = load_form(style, "ب", key) {
            return Some(g);
        }
    }
    let order = match key {
        'm' => "mifn",
        'i' => "ifmn",
        'f' => "fnim",
        _ => "nifm",
    };
    order.chars().find_map(|q| load_form(style, fam, q))
}

/// The letters `word` is laid out as, in reading order: the characters, with a lam-alef joined into
/// one letter as the letterforms draw it and a space keeping a place of its own so the numbers
/// either side of it still count. The panel names the letters by these, so a letter's number means
/// the same thing to the person choosing one and to the layout.
pub fn word_letters(word: &str) -> Vec<String> {
    tokens(word)
}

/// Whether the letterforms have `form` of `letter` in `style`: what the panel offers, so it never
/// names a form the pen cannot draw.
pub fn has_form(style: &str, letter: &str, form: char) -> bool {
    let fam = if letter == "لا" { letter.to_owned() } else { letter.chars().next().and_then(family).map(String::from).unwrap_or_default() };
    load_form(style, &fam, form).is_some()
}

fn tokens(word: &str) -> Vec<String> {
    let chars: Vec<char> = word.chars().filter(|c| family(*c).is_some() || c.is_whitespace()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == 'ل' && chars.get(i + 1).is_some_and(|c| HAMZA_ALEF.contains(*c)) {
            out.push("لا".to_string());
            i += 2;
        } else {
            out.push(chars[i].to_string());
            i += 1;
        }
    }
    out
}

fn is_space(tok: &str) -> bool {
    tok.chars().all(char::is_whitespace)
}

fn pair_overlap(prev: &str, next: &str) -> f64 {
    let (a, b) = (prev.chars().next().unwrap_or(' '), next.chars().next().unwrap_or(' '));
    PAIR_OVERLAPS.iter().find(|(p, n, _)| *p == a && *n == b).map_or(DEFAULT_OVERLAP, |t| t.2)
}

/// Lay a word out on one baseline. Glyph `x` values are shifted so the word starts at 0.
pub fn layout_word(style: &str, word: &str) -> Vec<PlacedGlyph> {
    layout_word_kashidas(style, word, &[])
}

/// [`layout_word`], with the words' joins lengthened by `kashidas`: everything after a stretched
/// join moves along by that kashida's length, so the letters keep their own shapes and only the
/// connecting stroke between them grows (the outline itself comes from [`word_outlines_kashidas`]).
pub fn layout_word_kashidas(style: &str, word: &str, kashidas: &[Kashida]) -> Vec<PlacedGlyph> {
    layout_word_alternates(style, word, kashidas, &[])
}

/// [`layout_word`], with the letter at each `(index, form)` of `alternates` drawn in that form
/// (n isolated, i initial, m medial, f final) instead of the one its neighbours ask for: the choice
/// a calligrapher makes over a word, letter by letter.
pub fn layout_word_alternates(style: &str, word: &str, kashidas: &[Kashida], alternates: &[(usize, char)]) -> Vec<PlacedGlyph> {
    let toks = tokens(word);
    let asked = |i: usize| alternates.iter().find(|(at, _)| *at == i).map(|(_, form)| *form);
    // Which letters the word joins, and in which form each is drawn. A form the caller names is
    // taken as given, and the letters on both sides of it read it as what it is: a letter drawn
    // isolated or final does not reach the next one, so the next one starts a new join instead of
    // keeping the form the default layout would have given it.
    let mut forms: Vec<char> = Vec::with_capacity(toks.len());
    let mut joins_prev: Vec<bool> = Vec::with_capacity(toks.len());
    let mut joins_next: Vec<bool> = Vec::with_capacity(toks.len());
    let mut prev = false;
    for (i, tok) in toks.iter().enumerate() {
        let space = is_space(tok);
        let reaches = i + 1 < toks.len() && !is_space(&toks[i + 1]) && !matches!(asked(i + 1), Some('n') | Some('f'));
        let own = !space && match asked(i) {
            Some(form) => form == 'i' || form == 'm',
            None => is_dual(tok),
        };
        let next = reaches && own;
        let key = asked(i).unwrap_or(match (prev, next) {
            (true, true) => 'm',
            (true, false) => 'f',
            (false, true) => 'i',
            (false, false) => 'n',
        });
        forms.push(key);
        joins_prev.push(prev);
        joins_next.push(next);
        prev = next;
    }
    let mut cur = 0.0_f64;
    let mut out: Vec<PlacedGlyph> = Vec::new();
    for (i, tok) in toks.iter().enumerate() {
        if is_space(tok) {
            cur -= SPACE_ADVANCE;
            continue;
        }
        let joined_prev = joins_prev[i];
        let joined_next = joins_next[i];
        // A kashida sits between the letter at `after` and the one after it, and only where the two
        // letters join at all.
        if joined_prev {
            // The word runs right to left, so the letters after the join move left: the join is
            // between the letter's own left edge (`exit`) and the next letter's right edge (`entry`).
            cur -= kashidas.iter().filter(|k| k.after + 1 == i && k.length > 0.0).map(|k| k.length).sum::<f64>();
        }
        let key = forms[i];
        let fam = if tok == "لا" { tok.clone() } else { tok.chars().next().and_then(family).map(String::from).unwrap_or_default() };
        let Some(glyph) = pick_form(style, &fam, key) else { continue };
        let x = cur - if joined_prev { glyph.entry } else { glyph.width };
        let ov = toks.get(i + 1).map_or(DEFAULT_OVERLAP, |n| pair_overlap(tok, n));
        cur = x + if joined_next { glyph.exit + ov } else { -3.0 };
        out.push(PlacedGlyph { ch: tok.chars().next().unwrap_or(' '), key, x, glyph });
    }
    let min_x = out.iter().map(|p| p.x).fold(0.0_f64, f64::min);
    for p in &mut out {
        p.x -= min_x;
    }
    out
}

/// Every letter's dots: how many, and where they sit — `a` above the letter, `b` below it, `c` in
/// its belly. This table is the only thing that decides a word's dots: the letterforms carry dots of
/// their own for some letters, and those are dropped as the glyph is drawn ([`is_data_dot`]), so a
/// letter never gets two sets.
fn dot_spec(c: char) -> Option<(char, usize)> {
    let s = match c {
        'ب' => ('b', 1),
        'ت' | 'ق' | 'ة' => ('a', 2),
        'ث' | 'ش' => ('a', 3),
        'ن' | 'خ' | 'ذ' | 'ز' | 'ض' | 'ظ' | 'غ' | 'ف' | 'ح' => ('a', 1),
        'ي' => ('b', 2),
        'ج' => ('c', 1),
        _ => return None,
    };
    Some(s)
}

/// Whether a contour is one of the letterform data's own dots. A nuqta in the data is a small round
/// blob about six units across; the letters' bodies and their small details (a ك's mark, a ه's
/// counter) are wider or narrower than that.
fn is_data_dot(p: &BezPath) -> bool {
    use kurbo::Shape;
    let b = p.bounding_box();
    (5.8..=6.8).contains(&b.width()) && (5.8..=6.8).contains(&b.height())
}

/// Diamond dots like Qalam's (simple; the shapes are not a pen).
pub fn dots(p: &PlacedGlyph, r: f64) -> Vec<BezPath> {
    let Some((kind, n)) = dot_spec(p.ch) else { return Vec::new() };
    let g = &p.glyph;
    let (w, t, b) = (g.width, g.top, g.bottom);
    let edge = (p.key == 'n' || p.key == 'f') && (p.ch == 'ف' || p.ch == 'ق');
    let hx = if edge { 0.78 * w } else { 0.5 * w };
    let spread = |y: f64| -> Vec<(f64, f64)> {
        match n {
            1 => vec![(hx, y)],
            2 => vec![(hx - 1.3 * r, y), (hx + 1.3 * r, y)],
            _ => vec![(hx - 1.3 * r, y), (hx + 1.3 * r, y), (hx, y - 2.0 * r)],
        }
    };
    let pts = match kind {
        'a' => {
            let nun_low = p.ch == 'ن' && (p.key == 'n' || p.key == 'f');
            let y = if nun_low {
                t + 0.3 * (b - t)
            } else if p.ch == 'ظ' {
                t + 0.4 * (b - t)
            } else {
                t - 3.0 - r
            };
            spread(y)
        }
        'b' => spread(b + 3.0 + r),
        _ => vec![(hx, t + 0.58 * (b - t))],
    };
    pts.into_iter()
        .map(|(x, y)| {
            let (cx, cy) = (p.x + x, y);
            let mut d = BezPath::new();
            d.move_to(Point::new(cx, cy - r));
            d.line_to(Point::new(cx + r, cy));
            d.line_to(Point::new(cx, cy + r));
            d.line_to(Point::new(cx - r, cy));
            d.close_path();
            d
        })
        .collect()
}

/// All outlines of a laid out word (letters, then dots), in glyph units, baseline at y = 0.
/// The outline wound so its biggest subpath runs the same way for every outline. The data's outlines overlap each
/// other and wind either way; drawn together as one nonzero path, opposite windings cancel into holes. Holes inside an
/// outline keep their opposite winding.
fn wound_alike(path: BezPath) -> BezPath {
    use kurbo::{PathEl, Shape};
    let mut subs: Vec<BezPath> = Vec::new();
    for el in path.elements() {
        if let PathEl::MoveTo(_) = el {
            subs.push(BezPath::new());
        }
        if let Some(cur) = subs.last_mut() {
            cur.push(*el);
        }
    }
    // A filled outline closes itself; the data's subpaths end without Z, which would leave them open objects.
    let mut closed = BezPath::new();
    for sub in &mut subs {
        if !matches!(sub.elements().last(), Some(PathEl::ClosePath)) {
            sub.close_path();
        }
        closed.extend(sub.elements().iter().copied());
    }
    let path = closed;
    let biggest = subs.iter().map(|s| s.area()).fold(0.0_f64, |m, a| if a.abs() > m.abs() { a } else { m });
    if biggest < 0.0 { path.reverse_subpaths() } else { path }
}

pub fn word_outlines(style: &str, word: &str) -> Vec<BezPath> {
    word_outlines_kashidas(style, word, &[])
}

/// [`word_outlines`], with the connecting stroke of every stretched join drawn out to the length its
/// [`Kashida`] gives: a bar along the baseline between the two letters' own join points, as thick as
/// the stub it continues, so the word reads as one pen stroke rather than two letters with a gap.
pub fn word_outlines_kashidas(style: &str, word: &str, kashidas: &[Kashida]) -> Vec<BezPath> {
    word_outlines_alternates(style, word, kashidas, &[])
}

/// [`word_outlines`], with the letters named in `alternates` drawn in the forms it gives them.
pub fn word_outlines_alternates(style: &str, word: &str, kashidas: &[Kashida], alternates: &[(usize, char)]) -> Vec<BezPath> {
    let placed = layout_word_alternates(style, word, kashidas, alternates);
    let r = if style == "thuluth" { 3.5 } else { 3.1 };
    let mut out = Vec::new();
    for p in &placed {
        for path in &p.glyph.paths {
            if is_data_dot(path) {
                continue;
            }
            let mut q = path.clone();
            q.apply_affine(Affine::translate((p.x, 0.0)));
            out.push(wound_alike(q));
        }
    }
    for k in kashidas {
        let i = k.after + 1;
        if k.length <= 0.0 || i >= placed.len() {
            continue;
        }
        let (a, b) = (&placed[i - 1], &placed[i]);
        // Only a letter that joins what comes after it takes a kashida; the layout ignored the rest.
        if b.key != 'm' && b.key != 'f' {
            continue;
        }
        // The word runs right to left: the previous letter's left edge is the right-hand end of the
        // gap and the next letter's right edge is the left-hand one.
        let (x0, x1) = (a.x + a.glyph.exit, b.x + b.glyph.entry);
        let (lo, hi) = (x0.min(x1), x0.max(x1));
        if hi - lo < 0.5 {
            continue;
        }
        // Each end of the bar takes the stub's own height, measured just inside the letter it
        // meets and along the baseline only: a bowl crossing the same x sits well above it. The
        // exit stub and the entry stub are rarely the same thickness, and a bar cut to one of them
        // steps where it meets the other; taking both ends makes it taper from one into the other.
        let band_a = ink_band(&a.glyph.paths, a.x, x0 + 1.0);
        let band_b = ink_band(&b.glyph.paths, b.x, x1 - 1.0);
        let (band_lo, band_hi) = match (band_a, band_b) {
            (Some(right), Some(left)) => (left, right),
            (Some(one), None) | (None, Some(one)) => (one, one),
            (None, None) => ((-4.0, 4.0), (-4.0, 4.0)),
        };
        out.push(wound_alike(join_bar_taper(lo - 0.5, hi + 0.5, band_lo, band_hi)));
    }
    for p in &placed {
        out.extend(dots(p, r).into_iter().map(wound_alike));
    }
    out
}

/// The ink of `paths` (each drawn at `dx` further right) on the vertical line `x`, as its top and
/// bottom, counting only what lies within [`JOIN_BAND`] of the baseline.
fn ink_band(paths: &[BezPath], dx: f64, x: f64) -> Option<(f64, f64)> {
    let (mut top, mut bot) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut note = |p: Point| {
        if (p.x + dx - x).abs() <= 1.5 && p.y.abs() <= JOIN_BAND {
            top = top.min(p.y);
            bot = bot.max(p.y);
        }
    };
    for path in paths {
        let (mut cur, mut start) = (Point::ZERO, Point::ZERO);
        for el in path.elements() {
            match *el {
                kurbo::PathEl::MoveTo(p) => {
                    cur = p;
                    start = p;
                }
                kurbo::PathEl::LineTo(p) => {
                    along(&kurbo::Line::new(cur, p), &mut note);
                    cur = p;
                }
                kurbo::PathEl::QuadTo(c, p) => {
                    along(&kurbo::QuadBez::new(cur, c, p), &mut note);
                    cur = p;
                }
                kurbo::PathEl::CurveTo(c1, c2, p) => {
                    along(&kurbo::CubicBez::new(cur, c1, c2, p), &mut note);
                    cur = p;
                }
                kurbo::PathEl::ClosePath => {
                    along(&kurbo::Line::new(cur, start), &mut note);
                    cur = start;
                }
            }
        }
    }
    (top.is_finite() && bot.is_finite() && bot > top).then_some((top, bot))
}

/// Seventeen points along `c`, enough to find the edge of a stub a couple of units wide.
fn along<T: ParamCurve>(c: &T, f: &mut impl FnMut(Point)) {
    for i in 0..=16 {
        f(c.eval(f64::from(i) / 16.0));
    }
}

/// A bar along the baseline from `x0` to `x1`, between `top` and `bot`.
fn join_bar_taper(lo: f64, hi: f64, band_lo: (f64, f64), band_hi: (f64, f64)) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((lo, band_lo.0));
    p.line_to((hi, band_hi.0));
    p.line_to((hi, band_hi.1));
    p.line_to((lo, band_lo.1));
    p.close_path();
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: [&str; 7] = ["سمع", "معلم", "تشبث", "كتاب", "قلم", "مسلم", "لا"];

    #[test]
    fn outlines_wind_alike() {
        use kurbo::Shape;
        for w in WORDS {
            for o in word_outlines("naskh", w) {
                let mut best = 0.0_f64;
                let mut sub = BezPath::new();
                let mut areas = Vec::new();
                for el in o.elements() {
                    if matches!(el, kurbo::PathEl::MoveTo(_)) && !sub.elements().is_empty() {
                        areas.push(sub.area());
                        sub = BezPath::new();
                    }
                    sub.push(*el);
                }
                areas.push(sub.area());
                for a in areas {
                    if a.abs() > best.abs() {
                        best = a;
                    }
                }
                assert!(best >= 0.0, "{w}: an outline winds the other way");
            }
        }
    }

    /// A counter that sits in a path of its own fills solid: that is the "مطمسة" defect Mohammed has
    /// reported since November, and 29 of the 152 forms carried it (every ص and ط of the thuluth, ص and
    /// ط of the naskh, ج f/m, ع f, ه, و, ف, ق, لا, م, ا). Every nested outline that winds the other way
    /// is now a subpath of the path that holds it, so the loader's nonzero fill leaves it open, and the
    /// data carries the same 224 subpaths it did before the merge.
    #[test]
    fn no_counter_sits_in_a_path_of_its_own() {
        use kurbo::Shape;
        let data = data().expect("the letterform data");
        let mut subpaths = 0usize;
        for style in ["naskh", "thuluth"] {
            let Some(letters) = data.get(style).and_then(|v| v.as_object()) else { continue };
            for (letter, forms) in letters {
                let Some(forms) = forms.as_object() else { continue };
                for (form, g) in forms {
                    let Some(list) = g.get("d").and_then(|d| d.as_array()) else { continue };
                    let paths: Vec<BezPath> = list.iter().filter_map(|d| d.as_str()).map(parse_path).collect();
                    subpaths += paths.iter().map(|p| p.elements().iter().filter(|e| matches!(e, kurbo::PathEl::MoveTo(_))).count()).sum::<usize>();
                    for (i, a) in paths.iter().enumerate() {
                        for (j, b) in paths.iter().enumerate() {
                            if i == j {
                                continue;
                            }
                            let (ba, bb) = (a.bounding_box(), b.bounding_box());
                            let nested = ba.x0() >= bb.x0() - 0.01
                                && ba.y0() >= bb.y0() - 0.01
                                && ba.x1() <= bb.x1() + 0.01
                                && ba.y1() <= bb.y1() + 0.01;
                            assert!(
                                !nested || a.area() * b.area() >= 0.0,
                                "{style} {letter} {form}: path {i} is a counter of path {j} in a path of its own, so it fills solid"
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(subpaths, 224, "the merge kept every subpath");
    }

    #[test]
    fn data_loads_both_styles() {
        for style in ["naskh", "thuluth"] {
            for c in "ابتثجحخدذرزسشصضطظعغفقكلمنهوي".chars() {
                let fam = family(c).map(String::from).unwrap_or_default();
                for key in ['n', 'i', 'm', 'f'] {
                    let g = pick_form(style, &fam, key);
                    assert!(g.is_some(), "{style} {c} {key}");
                    assert!(g.is_some_and(|g| !g.paths.is_empty() && g.width > 0.0));
                }
            }
        }
    }

    /// The widest ink the outlines carry, left to right.
    fn width(paths: &[BezPath]) -> f64 {
        use kurbo::Shape;
        let mut b = kurbo::Rect::new(f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in paths {
            b = b.union(p.bounding_box());
        }
        b.width()
    }

    /// Writes the outlines of a few words as polygons, for looking at outside the app. Not a test of
    /// behaviour: it runs only when KASHEEDA_WORDS_JSON names a file.
    #[test]
    fn write_words_for_inspection() {
        let Ok(path) = std::env::var("KASHEEDA_WORDS_JSON") else { return };
        let mut out = serde_json::Map::new();
        let mut words: Vec<(String, String)> = [("phrase", "بسم الله"), ("nospace", "بسمالله"), ("word", "معلم"), ("lamalef", "لا"), ("dotted", "محمد"), ("bt", "بت"), ("jh", "جح"), ("n", "ن"), ("q", "ق"), ("sh", "شمس")]
            .into_iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect();
        for ch in "ابتثجحخدذرزسشصضطظعغفقكلمنهوي".chars() {
            words.push((format!("L{ch}"), ch.to_string()));
        }
        for (name, text) in words {
            let mut contours = Vec::new();
            for p in word_outlines("naskh", &text) {
                let mut poly: Vec<(f64, f64)> = Vec::new();
                for seg in p.segments() {
                    let (a, b) = (seg.start(), seg.end());
                    if poly.is_empty() {
                        poly.push((a.x, a.y));
                    }
                    for k in 1..=8 {
                        let t = k as f64 / 8.0;
                        let q = match seg {
                            kurbo::PathSeg::Line(_) => a.lerp(b, t),
                            kurbo::PathSeg::Quad(q) => q.eval(t),
                            kurbo::PathSeg::Cubic(c) => c.eval(t),
                        };
                        poly.push((q.x, q.y));
                    }
                }
                if poly.len() > 2 {
                    contours.push(poly);
                }
            }
            out.insert(name.clone(), serde_json::to_value(contours).unwrap_or_default());
        }
        std::fs::write(path, serde_json::to_string(&out).unwrap_or_default()).expect("write the words");
    }

    #[test]
    fn every_letter_has_its_dots_once_and_where_they_belong() {
        use kurbo::Shape;
        // Each letter, how many dots it has, and where they sit: 'a' above, 'b' below, 'c' in the
        // belly. The table is the whole alphabet, so a letter added or a dot moved shows up here.
        let table: [(char, usize, char); 28] = [
            ('ا', 0, 'a'),
            ('ب', 1, 'b'),
            ('ت', 2, 'a'),
            ('ث', 3, 'a'),
            ('ج', 1, 'c'),
            ('ح', 1, 'a'),
            ('خ', 1, 'a'),
            ('د', 0, 'a'),
            ('ذ', 1, 'a'),
            ('ر', 0, 'a'),
            ('ز', 1, 'a'),
            ('س', 0, 'a'),
            ('ش', 3, 'a'),
            ('ص', 0, 'a'),
            ('ض', 1, 'a'),
            ('ط', 0, 'a'),
            ('ظ', 1, 'a'),
            ('ع', 0, 'a'),
            ('غ', 1, 'a'),
            ('ف', 1, 'a'),
            ('ق', 2, 'a'),
            ('ك', 0, 'a'),
            ('ل', 0, 'a'),
            ('م', 0, 'a'),
            ('ن', 1, 'a'),
            ('ه', 0, 'a'),
            ('و', 0, 'a'),
            ('ي', 2, 'b'),
        ];
        for (ch, count, side) in table {
            let out = word_outlines("naskh", &ch.to_string());
            let (dots, body): (Vec<_>, Vec<_>) = out.iter().partition(|p| is_data_dot(p));
            assert_eq!(dots.len(), count, "{ch}: dots");
            if count == 0 {
                continue;
            }
            let mut b = kurbo::Rect::new(f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for p in &body {
                b = b.union(p.bounding_box());
            }
            for d in &dots {
                let c = d.bounding_box().center();
                // A dot never sits in the letter's ink: that is what a belly dot drawn at the wrong
                // height looks like, and what the letterform data's own dots did.
                assert!(!body.iter().any(|p| p.contains(c)), "{ch}: a dot at {c:?} is inside the letter's ink");
                match side {
                    'a' => assert!(c.y < -6.0, "{ch}: a dot at {c:?} is not above the baseline"),
                    'b' => assert!(c.y > b.y1, "{ch}: a dot at {c:?} is not below the letter"),
                    _ => assert!(c.y > b.y0 && c.y < b.y1, "{ch}: a belly dot at {c:?} is outside the letter"),
                }
            }
        }
    }

    #[test]
    fn a_space_between_two_words_breaks_the_join() {
        // Every character that is not a letter used to be dropped, spaces included, so a phrase was
        // laid out as one long word: the letters ran into one another across the gap. A space now
        // ends the join and leaves a gap of its own.
        let keys: String = layout_word("naskh", "بسم الله").iter().map(|p| p.key).collect();
        // ب initial, س medial, م final; then the space; then ا isolated, ل initial, ل medial, ه final.
        assert_eq!(keys, "imfnimf", "the letters either side of the space keep their own forms");
        let one = width(&word_outlines("naskh", "بسم"));
        let two = width(&word_outlines("naskh", "الله"));
        let both = width(&word_outlines("naskh", "بسم الله"));
        // The two words' ink, plus a word space's worth of gap: the letters' own side bearings make
        // the sum approximate, so this holds a range rather than an equality.
        let gap = both - (one + two);
        assert!((8.0..=18.0).contains(&gap), "the phrase is {both} wide against {one} + {two}: a gap of {gap} for a space of {SPACE_ADVANCE}");
    }

    #[test]
    fn a_kashida_flows_between_the_two_stubs() {
        // The exit stub and the entry stub are rarely the same thickness. A bar cut to one of them
        // steps where it meets the other, which reads as the kashida breaking the letter; taking
        // each end from the letter it meets makes it taper instead.
        let word = "معلم";
        let k = [Kashida { after: 1, length: 40.0 }];
        let placed = layout_word_kashidas("naskh", word, &k);
        let (a, b) = (&placed[1], &placed[2]);
        let (x0, x1) = (a.x + a.glyph.exit, b.x + b.glyph.entry);
        let (lo, hi) = (x0.min(x1), x0.max(x1));
        let band_a = ink_band(&a.glyph.paths, a.x, x0 + 1.0).expect("the exit stub");
        let band_b = ink_band(&b.glyph.paths, b.x, x1 - 1.0).expect("the entry stub");
        assert!(
            (band_a.0 - band_b.0).abs() > 0.5 || (band_a.1 - band_b.1).abs() > 0.5,
            "the two stubs are the same thickness here, so this word cannot show the step: {band_a:?} {band_b:?}"
        );
        let out = word_outlines_kashidas("naskh", word, &k);
        let at_hi = ink_band(&out, 0.0, hi - 0.5).expect("ink at the right end of the bar");
        let at_lo = ink_band(&out, 0.0, lo + 0.5).expect("ink at the left end of the bar");
        for (got, want, side) in [(at_hi, band_a, "right"), (at_lo, band_b, "left")] {
            assert!(
                (got.0 - want.0).abs() < 0.8 && (got.1 - want.1).abs() < 0.8,
                "the {side} end of the kashida is {got:?} against the stub it meets, {want:?}"
            );
        }
    }

    #[test]
    fn a_kashida_lengthens_the_word_by_its_length() {
        let k = [Kashida { after: 0, length: 24.0 }];
        for w in ["سمع", "معلم", "كتاب"] {
            let plain = width(&word_outlines("naskh", w));
            let stretched = width(&word_outlines_kashidas("naskh", w, &k));
            assert!((stretched - plain - 24.0).abs() < 1e-6, "{w}: {plain} -> {stretched}");
        }
    }

    #[test]
    fn a_kashida_draws_one_connecting_bar() {
        let plain = word_outlines("naskh", "سمع");
        let k = [Kashida { after: 0, length: 30.0 }];
        let stretched = word_outlines_kashidas("naskh", "سمع", &k);
        assert_eq!(stretched.len(), plain.len() + 1, "one kashida draws one bar");
        // The bar is horizontal: it lengthens the word without making it taller.
        use kurbo::Shape;
        let tall = |ps: &[BezPath]| ps.iter().map(|p| p.bounding_box()).fold(0.0_f64, |h, b| h.max(b.height()));
        assert!((tall(&stretched) - tall(&plain)).abs() < 1e-6, "the bar must not add height");
    }

    #[test]
    fn a_kashida_between_letters_that_do_not_join_changes_nothing() {
        // د does not join what comes after it, so nothing may stretch there.
        let k = [Kashida { after: 0, length: 24.0 }];
        let plain = word_outlines("naskh", "دار");
        let same = word_outlines_kashidas("naskh", "دار", &k);
        assert_eq!(same.len(), plain.len());
        assert!((width(&same) - width(&plain)).abs() < 1e-9);
    }

    #[test]
    fn joined_pairs_meet_on_the_baseline() {
        for word in WORDS {
            let placed = layout_word("naskh", word);
            assert!(!placed.is_empty(), "{word}");
            for pair in placed.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                if b.key == 'm' || b.key == 'f' {
                    let exit_abs = a.x + a.glyph.exit;
                    let entry_abs = b.x + b.glyph.entry;
                    assert!((entry_abs - exit_abs - DEFAULT_OVERLAP).abs() < 1e-6, "{word} {} {}", a.ch, b.ch);
                    assert!(b.x < a.x + a.glyph.width, "{word}: letters must overlap in x");
                }
            }
        }
    }

    #[test]
    fn path_parser_reads_exponents_and_negatives() {
        let p = parse_path("M1 -2C3 4 5.7e-14 6 -7 8L0 0");
        assert_eq!(p.elements().len(), 4);
    }

    /// Words from the real glyph data as one SVG (private data, CI summary only).
    #[test]
    fn render_qalam_words() {
        let (k, row_h, pad) = (3.0_f64, 230.0_f64, 30.0_f64);
        let mut body = String::new();
        let mut max_w = 0.0_f64;
        let rows = ["سمع", "معلم", "تشبث", "كتاب", "قلم", "مسلم"];
        for (i, word) in rows.iter().enumerate() {
            let placed = layout_word("naskh", word);
            let w = placed.iter().map(|p| p.x + p.glyph.width).fold(0.0_f64, f64::max);
            max_w = max_w.max(w);
            let aff = Affine::new([k, 0.0, 0.0, k, pad, pad + row_h * i as f64 + 150.0]);
            for mut path in word_outlines("naskh", word) {
                path.apply_affine(aff);
                body.push_str(&format!("<path d='{}' fill='#14110d'/>", path.to_svg()));
            }
        }
        let (wpx, hpx) = (max_w * k + 2.0 * pad, row_h * rows.len() as f64 + 2.0 * pad);
        let svg = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{wpx}' height='{hpx}'><rect width='100%' height='100%' fill='#faf5ea'/>{body}</svg>");
        println!("QALAMBEGIN{svg}QALAMEND");
    }
}
