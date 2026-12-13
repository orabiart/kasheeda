//! Clean outline nodes from a swept contour.
//!
//! A sweep emits its outline as a dense polyline, a point every fraction of a point. What a
//! designer edits is the same outline as few smooth nodes, and what keeps it tied to the pen is
//! where each node came from: a [`TaggedContour`] carries the pen parameter and the nib edge of
//! every vertex, so a node is bound to `f` (the fraction of the track's length) rather than to a
//! spine node id, and that binding survives a change of the pen's parameters.
//!
//! The nodes an outline must keep are where the nib's edge changes (an edge gives way to a cap and
//! back) and its corners. Between them each span is refitted with [`fit_cubics_through`], which
//! takes the tangents at both ends, so neighbouring spans meet smoothly.

use kurbo::{CubicBez, ParamCurve, Point, Vec2};
use vectorcraft_geom::{Anchor, AnchorKind, PathData, SubPath};
use vectorcraft_pathops::fit_cubics_through;

use crate::{Role, TaggedContour, VTag};

/// A turn sharper than this, in degrees, keeps a node.
pub const CORNER_DEG: f64 = 35.0;

/// One node of a fitted outline: where it is, why it is there, and where it came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutlineNode {
    pub p: Point,
    pub h_in: Vec2,
    pub h_out: Vec2,
    pub kind: AnchorKind,
    /// The edge it sits on; a node the fitter added keeps the edge its span starts from.
    pub role: Role,
    /// The pen parameter it came from: the fraction of the track's length, 0..1.
    pub f: f64,
    /// A node the outline must keep (an edge change or a corner); the others are the fitter's.
    pub hard: bool,
}

impl OutlineNode {
    /// The anchor this node stands for, with its handles as points.
    pub fn anchor(&self) -> Anchor {
        Anchor { p: self.p, h_in: self.p + self.h_in, h_out: self.p + self.h_out, kind: self.kind }
    }
}

/// The fitted nodes of one swept contour, in path order.
pub fn fit_contour(c: &TaggedContour, tol: f64) -> Vec<OutlineNode> {
    let n = c.poly.len();
    if n < 2 || c.tags.len() != n {
        return Vec::new();
    }
    let (s, len) = arclength(&c.poly, c.closed);
    if len <= 0.0 {
        return Vec::new();
    }
    let tan = tangents(&c.poly, c.closed);
    let hard = hard_vertices(c, &tan);
    let spans: Vec<(usize, usize)> = if c.closed {
        (0..hard.len()).map(|k| (hard[k], hard[(k + 1) % hard.len()])).collect()
    } else {
        hard.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let mut nodes: Vec<OutlineNode> = Vec::new();
    for (a, b) in spans {
        let (pts, ss) = span(&c.poly, &s, a, b);
        if pts.len() < 2 {
            continue;
        }
        let cubics = fit_cubics_through(&pts, tan[a], tan[b], tol);
        if cubics.is_empty() {
            continue;
        }
        if nodes.is_empty() {
            nodes.push(OutlineNode {
                p: cubics[0].p0,
                h_in: Vec2::ZERO,
                h_out: Vec2::ZERO,
                kind: AnchorKind::Corner,
                role: c.tags[a].role,
                f: c.tags[a].f,
                hard: true,
            });
        }
        for (i, cubic) in cubics.iter().enumerate() {
            if let Some(last) = nodes.last_mut() {
                last.h_out = cubic.p1 - cubic.p0;
            }
            let ends_span = i + 1 == cubics.len();
            nodes.push(OutlineNode {
                p: cubic.p3,
                h_in: cubic.p2 - cubic.p3,
                h_out: Vec2::ZERO,
                kind: if ends_span { AnchorKind::Corner } else { AnchorKind::Smooth },
                role: if ends_span { c.tags[b].role } else { c.tags[a].role },
                f: if ends_span { c.tags[b].f } else { f_near(&pts, &c.tags, a, cubic.p3) },
                hard: ends_span,
            });
        }
    }
    if c.closed && nodes.len() > 2 {
        // The last span ends where the first began: one node, not two.
        let last = nodes.pop().unwrap();
        if let Some(first) = nodes.first_mut() {
            first.h_in = last.h_in;
            if (first.p - last.p).hypot() > 1e-9 {
                nodes.push(last);
            }
        }
    }
    smooth_handles(&mut nodes);
    nodes
}

/// The fitted nodes of every contour, as a path.
pub fn fit_contours(contours: &[TaggedContour], tol: f64) -> PathData {
    let mut subpaths = Vec::new();
    for c in contours {
        let nodes = fit_contour(c, tol);
        if nodes.len() >= 2 {
            subpaths.push(SubPath::new(nodes.iter().map(OutlineNode::anchor).collect(), c.closed));
        }
    }
    PathData::new(subpaths)
}

/// Cumulative arclength at each vertex, and the contour's length (the closing segment included).
fn arclength(poly: &[Point], closed: bool) -> (Vec<f64>, f64) {
    let mut s = Vec::with_capacity(poly.len());
    s.push(0.0);
    for i in 1..poly.len() {
        s.push(s[i - 1] + poly[i].distance(poly[i - 1]));
    }
    let mut len = *s.last().unwrap_or(&0.0);
    if closed && poly.len() > 1 {
        len += poly[0].distance(poly[poly.len() - 1]);
    }
    (s, len)
}

/// Unit tangent at each vertex, from its neighbours.
fn tangents(poly: &[Point], closed: bool) -> Vec<Vec2> {
    let n = poly.len();
    let at = |i: isize| -> Point {
        let j = if closed { ((i % n as isize) + n as isize) % n as isize } else { i.clamp(0, n as isize - 1) };
        poly[j as usize]
    };
    (0..n)
        .map(|i| {
            let d = at(i as isize + 1) - at(i as isize - 1);
            let l = d.hypot();
            if l > 1e-12 { d / l } else { Vec2::new(1.0, 0.0) }
        })
        .collect()
}

/// The vertices the outline must keep: where the nib's edge changes, and corners (the weaker of
/// two neighbouring candidates dropped, so one corner gives one node).
fn hard_vertices(c: &TaggedContour, tan: &[Vec2]) -> Vec<usize> {
    let n = c.poly.len();
    let mut hard: Vec<usize> = (0..n)
        .filter(|&i| {
            let prev = if i == 0 {
                if c.closed { n - 1 } else { 0 }
            } else {
                i - 1
            };
            c.tags[i].role != c.tags[prev].role
        })
        .collect();
    let mut corners: Vec<(usize, f64)> = (0..n)
        .filter_map(|i| {
            let turn = turn_deg(tan[i], tan[(i + 1) % n]);
            (turn >= CORNER_DEG).then_some((i, turn))
        })
        .collect();
    corners.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut kept: Vec<usize> = Vec::new();
    for (i, _) in corners {
        let near = |k: &usize| {
            let d = k.abs_diff(i);
            d.min(n - d) <= 2
        };
        if !kept.iter().any(near) {
            kept.push(i);
        }
    }
    hard.extend(kept);
    hard.sort_unstable();
    hard.dedup();
    if hard.is_empty() {
        hard.push(0);
    }
    hard
}

fn turn_deg(a: Vec2, b: Vec2) -> f64 {
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The vertices of the span from `a` to `b` (wrapping when closed), with their arclengths.
fn span(poly: &[Point], s: &[f64], a: usize, b: usize) -> (Vec<Point>, Vec<f64>) {
    if a < b {
        (poly[a..=b].to_vec(), s[a..=b].to_vec())
    } else {
        let mut pts: Vec<Point> = poly[a..].to_vec();
        pts.extend_from_slice(&poly[..=b]);
        let mut ss: Vec<f64> = s[a..].to_vec();
        ss.extend_from_slice(&s[..=b]);
        (pts, ss)
    }
}

/// The pen parameter of the span vertex nearest `p`, for a node the fitter added.
fn f_near(pts: &[Point], tags: &[VTag], a: usize, p: Point) -> f64 {
    let mut best = (f64::MAX, 0);
    for (i, q) in pts.iter().enumerate() {
        let d = q.distance_squared(p);
        if d < best.0 {
            best = (d, i);
        }
    }
    tags[(a + best.1).min(tags.len() - 1)].f
}

/// Make each smooth node's handles collinear and of one length, as a smooth anchor wants.
fn smooth_handles(nodes: &mut [OutlineNode]) {
    for node in nodes.iter_mut() {
        if node.hard || node.kind != AnchorKind::Smooth {
            continue;
        }
        let (a, b) = (node.h_in, node.h_out);
        let (la, lb) = (a.hypot(), b.hypot());
        if la <= 1e-12 || lb <= 1e-12 {
            continue;
        }
        let l = (la + lb) / 2.0;
        node.h_in = a / la * l;
        node.h_out = b / lb * l;
    }
}

/// Where a cubic turns in x or y, as fractions of its own parameter (its extreme points).
pub fn extrema(c: &CubicBez) -> Vec<f64> {
    let steps = 32;
    let mut out = Vec::new();
    let mut prev = c.eval(0.0);
    let mut last = Vec2::ZERO;
    for k in 2..=steps {
        let t = k as f64 / steps as f64;
        let p = c.eval(t);
        let d = p - prev;
        if d.x.signum() != last.x.signum() || d.y.signum() != last.y.signum() {
            out.push(t - 0.5 / steps as f64);
        }
        last = d;
        prev = p;
    }
    out
}

#[cfg(test)]
mod tests {
    use kurbo::{ParamCurveNearest, Shape};
    use vectorcraft_color::{Color, Paint};
    use vectorcraft_doc::StrokeLayer;
    use vectorcraft_geom::BezPath;

    use super::*;
    use crate::arabic_pen::arabic_pen_tagged;
    use crate::ArabicPen;

    fn stroke() -> StrokeLayer {
        StrokeLayer::new(Paint::solid(Color::rgb(0.0, 0.0, 0.0)), 1.0)
    }

    fn line(len: f64) -> BezPath {
        let mut bp = BezPath::new();
        bp.move_to((0.0, 0.0));
        bp.line_to((len, 0.0));
        bp
    }

    fn cubics_of(nodes: &[OutlineNode]) -> Vec<CubicBez> {
        nodes
            .windows(2)
            .map(|w| CubicBez::new(w[0].p, w[0].p + w[0].h_out, w[1].p + w[1].h_in, w[1].p))
            .collect()
    }

    #[test]
    fn a_swept_line_fits_with_few_nodes() {
        let pen = ArabicPen::default();
        let contours = arabic_pen_tagged(&pen, &line(200.0), 1.0, &stroke());
        assert_eq!(contours.len(), 1);
        let c = &contours[0];
        let nodes = fit_contour(c, 0.25);
        assert!(nodes.len() >= 4, "an outlined stroke keeps at least its edges and caps: {}", nodes.len());
        assert!(
            nodes.len() * 4 < c.poly.len(),
            "the fit is far coarser than the swept polyline: {} nodes for {} vertices",
            nodes.len(),
            c.poly.len()
        );
        // The fitted curve stays within tolerance of the swept outline.
        let cubics = cubics_of(&nodes);
        for p in &c.poly {
            let d = cubics
                .iter()
                .map(|k| k.nearest(*p, 1e-6).distance_sq)
                .fold(f64::MAX, f64::min)
                .sqrt();
            assert!(d <= 0.5, "a swept vertex is {d} from the fitted curve at {p:?}");
        }
    }

    #[test]
    fn hard_nodes_keep_the_pen_parameter_and_edge() {
        let pen = ArabicPen::default();
        let c = &arabic_pen_tagged(&pen, &line(200.0), 1.0, &stroke())[0];
        let nodes = fit_contour(c, 0.25);
        let hard: Vec<&OutlineNode> = nodes.iter().filter(|n| n.hard).collect();
        assert!(hard.len() >= 2, "the edges' ends are hard nodes");
        for n in &hard {
            assert!((0.0..=1.0).contains(&n.f), "f is a fraction of the track: {}", n.f);
        }
        let roles: Vec<Role> = hard.iter().map(|n| n.role).collect();
        assert!(
            roles.contains(&Role::EntryCap) || roles.contains(&Role::ExitCap) || roles.contains(&Role::Left),
            "the hard nodes name their edge: {roles:?}"
        );
    }

    #[test]
    fn the_fitted_path_bounds_the_swept_outline() {
        let pen = ArabicPen::default();
        let c = &arabic_pen_tagged(&pen, &line(200.0), 1.0, &stroke())[0];
        let path = fit_contours(std::slice::from_ref(c), 0.25);
        assert_eq!(path.subpaths.len(), 1);
        let b = path.to_bezpath().bounding_box();
        assert!(b.width() > 190.0, "the outline runs the whole line: {b:?}");
        assert!(b.height() > 1.0, "and it has the nib's thickness: {b:?}");
    }
}
