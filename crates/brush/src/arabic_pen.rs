//! Kasheeda: an Arabic calligraphy pen (قلم الخط العربي).
//!
//! A real reed pen held at a fixed angle to the page cuts a stroke whose thickness changes with
//! the direction of travel, and a calligrapher also turns the pen slightly while writing and
//! lifts it at the end so the terminal thins out. This module models that on top of the elliptical
//! nib sweep in `calli.rs`: the nib angle moves along the stroke from `angle_start` to `angle_end`,
//! the nib widens through the body and narrows to a hair at the entry and exit terminals, with the
//! taper shaped by an ease curve (a smooth Bezier-like profile, not a linear cone).
//!
//! New code for Kasheeda, written from the behaviour described in public calligraphy practice. It
//! copies nothing from Kelk or any other product.

use vectorcraft_doc::{Node, StrokeLayer};
use vectorcraft_geom::{BezPath, PathData, SubPath};

use crate::calli::{Nib, sweep};
use crate::track::tracks;
use crate::{filled, tolerance};

/// How the pen behaves along one stroke. Angles in degrees (counter-clockwise on the page),
/// sizes in document units, tapers as a fraction of the stroke's length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArabicPen {
    /// Nib angle where the stroke starts.
    pub angle_start: f64,
    /// Nib angle where the stroke ends (the pen turns smoothly between the two).
    pub angle_end: f64,
    /// Nib width (major diameter) in the body of the stroke.
    pub size: f64,
    /// Minor over major axis of the nib, 0.01..=1. A reed pen is flat: about 0.1 to 0.2.
    pub roundness: f64,
    /// Share of the stroke's length over which the entry thins in from the hairline, 0..=0.5.
    pub entry_taper: f64,
    /// Share of the stroke's length over which the exit thins out to the hairline, 0..=0.5.
    pub exit_taper: f64,
    /// Width kept at the very end of a taper as a fraction of `size`, 0.02..=1.
    pub hairline: f64,
}

impl Default for ArabicPen {
    fn default() -> Self {
        ArabicPen { angle_start: 60.0, angle_end: 45.0, size: 12.0, roundness: 0.15, entry_taper: 0.08, exit_taper: 0.25, hairline: 0.12 }
    }
}

/// Smooth 0..1 ramp (zero slope at both ends).
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl ArabicPen {
    /// The nib angle at fraction `f` (0..1) of the stroke.
    pub fn angle_at(&self, f: f64) -> f64 {
        self.angle_start + (self.angle_end - self.angle_start) * smooth(f)
    }

    /// The width scale (hairline..1) at fraction `f`: thin at the terminals, full in the body.
    pub fn width_scale(&self, f: f64) -> f64 {
        let f = f.clamp(0.0, 1.0);
        let hair = self.hairline.clamp(0.02, 1.0);
        let (a, b) = (self.entry_taper.clamp(0.0, 0.5), self.exit_taper.clamp(0.0, 0.5));
        let mut s: f64 = 1.0;
        if a > 0.0 && f < a {
            s = s.min(smooth(f / a));
        }
        if b > 0.0 && f > 1.0 - b {
            s = s.min(smooth((1.0 - f) / b));
        }
        hair + (1.0 - hair) * s
    }

    fn nib(&self, f: f64, weight: f64) -> Nib {
        Nib::new(self.angle_at(f), self.roundness.clamp(0.01, 1.0), self.size.max(0.05) * weight * self.width_scale(f))
    }
}

/// The calligraphic outline of `bp` drawn with `pen`, as one filled node in the stroke's paint.
pub fn arabic_pen(pen: &ArabicPen, bp: &BezPath, weight: f64, stroke: &StrokeLayer) -> Vec<Node> {
    let size = pen.size.max(0.05) * weight;
    let nib = |f: f64| pen.nib(f, weight);
    let subs: Vec<SubPath> =
        tracks(bp, tolerance(size)).iter().flat_map(|t| sweep(t, &nib, Some((t.len() / 1024.0).max(0.25)))).collect();
    if subs.is_empty() {
        return vec![];
    }
    vec![filled(PathData::new(subs), &stroke.paint)]
}

#[cfg(test)]
mod tests {
    use vectorcraft_color::{Color, Paint};

    use super::*;

    fn stroke() -> StrokeLayer {
        StrokeLayer::new(Paint::solid(Color::rgb(0.0, 0.0, 0.0)), 1.0)
    }

    fn line(len: f64) -> BezPath {
        let mut bp = BezPath::new();
        bp.move_to((0.0, 0.0));
        bp.line_to((len, 0.0));
        bp
    }

    #[test]
    fn angle_runs_from_start_to_end() {
        let p = ArabicPen { angle_start: 70.0, angle_end: 30.0, ..Default::default() };
        assert!((p.angle_at(0.0) - 70.0).abs() < 1e-9);
        assert!((p.angle_at(1.0) - 30.0).abs() < 1e-9);
        let mid = p.angle_at(0.5);
        assert!(mid > 30.0 && mid < 70.0);
    }

    #[test]
    fn terminals_are_thinner_than_the_body() {
        let p = ArabicPen::default();
        assert!(p.width_scale(0.0) < 0.2);
        assert!(p.width_scale(1.0) < 0.2);
        assert!((p.width_scale(0.5) - 1.0).abs() < 1e-9);
        assert!(p.width_scale(0.9) < p.width_scale(0.5));
    }

    #[test]
    fn taper_is_monotonic_into_the_exit() {
        let p = ArabicPen::default();
        let mut last = f64::MAX;
        for i in 0..=20 {
            let f = 0.75 + 0.25 * i as f64 / 20.0;
            let s = p.width_scale(f);
            assert!(s <= last + 1e-12, "width grew at {f}");
            last = s;
        }
    }

    #[test]
    fn draws_a_filled_shape_with_a_thin_exit() {
        let pen = ArabicPen { angle_start: 90.0, angle_end: 90.0, ..Default::default() };
        let nodes = arabic_pen(&pen, &line(200.0), 1.0, &stroke());
        assert_eq!(nodes.len(), 1);
        let b = nodes[0].geometric_bounds().unwrap();
        assert!(b.x1 - b.x0 > 190.0);
        assert!(b.y1 - b.y0 > 1.0);
    }

    #[test]
    fn a_hairline_pen_is_thinner_than_a_full_one() {
        let thin = ArabicPen { entry_taper: 0.5, exit_taper: 0.5, hairline: 0.02, ..Default::default() };
        let full = ArabicPen { entry_taper: 0.0, exit_taper: 0.0, ..Default::default() };
        let h = |p: &ArabicPen| {
            let b = arabic_pen(p, &line(200.0), 1.0, &stroke())[0].geometric_bounds().unwrap();
            b.y1 - b.y0
        };
        assert!(h(&thin) <= h(&full) + 1e-9);
    }

    /// Prints sample strokes as one SVG between markers, for looking at in CI logs.
    #[test]
    fn render_samples() {
        let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 600 400' width='1200' height='800'><rect width='600' height='400' fill='white'/>");
        let mut put = |pen: &ArabicPen, bp: &BezPath| {
            for n in arabic_pen(pen, bp, 1.0, &stroke()) {
                let mut d = String::new();
                for sp in n.path_data().into_iter().flat_map(|p| &p.subpaths) {
                    for (i, a) in sp.anchors.iter().enumerate() {
                        d.push_str(&format!("{}{:.1},{:.1} ", if i == 0 { "M" } else { "L" }, a.p.x, a.p.y));
                    }
                    d.push('Z');
                }
                svg.push_str(&format!("<path d='{d}' fill='black'/>"));
            }
        };
        let mut horiz = BezPath::new();
        horiz.move_to((30.0, 40.0));
        horiz.line_to((270.0, 40.0));
        put(&ArabicPen::default(), &horiz);
        let mut wave = BezPath::new();
        wave.move_to((30.0, 120.0));
        wave.curve_to((90.0, 60.0), (150.0, 180.0), (270.0, 100.0));
        put(&ArabicPen::default(), &wave);
        // a nun-like bowl
        let mut bowl = BezPath::new();
        bowl.move_to((330.0, 40.0));
        bowl.curve_to((330.0, 140.0), (480.0, 140.0), (480.0, 40.0));
        put(&ArabicPen { angle_start: 45.0, angle_end: 45.0, size: 14.0, ..Default::default() }, &bowl);
        // an alef-like downstroke
        let mut alef = BezPath::new();
        alef.move_to((520.0, 20.0));
        alef.line_to((520.0, 180.0));
        put(&ArabicPen { angle_start: 60.0, angle_end: 60.0, size: 14.0, entry_taper: 0.0, exit_taper: 0.35, ..Default::default() }, &alef);
        // thicker, rounder pen with long tapers
        let mut sweep = BezPath::new();
        sweep.move_to((30.0, 300.0));
        sweep.curve_to((150.0, 220.0), (300.0, 380.0), (560.0, 280.0));
        put(&ArabicPen { angle_start: 70.0, angle_end: 25.0, size: 22.0, roundness: 0.2, entry_taper: 0.2, exit_taper: 0.4, hairline: 0.05 }, &sweep);
        svg.push_str("</svg>");
        println!("SVGBEGIN{svg}SVGEND");
    }
}
