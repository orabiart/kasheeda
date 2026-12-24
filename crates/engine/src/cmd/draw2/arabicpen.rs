//! The Arabic pen: a freehand stroke drawn with the reed pen in `vectorcraft-brush`, kept as one
//! filled path. The pen's width follows the direction the stroke travels (a flat nib is thin along
//! its length and wide across it), it turns as the stroke goes on, and it thins at the terminals,
//! so the stroke reads as calligraphy rather than as a uniform ribbon.

use vectorcraft_brush::{ArabicPen, NibTurn, TaggedContour, arabic_pen_presets, arabic_pen_tagged_turned};
use vectorcraft_doc::arabic_pen::{ArabicPenStroke, NibPen};
use vectorcraft_doc::{NodeId, StrokeLayer};
use vectorcraft_geom::{PathData, SubPath};

use super::common::{path_kind, samples_param, stroke_paint, within_input_bound};
use super::{Paint, Point, Result, Session, Value, bad, number_or, str_param, switch_or};
use crate::cmd::create::insert_look;

/// The pen the parameters name: the built-in preset `preset` (the default pen when it names none),
/// with every value the parameters give written over it. Angles are degrees on the page, sizes in
/// points; a value outside its range is an error rather than a clamp, so a tool sending nonsense
/// is told so.
fn pen_param(p: &Value, c: &str) -> Result<ArabicPen> {
    let mut pen = match str_param(p, "preset") {
        None => ArabicPen::default(),
        Some(name) => arabic_pen_presets()
            .into_iter()
            .find(|preset| preset.id.eq_ignore_ascii_case(name))
            .map(|preset| preset.pen)
            .ok_or_else(|| bad(c, format!("`preset` must be one of naskh, thuluth, ruqaa, kufi, dot, not `{name}`")))?,
    };
    // A value given as null is left out, as every command here reads a left-out key.
    let number = |key: &str| match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => number_or(p, key, 0.0, c).map(Some),
    };
    let mut angle = |key: &str, into: &mut f64| -> Result<()> {
        if let Some(v) = number(key)? {
            if !v.is_finite() {
                return Err(bad(c, format!("`{key}` must be a finite angle in degrees")));
            }
            *into = v;
        }
        Ok(())
    };
    angle("nibAngle", &mut pen.angle_start)?;
    angle("angleStart", &mut pen.angle_start)?;
    angle("angleEnd", &mut pen.angle_end)?;
    let mut within = |key: &str, lo: f64, hi: f64, into: &mut f64| -> Result<()> {
        if let Some(v) = number(key)? {
            if !(lo..=hi).contains(&v) {
                return Err(bad(c, format!("`{key}` must be from {lo} to {hi}, not {v}")));
            }
            *into = v;
        }
        Ok(())
    };
    within("size", 0.05, 10000.0, &mut pen.size)?;
    within("roundness", 0.01, 1.0, &mut pen.roundness)?;
    within("entryTaper", 0.0, 0.5, &mut pen.entry_taper)?;
    within("exitTaper", 0.0, 0.5, &mut pen.exit_taper)?;
    within("hairline", 0.02, 1.0, &mut pen.hairline)?;
    within("entryFloor", 0.02, 1.0, &mut pen.entry_floor)?;
    Ok(pen)
}

/// The pen and its turns as the document keeps them with the stroke.
fn nib_pen(pen: &ArabicPen, turns: &[NibTurn]) -> NibPen {
    NibPen {
        size: pen.size,
        roundness: pen.roundness,
        angle_start: pen.angle_start,
        angle_end: pen.angle_end,
        entry_taper: pen.entry_taper,
        exit_taper: pen.exit_taper,
        hairline: pen.hairline,
        entry_floor: pen.entry_floor,
        turns: turns.to_vec(),
    }
}

/// The turns `nibTurns` names: `[[t, angle], …]`, `t` from 0 (the stroke's start) to 1 (its end) and
/// rising, at most [`MAX_NIB_TURNS`] of them, so a hand's turn is a place on the stroke and not a
/// curve to fit. A turn outside that, or out of order, is an error rather than a clamp, as every
/// other value here is.
fn turns_param(p: &Value, c: &str) -> Result<Vec<NibTurn>> {
    const MAX_NIB_TURNS: usize = 32;
    let Some(v) = p.get("nibTurns").filter(|v| !v.is_null()) else { return Ok(Vec::new()) };
    let list = v.as_array().ok_or_else(|| bad(c, "`nibTurns` must be an array of [t, angle]"))?;
    if list.len() > MAX_NIB_TURNS {
        return Err(bad(c, format!("`nibTurns` takes at most {MAX_NIB_TURNS} turns")));
    }
    let mut out: Vec<NibTurn> = Vec::with_capacity(list.len());
    for item in list {
        let pair = item.as_array().filter(|a| a.len() == 2).ok_or_else(|| bad(c, "each nib turn is [t, angle]"))?;
        let t = pair[0].as_f64().ok_or_else(|| bad(c, "each nib turn's `t` must be a number"))?;
        let angle = pair[1].as_f64().ok_or_else(|| bad(c, "each nib turn's angle must be a number"))?;
        if !(0.0..=1.0).contains(&t) {
            return Err(bad(c, format!("a nib turn's `t` must be from 0 to 1, not {t}")));
        }
        if !angle.is_finite() {
            return Err(bad(c, "a nib turn's angle must be a finite angle in degrees"));
        }
        if out.last().is_some_and(|&(prev, _)| t < prev) {
            return Err(bad(c, "`nibTurns` must rise along the stroke"));
        }
        out.push((t, angle));
    }
    Ok(out)
}

/// `path.arabicPen`: the stroke `points` draws, fitted at `fidelity`, swept with the reed pen and
/// added as one filled path in the current fill.
pub(crate) fn arabic_pen(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "path.arabicPen";
    let samples = samples_param(p, "points", C)?;
    if samples.iter().any(|q| !within_input_bound(q.pt)) {
        return Err(bad(C, "x and y must be finite"));
    }
    let pts: Vec<Point> = samples.into_iter().map(|s| s.pt).collect();
    let tol = number_or(p, "fidelity", 1.5, C)?;
    let (lo, hi) = (vectorcraft_tools::draw2::MIN_FIT_TOLERANCE, vectorcraft_tools::draw2::MAX_FIT_TOLERANCE);
    if !(lo..=hi).contains(&tol) {
        return Err(bad(C, format!("`fidelity` must be from {lo} to {hi} pt")));
    }
    let closed = switch_or(p, "closed", false, C)?;
    let pen = pen_param(p, C)?;
    let turns = turns_param(p, C)?;
    let fit = switch_or(p, "fit", true, C)?;
    // The stroke the pen sweeps: the fitted spline, or the points joined by straight segments.
    let subpath = if fit {
        super::freehand::fit_freehand(&pts, tol, closed)
    } else {
        let anchors = pts.iter().map(|&p| vectorcraft_geom::Anchor::corner(p)).collect::<Vec<_>>();
        SubPath::new(anchors, closed)
    };
    let spine = PathData::single(subpath);
    let bp = spine.to_bezpath();
    // A pen writes in ink, not in the fill: the shape is filled with the stroke's paint (black when
    // no stroke is set), as the Pencil and the Paintbrush draw with it. A new document's white fill
    // would otherwise draw white on the white page.
    let ink = stroke_paint(s);
    let stroke = StrokeLayer::new(ink.clone(), 1.0);
    let subs: Vec<SubPath> = arabic_pen_tagged_turned(&pen, &turns, &bp, 1.0, &stroke).into_iter().map(TaggedContour::into_subpath).collect();
    if subs.is_empty() {
        return Err(bad(C, "the stroke is too short for the pen to draw"));
    }
    let path = PathData::new(subs);
    let look = s.new_art_look(ink, Paint::None, 0.0);
    let made = insert_look(s, "Arabic Pen", path_kind(path), look, None, true)?;
    // The stroke keeps the spine it was swept along and the pen that swept it, turns included, so
    // `path.arabicPen.turn` can sweep it again from a changed angle. A stroke drawn before this
    // record existed has none and stays a plain path.
    if let Some(id) = made.get("id").and_then(Value::as_u64)
        && let Ok(mut st) = s.doc_mut()
        && let Some(node) = std::sync::Arc::make_mut(&mut st.doc).node_mut(NodeId(id))
    {
        node.extras_mut().arabic_pen = Some(Box::new(ArabicPenStroke { spine, pen: nib_pen(&pen, &turns) }));
    }
    Ok(made)
}
