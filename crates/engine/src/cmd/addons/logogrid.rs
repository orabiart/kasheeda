//! Logo Grid (`addon.logogrid.*`), a built-in add-on: the construction grid of a logo, drawn above
//! the selection on a layer of its own, one sublayer per grid, with the artwork left as it was.
//! [`DRAW`] draws the bounds and centre lines, the clear space, a modular grid, alignment lines at
//! the anchors, the extensions of the straight edges and the axes the logo is symmetric about;
//! [`CLEAR`] takes the grid away again; [`SCAN`] reads what the grid would be built from.
//!
//! It ports the LogoGrid panel for Illustrator (Midad, v1.2), which a designer runs on a logo to
//! see the geometry it follows. Its panel (Object › Plug-ins › Logo Grid) is the UI's.

mod scan;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use serde_json::{Value, json};
use vectorcraft_color::{Color, Paint};
use vectorcraft_doc::{Appearance, Dash, Document, Node, NodeId, NodeKind};
use vectorcraft_geom::{FillRule, PathData, Point, Rect, SubPath};

use super::super::layer::make_layer;
use super::super::newart::NewArt;
use super::super::{CommandSpec, bad, cmd, has_selection, number_or, str_param, switch_or};
use crate::{EngineError, Result, Session};

/// Draws the grid on the selection.
pub const DRAW: &str = "addon.logogrid.draw";
/// Takes the grid away.
pub const CLEAR: &str = "addon.logogrid.clear";
/// Reads what the grid would be built from, changing nothing.
pub const SCAN: &str = "addon.logogrid.scan";

/// The layer the grid goes on. A draw replaces a layer of this name, and so a grid an earlier
/// draw left.
pub const LAYER: &str = "شبكة الشعار";
/// The name the Illustrator panel gives its grid layer, replaced as well, so a logo grid drawn
/// there before the file was opened here is replaced rather than doubled.
const LEGACY_LAYER: &str = "Logo Grid";

/// The most lines one grid draws, so a dense logo cannot make a document of a million paths.
const MAX_LINES: usize = 4000;
/// The most points the alignment lines and the symmetry check read.
const MAX_POINTS: usize = 20_000;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "addon.logogrid.draw",
            "Logo Grid…",
            ["Object", "Plug-ins", "Logo Grid"],
            None,
            "{preset?: \"presentation\"|\"geometry\"|\"arabic\"|\"kufi\"|\"qa\"|\"all\" (\"presentation\": the grids the panel's presets turn on, as the LogoGrid panel sets them; a key given below wins over the preset), bounds?: bool (the box round the selection and its centre lines), clearspace?: bool (the box round the box, `clearPct` away), modular?: bool (a grid of `divisions` across the selection's longer side), align?: bool (a line at every anchor's x and y), straight?: bool (each straight edge continued across the grid's area), symmetry?: bool (the vertical and the horizontal axis the selection mirrors about, when 90% of its anchors do), clearPct?: 5..100 (25), divisions?: 2..200 (20), margin?: 0..100 (15: how far past the selection the lines run, as a share of its longer side; the clear space pushes it out further when it is larger), stroke?: pt 0..1000 (0: a weight scaled to the logo's size, 0.25 to 2 pt), theme?: \"color\"|\"mono\"|\"white\" (\"color\": a colour per grid), replace?: bool (true: a layer of the same name is replaced), name?: the layer's name (شبكة الشعار)} draw the logo's construction grid on a new layer above the artwork, one sublayer per grid, as dashed lines with no fill, and make it the current layer; the selection and the artwork are left as they were, one undo step. At most 4000 lines. An error with nothing selected (\"nothing selected\") or a selection with no size → {layer, lines, points, sym: the axes found (\"V\", \"H\", \"VH\" or \"\")}",
            has_selection,
            draw
        ),
        cmd!(
            "addon.logogrid.clear",
            "Clear Logo Grid",
            ["Object", "Plug-ins", "Logo Grid"],
            None,
            "{} remove the grid layers draw leaves (شبكة الشعار and the Illustrator panel's Logo Grid) with what they hold, one undo step → {removed: the layers removed}",
            has_selection_or_grid,
            clear
        ),
        cmd!(
            query "addon.logogrid.scan",
            "Scan Logo Geometry",
            ["Object", "Plug-ins", "Logo Grid"],
            None,
            "{} what addon.logogrid.draw builds its grid from, changing nothing: the selection's bounds, how many anchor points and straight edges it has, and the axes it is symmetric about → {points, edges, bounds: {x0, y0, x1, y1, width, height}, sym}",
            has_selection,
            scan_selection
        ),
    ]
}

/// Enabled when there is a document: the grid of the last draw can be cleared with nothing
/// selected.
fn has_selection_or_grid(s: &Session) -> std::result::Result<(), String> {
    super::super::has_doc(s)
}

/// The grids a draw turns on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Grids {
    bounds: bool,
    clearspace: bool,
    modular: bool,
    align: bool,
    straight: bool,
    symmetry: bool,
}

/// The panel's presets, which turn a set of grids on as the Illustrator panel's do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preset {
    Presentation,
    Geometry,
    Arabic,
    Kufi,
    Qa,
    All,
}

impl Preset {
    fn named(name: &str) -> Option<Self> {
        match name {
            "presentation" => Some(Self::Presentation),
            "geometry" => Some(Self::Geometry),
            "arabic" => Some(Self::Arabic),
            "kufi" => Some(Self::Kufi),
            "qa" => Some(Self::Qa),
            "all" => Some(Self::All),
            _ => None,
        }
    }

    /// The grids the preset turns on (the Illustrator panel's table, without the grids this
    /// add-on does not draw yet).
    fn grids(self) -> Grids {
        let none = Grids::default();
        match self {
            // presentation: circles, intersections, align, straight, bounds, symmetry.
            Self::Presentation => Grids { bounds: true, align: true, straight: true, symmetry: true, ..none },
            // geometry: the same plus the golden circles and the clear space.
            Self::Geometry => Grids { bounds: true, clearspace: true, align: true, straight: true, symmetry: true, ..none },
            // arabic: the Arabic tools, the circles, the bounds, the symmetry axis.
            Self::Arabic => Grids { bounds: true, symmetry: true, ..none },
            // kufi: the Kufic grid, align, straight, bounds.
            Self::Kufi => Grids { bounds: true, align: true, straight: true, ..none },
            // qa: the handles, the QA flags, align, bounds, the circles.
            Self::Qa => Grids { bounds: true, align: true, ..none },
            Self::All => Grids { bounds: true, clearspace: true, modular: true, align: true, straight: true, symmetry: true },
        }
    }
}

/// How the lines are painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Theme {
    #[default]
    Color,
    Mono,
    White,
}

impl Theme {
    fn named(name: &str) -> Option<Self> {
        match name {
            "color" => Some(Self::Color),
            "mono" => Some(Self::Mono),
            "white" => Some(Self::White),
            _ => None,
        }
    }
}

/// The colours of the grids, as the Illustrator panel picks them.
struct Palette {
    black: Color,
    gray: Color,
    green: Color,
    cyan: Color,
}

impl Palette {
    fn of(theme: Theme) -> Self {
        match theme {
            Theme::Color => {
                Self { black: Color::rgb8(0, 0, 0), gray: Color::rgb8(130, 130, 130), green: Color::rgb8(0, 170, 90), cyan: Color::rgb8(0, 190, 220) }
            }
            Theme::Mono => {
                let ink = Color::rgb8(60, 60, 60);
                Self { black: ink, gray: ink, green: ink, cyan: ink }
            }
            Theme::White => {
                let ink = Color::rgb8(255, 255, 255);
                Self { black: ink, gray: ink, green: ink, cyan: ink }
            }
        }
    }
}

/// What one draw was asked for.
struct Opts {
    grids: Grids,
    clear_pct: f64,
    divisions: u32,
    margin: f64,
    stroke: f64,
    theme: Theme,
    replace: bool,
    name: String,
}

impl Opts {
    fn parse(p: &Value) -> Result<Self> {
        let preset = match p.get("preset").filter(|v| !v.is_null()) {
            Some(Value::String(s)) => Preset::named(s).ok_or_else(|| bad(DRAW, format!("unknown preset `{s}`")))?,
            Some(_) => return Err(bad(DRAW, "`preset` must be a string")),
            None => Preset::Presentation,
        };
        let mut grids = preset.grids();
        // A key given wins over the preset, on and off.
        for (key, on) in [
            ("bounds", &mut grids.bounds),
            ("clearspace", &mut grids.clearspace),
            ("modular", &mut grids.modular),
            ("align", &mut grids.align),
            ("straight", &mut grids.straight),
            ("symmetry", &mut grids.symmetry),
        ] {
            if p.get(key).is_some_and(|v| !v.is_null()) {
                *on = switch_or(p, key, *on, DRAW)?;
            }
        }
        let clear_pct = number_or(p, "clearPct", 25.0, DRAW)?;
        if !(5.0..=100.0).contains(&clear_pct) {
            return Err(bad(DRAW, "`clearPct` must be 5 to 100"));
        }
        let divisions = number_or(p, "divisions", 20.0, DRAW)?;
        if !(2.0..=200.0).contains(&divisions) {
            return Err(bad(DRAW, "`divisions` must be 2 to 200"));
        }
        let margin = number_or(p, "margin", 15.0, DRAW)?;
        if !(0.0..=100.0).contains(&margin) {
            return Err(bad(DRAW, "`margin` must be 0 to 100"));
        }
        let stroke = number_or(p, "stroke", 0.0, DRAW)?;
        if !(0.0..=1000.0).contains(&stroke) {
            return Err(bad(DRAW, "`stroke` must be 0 to 1000"));
        }
        let theme = match p.get("theme").filter(|v| !v.is_null()) {
            Some(Value::String(s)) => Theme::named(s).ok_or_else(|| bad(DRAW, format!("unknown theme `{s}`")))?,
            Some(_) => return Err(bad(DRAW, "`theme` must be a string")),
            None => Theme::Color,
        };
        let replace = switch_or(p, "replace", true, DRAW)?;
        let name = str_param(p, "name").filter(|n| !n.trim().is_empty()).unwrap_or(LAYER).to_string();
        Ok(Self { grids, clear_pct, divisions: divisions.round() as u32, margin, stroke, theme, replace, name })
    }
}

/// The area the lines run across: the selection's box grown by `margin`, and by the clear space
/// when that is wider.
fn grid_area(bounds: Rect, clear: f64, margin: f64) -> Rect {
    let md = bounds.width().max(bounds.height());
    let m = (md * margin / 100.0).max(clear * 1.15);
    Rect::new(bounds.x0 - m, bounds.y0 - m, bounds.x1 + m, bounds.y1 + m)
}

/// The stretch of the line through `at` along `dir` that lies in `area`, or none when it misses.
fn clip_line(at: Point, dir: Point, area: Rect) -> Option<(Point, Point)> {
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p, d, lo, hi) in [(at.x, dir.x, area.x0, area.x1), (at.y, dir.y, area.y0, area.y1)] {
        if d.abs() < 1e-12 {
            if p < lo || p > hi {
                return None;
            }
            continue;
        }
        let (a, b) = ((lo - p) / d, (hi - p) / d);
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        t0 = t0.max(a);
        t1 = t1.min(b);
    }
    if !(t0 < t1) {
        return None;
    }
    Some((Point::new(at.x + dir.x * t0, at.y + dir.y * t0), Point::new(at.x + dir.x * t1, at.y + dir.y * t1)))
}

/// Draws one path with the given look into `parent`.
fn add_path(d: &mut Document, parent: NodeId, path: PathData, look: &NewArt) -> Result<NodeId> {
    let kind = NodeKind::Path { path, rule: FillRule::NonZero, live: None, clipping: false, guide: false };
    let mut n = Node::new(d.alloc_id(), kind);
    look.apply(d, &mut n);
    d.insert(Some(parent), usize::MAX, n).map_err(EngineError::from)
}

/// A look for a grid line: no fill, the colour as a stroke, dashed when `dash` is given.
fn line_look(colour: Color, width: f64, dash: Option<&[f64]>) -> NewArt {
    let mut appearance = Appearance::basic(Paint::None, Paint::solid(colour), width);
    if let (Some(pattern), Some(stroke)) = (dash, appearance.stroke_mut()) {
        stroke.dash = Some(Dash { pattern: pattern.to_vec(), ..Dash::default() });
    }
    NewArt::plain(appearance)
}

/// A straight line from `a` to `b`.
fn line_path(a: Point, b: Point) -> PathData {
    PathData::new(vec![SubPath::polyline(&[a, b], false)])
}

/// A rectangle with corners `r`'s.
fn rect_path(r: Rect) -> PathData {
    let corners = [Point::new(r.x0, r.y0), Point::new(r.x1, r.y0), Point::new(r.x1, r.y1), Point::new(r.x0, r.y1)];
    PathData::new(vec![SubPath::polyline(&corners, true)])
}

/// The grid being built: the layer it goes on, the weight its lines take and how many it has
/// drawn so far.
struct Grid {
    layer: NodeId,
    width: f64,
    lines: usize,
    /// Set when [`MAX_LINES`] left lines out.
    truncated: bool,
}

impl Grid {
    /// A sublayer named `name` on the grid's layer.
    fn sub(&self, d: &mut Document, name: &str) -> Result<NodeId> {
        let node = make_layer(d, Some(name));
        d.insert(Some(self.layer), usize::MAX, node).map_err(EngineError::from)
    }

    /// Draws a line, unless the grid is full.
    fn line(&mut self, d: &mut Document, parent: NodeId, a: Point, b: Point, look: &NewArt) -> Result<()> {
        if self.lines >= MAX_LINES {
            self.truncated = true;
            return Ok(());
        }
        add_path(d, parent, line_path(a, b), look)?;
        self.lines += 1;
        Ok(())
    }

    /// Draws a rectangle, unless the grid is full.
    fn rect(&mut self, d: &mut Document, parent: NodeId, r: Rect, look: &NewArt) -> Result<()> {
        if self.lines >= MAX_LINES {
            self.truncated = true;
            return Ok(());
        }
        add_path(d, parent, rect_path(r), look)?;
        self.lines += 1;
        Ok(())
    }
}

/// The grid layers a draw replaces, and [`CLEAR`] removes.
fn grid_layers(d: &Document) -> Vec<NodeId> {
    d.layers.iter().filter(|l| l.name.as_deref() == Some(LAYER) || l.name.as_deref() == Some(LEGACY_LAYER)).map(|l| l.id).collect()
}

fn draw(s: &mut Session, p: &Value) -> Result<Value> {
    let o = Opts::parse(p)?;
    let ids = s.doc()?.selection.objects.clone();
    if ids.is_empty() {
        return Err(bad(DRAW, "nothing selected"));
    }
    let (bounds, scan) = {
        let st = s.doc()?;
        let d = &st.doc;
        let bounds = d.bounds_of(&ids, false).ok_or_else(|| bad(DRAW, "the selection has no bounds"))?;
        (bounds, scan::Scan::of(d, &ids))
    };
    let md = bounds.width().max(bounds.height());
    if !(md.is_finite() && md > 0.0) {
        return Err(bad(DRAW, "the selection has no size"));
    }
    let clear = if o.grids.clearspace { md * o.clear_pct / 100.0 } else { 0.0 };
    let area = grid_area(bounds, clear, o.margin);
    let width = if o.stroke > 0.0 { o.stroke } else { (md / 900.0).clamp(0.25, 2.0) };
    let palette = Palette::of(o.theme);
    let sym = if o.grids.symmetry { symmetric_axes(&scan.points, bounds, md) } else { String::new() };

    let name = o.name.clone();
    let grids = o.grids;
    let (layer, lines, truncated) = s.edit("Logo Grid", |d, _sel| {
        if o.replace {
            let old = grid_layers(d);
            if !old.is_empty() {
                d.remove_many(&old)?;
            }
        }
        let node = make_layer(d, Some(name.as_str()));
        let layer = d.insert(None, usize::MAX, node)?;
        let mut grid = Grid { layer, width, lines: 0, truncated: false };

        if grids.bounds {
            let sub = grid.sub(d, "حدود ومحاور المنتصف")?;
            let look = line_look(palette.black, width, Some(&[4.0, 3.0]));
            grid.rect(d, sub, bounds, &look)?;
            let cx = (bounds.x0 + bounds.x1) / 2.0;
            let cy = (bounds.y0 + bounds.y1) / 2.0;
            if let Some((a, b)) = clip_line(Point::new(cx, cy), Point::new(0.0, 1.0), area) {
                grid.line(d, sub, a, b, &look)?;
            }
            if let Some((a, b)) = clip_line(Point::new(cx, cy), Point::new(1.0, 0.0), area) {
                grid.line(d, sub, a, b, &look)?;
            }
        }
        if grids.clearspace {
            let sub = grid.sub(d, "مساحة الأمان")?;
            let look = line_look(palette.green, width, Some(&[6.0, 4.0]));
            grid.rect(d, sub, Rect::new(bounds.x0 - clear, bounds.y0 - clear, bounds.x1 + clear, bounds.y1 + clear), &look)?;
        }
        if grids.modular {
            let sub = grid.sub(d, "شبكة الوحدات")?;
            let look = line_look(palette.cyan, width, None);
            let step = md / f64::from(o.divisions);
            let first = ((area.x0 - bounds.x0) / step).ceil() as i64;
            let last = ((area.x1 - bounds.x0) / step).floor() as i64;
            for k in first..=last {
                let x = bounds.x0 + k as f64 * step;
                if let Some((a, b)) = clip_line(Point::new(x, 0.0), Point::new(0.0, 1.0), area) {
                    grid.line(d, sub, a, b, &look)?;
                }
            }
            let first = ((area.y0 - bounds.y0) / step).ceil() as i64;
            let last = ((area.y1 - bounds.y0) / step).floor() as i64;
            for k in first..=last {
                let y = bounds.y0 + k as f64 * step;
                if let Some((a, b)) = clip_line(Point::new(0.0, y), Point::new(1.0, 0.0), area) {
                    grid.line(d, sub, a, b, &look)?;
                }
            }
        }
        if grids.align {
            let sub = grid.sub(d, "محاذاة النقاط")?;
            let look = line_look(palette.gray, width, None);
            let tol = md * 0.002;
            let mut xs: Vec<f64> = vec![];
            let mut ys: Vec<f64> = vec![];
            for p in scan.points.iter().take(MAX_POINTS) {
                push_unique(&mut xs, p.x, tol);
                push_unique(&mut ys, p.y, tol);
            }
            for x in xs {
                if let Some((a, b)) = clip_line(Point::new(x, 0.0), Point::new(0.0, 1.0), area) {
                    grid.line(d, sub, a, b, &look)?;
                }
            }
            for y in ys {
                if let Some((a, b)) = clip_line(Point::new(0.0, y), Point::new(1.0, 0.0), area) {
                    grid.line(d, sub, a, b, &look)?;
                }
            }
        }
        if grids.straight {
            let sub = grid.sub(d, "امتداد الخطوط")?;
            let look = line_look(palette.gray, width, None);
            let tol = md * 0.002;
            let mut seen: Vec<(f64, f64)> = vec![];
            for (a, b) in &scan.straight {
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let len = dx.hypot(dy);
                if len < md * 0.01 {
                    continue;
                }
                // A line has no direction: an angle in 0..π and its distance from the origin name
                // it, so the two sides of one edge give one line.
                let mut angle = dy.atan2(dx);
                if angle < 0.0 {
                    angle += std::f64::consts::PI;
                }
                let offset = -a.x * angle.sin() + a.y * angle.cos();
                if seen.iter().any(|(seen_angle, seen_offset)| {
                    let mut d = (seen_angle - angle).abs();
                    if d > std::f64::consts::FRAC_PI_2 {
                        d = std::f64::consts::PI - d;
                    }
                    d < 0.0087 && (seen_offset - offset).abs() < tol
                }) {
                    continue;
                }
                seen.push((angle, offset));
                let dir = Point::new(angle.cos(), angle.sin());
                if let Some((c, d2)) = clip_line(*a, dir, area) {
                    grid.line(d, sub, c, d2, &look)?;
                }
            }
        }
        if !sym.is_empty() {
            let sub = grid.sub(d, "محور التماثل")?;
            let look = line_look(palette.green, width, Some(&[8.0, 3.0, 2.0, 3.0]));
            let cx = (bounds.x0 + bounds.x1) / 2.0;
            let cy = (bounds.y0 + bounds.y1) / 2.0;
            if sym.contains('V')
                && let Some((a, b)) = clip_line(Point::new(cx, cy), Point::new(0.0, 1.0), area)
            {
                grid.line(d, sub, a, b, &look)?;
            }
            if sym.contains('H')
                && let Some((a, b)) = clip_line(Point::new(cx, cy), Point::new(1.0, 0.0), area)
            {
                grid.line(d, sub, a, b, &look)?;
            }
        }
        Ok((layer, grid.lines, grid.truncated))
    })?;
    s.doc_mut()?.active_layer = Some(layer);
    let mut out = json!({ "layer": layer.0, "lines": lines, "points": scan.points.len(), "sym": sym });
    if truncated {
        out["truncated"] = json!(true);
    }
    Ok(out)
}

/// Adds `value` to `values` unless one is within `tol` of it.
fn push_unique(values: &mut Vec<f64>, value: f64, tol: f64) {
    if !values.iter().any(|v| (v - value).abs() < tol) {
        values.push(value);
    }
}

/// The axes the points mirror about, as `V`, `H`, `VH` or empty: the vertical and the horizontal
/// centre line, when at least nine points in ten have a partner across it.
fn symmetric_axes(points: &[Point], bounds: Rect, md: f64) -> String {
    if points.len() < 4 {
        return String::new();
    }
    let tol = md * 0.01;
    let step = tol.max(1e-9);
    let cells: BTreeSet<(i64, i64)> = points.iter().take(MAX_POINTS).map(|p| ((p.x / step).round() as i64, (p.y / step).round() as i64)).collect();
    let near = |x: f64, y: f64| {
        let (cx, cy) = ((x / step).round() as i64, (y / step).round() as i64);
        (-1..=1).any(|dx| (-1..=1).any(|dy| cells.contains(&(cx + dx, cy + dy))))
    };
    let total = points.len().min(MAX_POINTS);
    let mirrored = |vertical: bool, centre: f64| {
        points.iter().take(MAX_POINTS).filter(|p| if vertical { near(2.0 * centre - p.x, p.y) } else { near(p.x, 2.0 * centre - p.y) }).count()
    };
    let mut sym = String::new();
    if mirrored(true, (bounds.x0 + bounds.x1) / 2.0) * 10 >= total * 9 {
        sym.push('V');
    }
    if mirrored(false, (bounds.y0 + bounds.y1) / 2.0) * 10 >= total * 9 {
        sym.push('H');
    }
    sym
}

fn clear(s: &mut Session, _p: &Value) -> Result<Value> {
    let removed = s.edit("Clear Logo Grid", |d, sel| {
        let ids = grid_layers(d);
        if !ids.is_empty() {
            d.remove_many(&ids)?;
            sel.prune(d);
        }
        Ok(ids.len())
    })?;
    Ok(json!({ "removed": removed }))
}

fn scan_selection(s: &mut Session, _p: &Value) -> Result<Value> {
    let st = s.doc()?;
    let ids = st.selection.objects.clone();
    if ids.is_empty() {
        return Err(bad(SCAN, "nothing selected"));
    }
    let d = &st.doc;
    let bounds = d.bounds_of(&ids, false).ok_or_else(|| bad(SCAN, "the selection has no bounds"))?;
    let md = bounds.width().max(bounds.height());
    let s = scan::Scan::of(d, &ids);
    let sym = if md > 0.0 { symmetric_axes(&s.points, bounds, md) } else { String::new() };
    Ok(json!({
        "points": s.points.len(),
        "edges": s.straight.len(),
        "bounds": { "x0": bounds.x0, "y0": bounds.y0, "x1": bounds.x1, "y1": bounds.y1, "width": bounds.width(), "height": bounds.height() },
        "sym": sym
    }))
}
