//! The Arabic pen: a freehand stroke drawn with the reed pen in `vectorcraft-brush`, kept as one
//! filled path. The pen's width follows the direction the stroke travels (a flat nib is thin along
//! its length and wide across it), it turns as the stroke goes on, and it thins at the terminals,
//! so the stroke reads as calligraphy rather than as a uniform ribbon.

use vectorcraft_brush::{ArabicPen, NibShape, NibTurn, TaggedContour, arabic_pen_presets, arabic_pen_tagged_turned};
use vectorcraft_doc::arabic_pen::{ArabicPenStroke, NibPen};
use vectorcraft_doc::{NodeId, NodeKind, StrokeLayer};
use vectorcraft_geom::{PathData, SubPath};

use super::common::{path_kind, samples_param, stroke_paint, within_input_bound};
use serde_json::json;

use super::{Paint, Point, Result, Session, Value, bad, number_or, str_param, switch_or};
use crate::cmd::create::insert_look;

/// The pen the parameters name: the built-in preset `preset` (the default pen when it names none),
/// with every value the parameters give written over it. Angles are degrees on the page, sizes in
/// points; a value outside its range is an error rather than a clamp, so a tool sending nonsense
/// is told so.
fn pen_param(p: &Value, c: &str) -> Result<ArabicPen> {
    let mut pen = match str_param(p, "preset") {
        None => ArabicPen::default(),
        Some(name) => {
            let presets = arabic_pen_presets();
            presets
                .iter()
                .find(|preset| preset.id.eq_ignore_ascii_case(name))
                .map(|preset| preset.pen)
                .ok_or_else(|| {
                    let known: Vec<&str> = presets.iter().map(|preset| preset.id).collect();
                    bad(c, format!("`preset` must be one of {}, not `{name}`", known.join(", ")))
                })?
        }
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
    within("dryness", 0.0, 100.0, &mut pen.dryness)?;
    within("pressure", 0.0, 100.0, &mut pen.pressure)?;
    within("follow", 0.0, 100.0, &mut pen.follow)?;
    if let Some(shape) = nib_shape_param(p, c)? {
        pen.nib_shape = shape;
    }
    Ok(pen)
}

/// The nib shape `nibShape` names: `"ellipse"` (the default) or `"rect"`, a reed cut flat. A
/// shape that is not one of the two is an error rather than a fallback.
fn nib_shape_param(p: &Value, c: &str) -> Result<Option<NibShape>> {
    let Some(v) = p.get("nibShape").filter(|v| !v.is_null()) else { return Ok(None) };
    let id = v.as_str().ok_or_else(|| bad(c, "`nibShape` must be `ellipse` or `rect`"))?;
    NibShape::parse(id).map(Some).ok_or_else(|| bad(c, format!("`nibShape` must be `ellipse` or `rect`, not `{id}`")))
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
        nib_rect: pen.nib_shape == NibShape::Rect,
        dryness: pen.dryness,
        turns: turns.to_vec(),
        pressure: pen.pressure,
        follow: pen.follow,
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

/// `path.arabicPen.turn`: turn the nib of the selected Arabic pen stroke — the angle `angle` at `t`
/// along the stroke, or the pen's own `angleStart` and `angleEnd` — and sweep the stroke again from
/// the spine it kept. The stroke is one filled path whose spine and pen are kept on it
/// (`crate::cmd::draw2::arabicpen` writes them), so a turn made while writing can be changed after
/// it; a stroke drawn before the record existed, or a plain path, has nothing to sweep and is an
/// error that says so rather than being redrawn as something else.
pub(crate) fn arabic_pen_turn(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "path.arabicPen.turn";
    let roots = super::super::edit::selected_roots(s)?;
    let t = p.get("t").filter(|v| !v.is_null()).map(|_| number_or(p, "t", 0.5, C)).transpose()?;
    if let Some(t) = t
        && !(0.0..=1.0).contains(&t)
    {
        return Err(bad(C, format!("`t` must be from 0 to 1, not {t}")));
    }
    let angle = match p.get("angle") {
        None | Some(Value::Null) => None,
        Some(_) => {
            let a = number_or(p, "angle", 0.0, C)?;
            if !a.is_finite() {
                return Err(bad(C, "`angle` must be a finite angle in degrees"));
            }
            Some(a)
        }
    };
    let start = p.get("angleStart").filter(|v| !v.is_null()).map(|_| number_or(p, "angleStart", 0.0, C)).transpose()?;
    let end = p.get("angleEnd").filter(|v| !v.is_null()).map(|_| number_or(p, "angleEnd", 0.0, C)).transpose()?;
    if angle.is_none() && start.is_none() && end.is_none() {
        return Err(bad(C, "give `angle` with `t`, or `angleStart` and `angleEnd`"));
    }
    let mut turned = 0;
    s.edit("Turn the Nib", |d, sel| {
        let mut new_sel = vec![];
        for root in &roots {
            let (id, n) = super::super::pathops::replace_leaves(d, *root, |_, l| {
                let record = l.extras().arabic_pen.clone()?;
                let mut node = l.clone();
                let NodeKind::Path { path: outline, .. } = &mut node.kind else { return None };
                let mut pen = record.pen.clone();
                if let Some(a) = start {
                    pen.angle_start = a;
                }
                if let Some(a) = end {
                    pen.angle_end = a;
                }
                if let Some(a) = angle {
                    let t = t.unwrap_or(0.5);
                    match pen.turns.iter().position(|&(at, _)| (at - t).abs() < 1e-9) {
                        Some(i) => pen.turns[i].1 = a,
                        None => {
                            pen.turns.push((t, a));
                            pen.turns.sort_by(|a, b| a.0.total_cmp(&b.0));
                        }
                    }
                }
                let brush_pen = arabic_pen_of(&pen);
                let bp = record.spine.to_bezpath();
                let stroke = StrokeLayer::new(Paint::None, 1.0);
                let subs: Vec<SubPath> =
                    arabic_pen_tagged_turned(&brush_pen, &pen.turns, &bp, 1.0, &stroke).into_iter().map(TaggedContour::into_subpath).collect();
                if subs.is_empty() {
                    return None;
                }
                *outline = PathData::new(subs);
                node.extras_mut().arabic_pen = Some(Box::new(ArabicPenStroke { spine: record.spine.clone(), pen }));
                turned += 1;
                Some(node)
            })?;
            if n > 0 {
                new_sel.push(id);
            }
        }
        sel.set(new_sel.iter().copied());
        Ok(new_sel)
    })?;
    if turned == 0 {
        return Err(bad(C, "no Arabic pen stroke selected: the selected object was not drawn with the reed pen, or was drawn before the pen kept its spine"));
    }
    Ok(json!({ "turned": turned }))
}

/// `path.arabicPen.restroke`: change the pen the selected Arabic pen strokes were swept with —
/// their thickness (`size`) and the rest of the nib's numbers, its shape, how dry it runs and how
/// hard the hand presses (`pressure`, which spreads the nib across the page) — and sweep each
/// stroke again from the spine it kept. This is how a stroke drawn too thin or too thick
/// is put right after the hand has lifted: the spine stays where it was drawn and the outline is
/// drawn again around it, in one undo step. The nib's angles and its turns are the stroke's own and
/// are left as they are (`path.arabicPen.turn` changes those).
pub(crate) fn arabic_pen_restroke(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "path.arabicPen.restroke";
    let roots = super::super::edit::selected_roots(s)?;
    // A value given as null is left out, as every command here reads a left-out key; a value given
    // outside its range is an error rather than a clamp, as in `path.arabicPen`.
    let number = |key: &str, lo: f64, hi: f64| -> Result<Option<f64>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(_) => {
                let v = number_or(p, key, 0.0, C)?;
                if !(lo..=hi).contains(&v) {
                    return Err(bad(C, format!("`{key}` must be from {lo} to {hi}, not {v}")));
                }
                Ok(Some(v))
            }
        }
    };
    let size = number("size", 0.05, 10000.0)?;
    let roundness = number("roundness", 0.01, 1.0)?;
    let entry_taper = number("entryTaper", 0.0, 0.5)?;
    let exit_taper = number("exitTaper", 0.0, 0.5)?;
    let hairline = number("hairline", 0.02, 1.0)?;
    let entry_floor = number("entryFloor", 0.02, 1.0)?;
    let dryness = number("dryness", 0.0, 100.0)?;
    let pressure = number("pressure", 0.0, 100.0)?;
    let follow = number("follow", 0.0, 100.0)?;
    let shape = nib_shape_param(p, C)?;
    if size.is_none() && roundness.is_none() && entry_taper.is_none() && exit_taper.is_none() && hairline.is_none() && entry_floor.is_none() && dryness.is_none() && pressure.is_none() && follow.is_none() && shape.is_none() {
        return Err(bad(C, "give `size`, `roundness`, `entryTaper`, `exitTaper`, `hairline`, `entryFloor`, `dryness`, `pressure`, `follow` or `nibShape` to change"));
    }
    let mut restroked = 0;
    s.edit("Restroke the Pen", |d, sel| {
        let mut new_sel = vec![];
        for root in &roots {
            let (id, n) = super::super::pathops::replace_leaves(d, *root, |_, l| {
                let record = l.extras().arabic_pen.clone()?;
                let mut node = l.clone();
                let NodeKind::Path { path: outline, .. } = &mut node.kind else { return None };
                let mut pen = record.pen.clone();
                if let Some(v) = size {
                    pen.size = v;
                }
                if let Some(v) = roundness {
                    pen.roundness = v;
                }
                if let Some(v) = entry_taper {
                    pen.entry_taper = v;
                }
                if let Some(v) = exit_taper {
                    pen.exit_taper = v;
                }
                if let Some(v) = hairline {
                    pen.hairline = v;
                }
                if let Some(v) = entry_floor {
                    pen.entry_floor = v;
                }
                if let Some(v) = dryness {
                    pen.dryness = v;
                }
                if let Some(v) = pressure {
                    pen.pressure = v;
                }
                if let Some(v) = follow {
                    pen.follow = v;
                }
                if let Some(s) = shape {
                    pen.nib_rect = s == NibShape::Rect;
                }
                let brush_pen = arabic_pen_of(&pen);
                let bp = record.spine.to_bezpath();
                let stroke = StrokeLayer::new(Paint::None, 1.0);
                let subs: Vec<SubPath> =
                    arabic_pen_tagged_turned(&brush_pen, &pen.turns, &bp, 1.0, &stroke).into_iter().map(TaggedContour::into_subpath).collect();
                if subs.is_empty() {
                    return None;
                }
                *outline = PathData::new(subs);
                node.extras_mut().arabic_pen = Some(Box::new(ArabicPenStroke { spine: record.spine.clone(), pen }));
                restroked += 1;
                Some(node)
            })?;
            if n > 0 {
                new_sel.push(id);
            }
        }
        sel.set(new_sel.iter().copied());
        Ok(new_sel)
    })?;
    if restroked == 0 {
        return Err(bad(C, "no Arabic pen stroke selected: the selected object was not drawn with the reed pen, or was drawn before the pen kept its spine"));
    }
    Ok(json!({ "restroked": restroked }))
}

/// The brush crate's pen for a kept record.
fn arabic_pen_of(pen: &NibPen) -> ArabicPen {
    ArabicPen {
        angle_start: pen.angle_start,
        angle_end: pen.angle_end,
        size: pen.size,
        roundness: pen.roundness,
        entry_taper: pen.entry_taper,
        exit_taper: pen.exit_taper,
        hairline: pen.hairline,
        entry_floor: pen.entry_floor,
        nib_shape: if pen.nib_rect { NibShape::Rect } else { NibShape::Ellipse },
        dryness: pen.dryness,
        pressure: pen.pressure,
        follow: pen.follow,
    }
}
