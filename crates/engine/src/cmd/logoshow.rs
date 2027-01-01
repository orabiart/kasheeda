//! `logo.show`: the construction sheet a designer hands over with a mark — the grid the mark was
//! drawn on, the circle chain that measures it, the space that must stay clear around it and its
//! dimensions — built by `vectorcraft-logoshow` from the selected artwork and added as one path, in
//! one undo step.
//!
//! The crate holds the geometry and nothing else; this is the thin layer that reads the selection
//! into outlines, asks for the sheet, and writes the lines into the document. The object keeps the
//! numbers it was drawn with and the outlines it was drawn around (`logo_show` on its extras), so
//! `logo.update` can draw the sheet again in place when the panel changes one.

use serde_json::{Value, json};
use vectorcraft_color::Paint;
use vectorcraft_doc::logo_show::LogoShow;
use vectorcraft_doc::dimension::Dimension;
use vectorcraft_doc::{Node, NodeId, NodeKind};
use vectorcraft_geom::{Anchor, FillRule, PathData, Point, SubPath, shapes::circle_with_anchors_at};
use vectorcraft_logoshow::{Circle, Options, Parts, Rect, Segment};

use super::{CommandSpec, Result, Session, bad, cmd, has_doc, number_or, switch_or};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "logo.show",
            "Logo Construction",
            [],
            None,
            "{grid?: bool (true; the grid the mark was drawn on), divisions?: [0..1…] (where the grid's lines fall across and down, as fractions of the mark's box; default thirds and the golden section), circles?: bool (true; the chain of circles that measures the mark, each the one before over 1.618, the first as tall as the mark), clearSpace?: bool (true; the empty band kept around the mark), clearFraction?: 0..=2 (0.25; the band's width as a fraction of the mark's height), dimensions?: bool (true; the mark's width and height, drawn beside it), weight?: pt (0.5; the construction lines' width)} draw the construction sheet around the selected artwork → {id, grid, circles, dimensions}: one path holding the sheet's lines in the current stroke's colour, in one undo step, with the numbers and the mark kept on it so logo.update can draw it again. A selection with no path in it, a division outside 0 to 1, and a band or weight outside its range are errors, and nothing is drawn",
            has_doc,
            create
        ),
        cmd!(
            "logo.update",
            "Update Logo Construction",
            [],
            None,
            "{grid?, circles?, clearSpace?, dimensions?: bool, divisions?: [0..1…], clearFraction?: 0..=2, weight?: pt} draw the selected logo show again with these numbers changed → {id, grid, circles, dimensions}. The sheet is drawn from the mark it was built around, so the mark does not have to be selected, and the object stays where it is: one undo step. A selection with no logo show in it, and a value outside its range, are errors, and nothing changes",
            has_doc,
            update
        ),
        cmd!(
            "logo.info",
            "Logo Construction Info",
            [],
            None,
            "{} → {show: bool, id?, grid?, circles?, dimensions?, clearSpace?: bool, clearFraction?, weight?, divisions?: [number…]} the numbers the selected logo show was drawn with, so a panel can open on them, or {show: false} when the selection holds none. Read only",
            has_doc,
            info
        ),
    ]
}

/// The numbers a call names, written over `base`. A value outside its range is an error rather than
/// a clamp.
fn options_from(p: &Value, base: &LogoShow, c: &str) -> Result<(Options, LogoShow)> {
    let C = c;
    let mut rec = base.clone();
    rec.grid = switch_or(p, "grid", rec.grid, C)?;
    rec.circles = switch_or(p, "circles", rec.circles, C)?;
    rec.dimensions = switch_or(p, "dimensions", rec.dimensions, C)?;
    rec.clear_space = switch_or(p, "clearSpace", rec.clear_space, C)?;
    rec.clear_fraction = number_or(p, "clearFraction", rec.clear_fraction, C)?;
    if !(0.0..=2.0).contains(&rec.clear_fraction) {
        return Err(bad(C, format!("`clearFraction` must be from 0 to 2, not {}", rec.clear_fraction)));
    }
    rec.weight = number_or(p, "weight", rec.weight, C)?;
    if !(0.0..=100.0).contains(&rec.weight) {
        return Err(bad(C, format!("`weight` must be from 0 to 100, not {}", rec.weight)));
    }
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
            rec.divisions = divisions;
        }
    }
    Ok((options_of(&rec), rec))
}

/// The crate's options for a record.
fn options_of(rec: &LogoShow) -> Options {
    Options {
        parts: Parts { grid: rec.grid, circles: rec.circles, clear_space: rec.clear_space, dimensions: rec.dimensions },
        grid_divisions: rec.divisions.clone(),
        clear_space: rec.clear_fraction,
        ..Options::default()
    }
}

/// The selection's outlines, one point list per subpath: the anchors of every selected path, in the
/// order they are drawn.
fn selection_outlines(s: &Session) -> Result<Vec<Vec<Point>>> {
    let roots = super::edit::selected_roots(s)?;
    let doc = s.doc()?;
    let mut out: Vec<Vec<Point>> = Vec::new();
    for id in &roots {
        let Some(node) = doc.doc.node(*id) else { continue };
        let Some(path) = node.path_data() else { continue };
        let mut lists: Vec<Vec<Point>> = Vec::new();
        for (si, _, a) in path.anchors() {
            if lists.len() <= si {
                lists.push(Vec::new());
            }
            lists[si].push(a.p);
        }
        out.extend(lists.into_iter().filter(|l| l.len() > 1));
    }
    Ok(out)
}

/// The sheet's lines as subpaths, in one path.
fn sheet(show: &vectorcraft_logoshow::Show) -> Vec<SubPath> {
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
    // The dimensions are not drawn here: they are the app's own measured dimensions, made beside
    // the sheet so their numbers read and stay editable (`measured`).
    subs
}

fn line(a: Point, b: Point) -> SubPath {
    SubPath::new(vec![Anchor::corner(a), Anchor::corner(b)], false)
}

fn segment(s: Segment) -> SubPath {
    line(Point::new(s.a.x, s.a.y), Point::new(s.b.x, s.b.y))
}

fn rect(r: Rect) -> SubPath {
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

fn path_kind(path: PathData) -> NodeKind {
    NodeKind::Path { path, rule: FillRule::NonZero, live: None, clipping: false, guide: false }
}

fn counts(show: &vectorcraft_logoshow::Show, id: Value) -> Value {
    json!({
        "id": id,
        "grid": show.grid.len(),
        "circles": show.circles.len(),
        "dimensions": show.dimensions.len(),
        "points": show.points.len(),
    })
}


/// The two measured dimensions the sheet carries: the mark's width under it and its height beside
/// it, each with its arrowheads and the number in the document's unit. They are the app's own
/// dimension objects, so the numbers stay readable and follow the Dimension options.
fn measured(s: &Session, show: &vectorcraft_logoshow::Show) -> Result<Vec<Dimension>> {
    let b = show.bounds;
    // Outside the clear band, so the line never runs through the mark.
    let band = show.clear_space.map_or(0.0, |c| ((c.w - b.w) / 2.0).max(0.0));
    let gap = band + 14.0;
    let width = json!({"a": [b.x, b.y + b.h], "b": [b.x + b.w, b.y + b.h], "orientation": "horizontal", "offset": gap});
    let height = json!({"a": [b.x, b.y], "b": [b.x, b.y + b.h], "orientation": "vertical", "offset": gap});
    Ok(vec![super::dimension::recipe(s, &width)?, super::dimension::recipe(s, &height)?])
}

fn create(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "logo.show";
    let outlines = selection_outlines(s)?;
    if outlines.is_empty() {
        return Err(bad(C, "the selection has no path to draw a show around"));
    }
    let base = LogoShow {
        grid: true,
        circles: true,
        dimensions: true,
        clear_space: true,
        divisions: Options::default().grid_divisions,
        clear_fraction: Options::default().clear_space,
        weight: 0.5,
        outlines: outlines.iter().map(|l| l.iter().map(|q| [q.x, q.y]).collect()).collect(),
        dimension_ids: Vec::new(),
    };
    let (options, record) = options_from(p, &base, C)?;
    let points: Vec<Vec<vectorcraft_logoshow::Point>> = record
        .outlines
        .iter()
        .map(|l| l.iter().map(|&[x, y]| vectorcraft_logoshow::Point::new(x, y)).collect())
        .collect();
    let Some(show) = vectorcraft_logoshow::build(&points, &options) else {
        return Err(bad(C, "the selection is too small to draw a show around"));
    };
    let subs = sheet(&show);
    if subs.is_empty() {
        return Err(bad(C, "the show named no part to draw"));
    }
    let look = s.new_art_look(Paint::None, s.paint.stroke.clone(), record.weight);
    let mut record = record;
    let dims = if record.dimensions { measured(s, &show)? } else { Vec::new() };
    let parent = s.doc()?.target_parent()?;
    let id = s.edit("Logo Construction", |d, sel| {
        let id = d.alloc_id();
        let mut n = Node::new(id, path_kind(PathData::new(subs)));
        look.apply(d, &mut n);
        super::object::align_new_object(d, &mut n);
        n.name = Some("Logo Construction".to_owned());
        d.insert(parent, usize::MAX, n)?;
        let mut ids = Vec::new();
        for dim in dims {
            ids.push(super::dimension::insert(d, parent, dim)?.0);
        }
        record.dimension_ids = ids;
        if let Some(node) = d.node_mut(id) {
            node.extras_mut().logo_show = Some(Box::new(record));
        }
        sel.set([id]);
        Ok(id)
    })?;
    Ok(counts(&show, json!(id.0)))
}

fn update(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "logo.update";
    let roots = super::edit::selected_roots(s)?;
    if roots.is_empty() {
        return Err(bad(C, "select a logo show first"));
    }
    // The numbers are checked once, before anything changes: a value outside its range is an error
    // even when the selection holds no show, so the panel hears about the value and not about the
    // selection.
    let sample = LogoShow {
        grid: true,
        circles: true,
        dimensions: true,
        clear_space: true,
        divisions: Options::default().grid_divisions,
        clear_fraction: Options::default().clear_space,
        weight: 0.5,
        outlines: Vec::new(),
        dimension_ids: Vec::new(),
    };
    options_from(p, &sample, C)?;
    // Each show's dimensions, built before the edit: the numbers depend on the numbers the panel
    // sent, and the old ones go with the same edit that draws the new.
    let mut plans: Vec<(NodeId, Vec<NodeId>, Vec<Dimension>)> = Vec::new();
    for root in &roots {
        let Some(record) = s.doc().ok().and_then(|st| st.doc.node(*root).and_then(|n| n.extras().logo_show.clone())) else { continue };
        let (options, next) = options_from(p, &record, C)?;
        let points: Vec<Vec<vectorcraft_logoshow::Point>> =
            next.outlines.iter().map(|l| l.iter().map(|&[x, y]| vectorcraft_logoshow::Point::new(x, y)).collect()).collect();
        let Some(show) = vectorcraft_logoshow::build(&points, &options) else { continue };
        let dims = if next.dimensions { measured(s, &show)? } else { Vec::new() };
        plans.push((*root, record.dimension_ids.iter().map(|id| NodeId(*id)).collect(), dims));
    }
    let parent = s.doc()?.target_parent()?;
    let mut changed = 0;
    let mut last = None;
    s.edit("Update Logo Construction", |d, sel| {
        let mut new_sel = Vec::new();
        for root in &roots {
            let (id, n) = super::pathops::replace_leaves(d, *root, |_, l| {
                let record = l.extras().logo_show.clone()?;
                let (options, next) = options_from(p, &record, C).ok()?;
                let points: Vec<Vec<vectorcraft_logoshow::Point>> = next
                    .outlines
                    .iter()
                    .map(|l| l.iter().map(|&[x, y]| vectorcraft_logoshow::Point::new(x, y)).collect())
                    .collect();
                let show = vectorcraft_logoshow::build(&points, &options)?;
                let subs = sheet(&show);
                if subs.is_empty() {
                    return None;
                }
                let mut node = l.clone();
                let NodeKind::Path { path: outline, .. } = &mut node.kind else { return None };
                *outline = PathData::new(subs);
                node.extras_mut().logo_show = Some(Box::new(next));
                changed += 1;
                Some(node)
            })?;
            if n > 0 {
                // The old dimensions go and the new ones are drawn, in the same undo step.
                if let Some((_, old, dims)) = plans.iter().find(|(plan_root, _, _)| plan_root == root) {
                    for old in old {
                        if d.node(*old).is_some() {
                            let _ = d.remove(*old);
                        }
                    }
                    let mut ids = Vec::new();
                    for dim in dims.clone() {
                        ids.push(super::dimension::insert(d, parent, dim)?.0);
                    }
                    if let Some(node) = d.node_mut(id)
                        && let Some(record) = node.extras_mut().logo_show.as_mut()
                    {
                        record.dimension_ids = ids;
                    }
                }
                new_sel.push(id);
                last = Some(id);
            }
        }
        sel.set(new_sel.iter().copied());
        Ok(new_sel)
    })?;
    if changed == 0 {
        return Err(bad(C, "no logo show in the selection: select the sheet logo.show drew"));
    }
    let record = s
        .doc()
        .ok()
        .and_then(|st| last.and_then(|id| st.doc.node(id).and_then(|n| n.extras().logo_show.clone())));
    let (grid, circles, dimensions) = record.as_ref().map_or((0, 0, 0), |r| {
        let options = options_of(r);
        let points: Vec<Vec<vectorcraft_logoshow::Point>> = r
            .outlines
            .iter()
            .map(|l| l.iter().map(|&[x, y]| vectorcraft_logoshow::Point::new(x, y)).collect())
            .collect();
        match vectorcraft_logoshow::build(&points, &options) {
            Some(show) => (show.grid.len(), show.circles.len(), show.dimensions.len()),
            None => (0, 0, 0),
        }
    });
    Ok(json!({
        "id": last.map_or(Value::Null, |id| json!(id.0)),
        "grid": grid,
        "circles": circles,
        "dimensions": dimensions,
    }))
}

/// The numbers the selected show was drawn with, for the panel to open on.
fn info(s: &mut Session, _p: &Value) -> Result<Value> {
    let roots = super::edit::selected_roots(s)?;
    let doc = s.doc()?;
    for id in roots {
        let Some(node) = doc.doc.node(id) else { continue };
        let Some(rec) = node.extras().logo_show.as_deref() else { continue };
        return Ok(json!({
            "show": true,
            "id": id.0,
            "grid": rec.grid,
            "circles": rec.circles,
            "dimensions": rec.dimensions,
            "clearSpace": rec.clear_space,
            "clearFraction": rec.clear_fraction,
            "weight": rec.weight,
            "divisions": rec.divisions,
        }));
    }
    Ok(json!({ "show": false }))
}
