//! The Arabic pen: a freehand stroke drawn with the reed pen in `vectorcraft-brush`, kept as one
//! filled path. The pen's width follows the direction the stroke travels (a flat nib is thin along
//! its length and wide across it), it turns as the stroke goes on, and it thins at the terminals,
//! so the stroke reads as calligraphy rather than as a uniform ribbon.

use vectorcraft_brush::{ArabicPen, TaggedContour, arabic_pen_presets, arabic_pen_tagged};
use vectorcraft_doc::StrokeLayer;
use vectorcraft_geom::{PathData, SubPath};

use super::common::{path_kind, samples_param, within_input_bound};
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
    let fit = switch_or(p, "fit", true, C)?;
    // The stroke the pen sweeps: the fitted spline, or the points joined by straight segments.
    let subpath = if fit {
        super::freehand::fit_freehand(&pts, tol, closed)
    } else {
        let anchors = pts.iter().map(|&p| vectorcraft_geom::Anchor::corner(p)).collect::<Vec<_>>();
        SubPath::new(anchors, closed)
    };
    let bp = PathData::single(subpath).to_bezpath();
    // `arabic_pen` reads only the stroke's paint, which becomes the fill of what it draws. With no
    // fill set the pen draws black, as `shape.arabicWord` does: a stroke nobody can see is not what
    // a writing tool is for.
    let fill = if s.paint.fill.is_none() { Paint::solid(vectorcraft_color::Color::BLACK) } else { s.paint.fill.clone() };
    let stroke = StrokeLayer::new(fill.clone(), 1.0);
    let subs: Vec<SubPath> = arabic_pen_tagged(&pen, &bp, 1.0, &stroke).into_iter().map(TaggedContour::into_subpath).collect();
    if subs.is_empty() {
        return Err(bad(C, "the stroke is too short for the pen to draw"));
    }
    let path = PathData::new(subs);
    let look = s.new_art_look(fill, Paint::None, 0.0);
    insert_look(s, "Arabic Pen", path_kind(path), look, None, true)
}
