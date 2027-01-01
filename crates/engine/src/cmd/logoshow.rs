//! `logo.show`: the construction sheet a designer hands over with a mark — the grid the mark was
//! drawn on, the circle chain that measures it, the space that must stay clear around it and its
//! dimensions — built by `vectorcraft-logoshow` from the selected artwork and added as one path, in
//! one undo step.
//!
//! The crate holds the geometry and nothing else; this is the thin layer that reads the selection
//! into outlines, asks for the sheet, and writes the lines into the document.

use serde_json::{Value, json};
use vectorcraft_color::Paint;
use vectorcraft_doc::NodeKind;
use vectorcraft_geom::{Anchor, FillRule, PathData, Point, SubPath, shapes::circle_with_anchors_at};
use vectorcraft_logoshow::{Circle, Options, Parts, Segment};

use super::{CommandSpec, Result, Session, bad, cmd, has_doc, number_or, switch_or};
use crate::cmd::create::insert_look;

pub fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "logo.show",
        "Logo Show",
        [],
        None,
        "{grid?: bool (true; the grid the mark was drawn on), divisions?: [0..1…] (where the grid's lines fall across and down, as fractions of the mark's box; default thirds and the golden section), circles?: bool (true; the chain of circles that measures the mark, each the one before over 1.618, the first as tall as the mark), clearSpace?: 0..=2 (0.25; the empty band kept around the mark, as a fraction of its height), dimensions?: bool (true; the mark's width and height, drawn beside it), weight?: pt (0.5; the construction lines' width)} draw the construction sheet around the selected artwork → {id, grid, circles, dimensions}: one path holding the sheet's lines in the current stroke's colour, in one undo step. A selection with no path in it, a division outside 0 to 1, and a clear space or weight outside its range are errors, and nothing is drawn",
        has_doc,
        create
    )]
}

/// The options the parameters name. A value outside its range is an error rather than a clamp.
fn options(p: &Value) -> Result<Options> {
    const C: &str = "logo.show";
    let mut o = Options::default();
    o.parts = Parts {
        grid: switch_or(p, "grid", true, C)?,
        circles: switch_or(p, "circles", true, C)?,
        clear_space: true,
        dimensions: switch_or(p, "dimensions", true, C)?,
    };
    if let Some(list) = p.get("divisions").and_then(Value::as_array) {
        let mut divisions = Vec::new();
        for v in list {
            let f = v.as_f64().ok_or_else(|| bad(C, "`divisions` must be numbers"))?;
            if !(0.0..=1.0).contains(&f) {
                return Err(bad(C, format!("a division must be from 0 to 1, not {f}")));
            }
            divisions.push(f);
        }
        if !divisions.is_empty() {
            o.grid_divisions = divisions;
        }
    }
    o.clear_space = number_or(p, "clearSpace", 0.25, C)?;
    if !(0.0..=2.0).contains(&o.clear_space) {
        return Err(bad(C, format!("`clearSpace` must be from 0 to 2, not {}", o.clear_space)));
    }
    Ok(o)
}

/// The selection's outlines, one point list per subpath: the anchors of every selected path, in the
/// order they are drawn.
fn outlines(s: &Session) -> Result<Vec<Vec<vectorcraft_logoshow::Point>>> {
    let roots = super::edit::selected_roots(s)?;
    let doc = s.doc()?;
    let mut out: Vec<Vec<vectorcraft_logoshow::Point>> = Vec::new();
    for id in &roots {
        let Some(node) = doc.doc.node(*id) else { continue };
        let Some(path) = node.path_data() else { continue };
        let mut lists: Vec<Vec<vectorcraft_logoshow::Point>> = Vec::new();
        for (si, _, a) in path.anchors() {
            if lists.len() <= si {
                lists.push(Vec::new());
            }
            lists[si].push(vectorcraft_logoshow::Point::new(a.p.x, a.p.y));
        }
        out.extend(lists.into_iter().filter(|l| l.len() > 1));
    }
    Ok(out)
}

/// The lines of one part as subpaths of the sheet's path.
fn line(a: Point, b: Point) -> SubPath {
    SubPath::new(vec![Anchor::corner(a), Anchor::corner(b)], false)
}

fn rect(r: vectorcraft_logoshow::Rect) -> SubPath {
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    SubPath::new(
        vec![
            Anchor::corner(Point::new(x0, y0)),
            Anchor::corner(Point::new(x1, y0)),
            Anchor::corner(Point::new(x1, y1)),
            Anchor::corner(Point::new(x0, y1)),
        ],
        true,
    )
}

fn circle(c: Circle) -> Vec<SubPath> {
    circle_with_anchors_at(Point::new(c.centre.x, c.centre.y), c.radius, &[]).subpaths.clone()
}

fn segment(s: Segment) -> SubPath {
    line(Point::new(s.a.x, s.a.y), Point::new(s.b.x, s.b.y))
}

fn create(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "logo.show";
    let outlines = outlines(s)?;
    if outlines.is_empty() {
        return Err(bad(C, "the selection has no path to draw a show around"));
    }
    let options = options(p)?;
    let Some(show) = vectorcraft_logoshow::build(&outlines, &options) else {
        return Err(bad(C, "the selection is too small to draw a show around"));
    };
    let mut subs: Vec<SubPath> = Vec::new();
    for s in &show.grid {
        subs.push(segment(*s));
    }
    for c in &show.circles {
        subs.extend(circle(*c));
    }
    if let Some(space) = show.clear_space {
        subs.push(rect(space));
    }
    if let Some(unit) = show.unit {
        subs.push(rect(unit));
    }
    for d in &show.dimensions {
        subs.push(line(Point::new(d.a.x, d.a.y), Point::new(d.b.x, d.b.y)));
    }
    if subs.is_empty() {
        return Err(bad(C, "the show named no part to draw"));
    }
    let weight = number_or(p, "weight", 0.5, C)?;
    if !(0.0..=100.0).contains(&weight) {
        return Err(bad(C, format!("`weight` must be from 0 to 100, not {weight}")));
    }
    let look = s.new_art_look(Paint::None, s.paint.stroke.clone(), weight);
    let kind = NodeKind::Path { path: PathData::new(subs), rule: FillRule::NonZero, live: None, clipping: false, guide: false };
    let made = insert_look(s, "Logo Show", kind, look, None, true)?;
    Ok(json!({
        "id": made.get("id").cloned().unwrap_or(Value::Null),
        "grid": show.grid.len(),
        "circles": show.circles.len(),
        "dimensions": show.dimensions.len(),
        "points": show.points.len(),
    }))
}
