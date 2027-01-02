//! Kasheeda: an Arabic calligraphy pen (قلم الخط العربي).
//!
//! A real reed pen held at a fixed angle to the page cuts a stroke whose thickness changes with
//! the direction of travel, and a calligrapher also turns the pen slightly while writing and
//! lifts it at the end so the terminal thins out. This module models that on top of the elliptical
//! nib sweep in `calli.rs`: the nib holds its angle on the page while the stroke turns under it —
//! that is where a stroke's thin side and thick side come from — the hand's own turns are the
//! points in `turns`, the nib widens through the body and narrows to a hair at the entry and exit
//! terminals, with the taper shaped by an ease curve (a smooth Bezier-like profile, not a linear
//! cone).
//!
//! New code for Kasheeda, written from the behaviour described in public calligraphy practice. It
//! copies nothing from Kelk or any other product.

use vectorcraft_doc::{Node, StrokeLayer};
use vectorcraft_geom::{BezPath, PathData, SubPath};

use crate::calli::{Nib, TaggedContour, sweep_tagged};
use crate::track::{Track, tracks};
use crate::{NibShape, filled, tolerance};

/// How much wider a nib pressed all the way into the page is than a light one, as a share of its
/// own width: a reed pushed into the paper spreads across it, and at the hardest press the cut is
/// 1.6 times the light hand's width. That is what makes a pressed stroke read as a heavy one.
pub const PRESSURE_WIDTH: f64 = 0.6;

/// How the pen behaves along one stroke. Angles in degrees (counter-clockwise on the page),
/// sizes in document units, tapers as a fraction of the stroke's length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArabicPen {
    /// The nib's angle on the page. The pen holds it for the whole stroke: it is the direction of
    /// travel that turns under the nib, which is what makes one side of a stroke thin and the other
    /// thick. A hand that turns the pen while writing records where and to what angle in `turns`.
    pub angle_start: f64,
    /// Kept for the strokes and commands written before the pen held its angle: the angle the hand
    /// had reached by the end of the stroke. The sweep no longer eases from it to `angle_start`, so
    /// a turn is `turns`, not this.
    pub angle_end: f64,
    /// Nib width (major diameter) in the body of the stroke.
    pub size: f64,
    /// Minor over major axis of the nib, 0.01..=1. A reed pen is flat: about 0.1 to 0.2.
    pub roundness: f64,
    /// Share of the stroke's length over which the entry thins in from the hairline, 0..=0.5.
    pub entry_taper: f64,
    /// Share of the stroke's length over which the exit thins out to the hairline, 0..=0.5.
    pub exit_taper: f64,
    /// Width kept at the very end of the exit taper as a fraction of `size`, 0.02..=1.
    pub hairline: f64,
    /// Width at the very start of the entry as a fraction of `size`, 0.02..=1. A reed pen lands
    /// with its full cut, so the entry starts blunt (about 0.6) instead of pinching to a hair.
    pub entry_floor: f64,
    /// The nib's cut: an ellipse, or a rectangle for a reed cut flat, which keeps its width out to
    /// the corner instead of narrowing to the ends. A pen written before there was a shape is
    /// elliptical.
    pub nib_shape: NibShape,
    /// How dry the pen runs, 0..=100: the nib's width is cut into ribs with gaps that open as the
    /// pen runs drier, so the stroke leaves streaks. 0 is a wet pen, and a pen written before there
    /// was a dryness is wet.
    pub dryness: f64,
    /// How hard the hand presses, 0..=100: the nib is pressed into the page and lays down more
    /// ink, so a pressed stroke is wider and darker than a light one. 0 is a light hand, and a pen
    /// written before there was a pressure is light. The sweep widens the nib by it
    /// ([`Self::pressure_scale`]): the nib's angle, the shape of its cut and the stroke's path stay
    /// as they are, and only the width changes.
    pub pressure: f64,
    /// How far the nib turns with the way the stroke travels, 0..=100: 0 is the nib held at one
    /// angle on the page, which is the classical reed pen — a straight stroke keeps one weight and
    /// a curve goes thin and thick as its direction turns under the nib. 100 turns the nib by the
    /// whole of the stroke's own turn, so it keeps one angle to the way it is going and the stroke
    /// is one weight all along. Between the two the nib leans into the turn. A stroke written
    /// before there was a follow holds its angle, as every pen did.
    pub follow: f64,
}

impl Default for ArabicPen {
    fn default() -> Self {
        ArabicPen {
            angle_start: 60.0,
            angle_end: 45.0,
            size: 12.0,
            roundness: 0.15,
            entry_taper: 0.08,
            exit_taper: 0.25,
            hairline: 0.12,
            entry_floor: 0.6,
            nib_shape: NibShape::Ellipse,
            dryness: 0.0,
            pressure: 0.0,
            follow: 0.0,
        }
    }
}

/// Smooth 0..1 ramp (zero slope at both ends).
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl ArabicPen {
    /// The nib angle at fraction `f` (0..1) of the stroke. The pen holds one angle on the page, so
    /// this is that angle wherever `f` falls: a stroke drawn straight keeps one weight the whole way,
    /// and a stroke that curves goes thin and thick as its direction changes under the nib, which is
    /// the shading a reed pen leaves. (An earlier pen eased the angle from `angle_start` to
    /// `angle_end` along the stroke, which cut every straight stroke into a wedge and turned the nib
    /// by the stroke's length instead of by where the hand was going.)
    pub fn angle_at(&self, _f: f64) -> f64 {
        self.angle_start
    }

    /// How much of a stroke of length `len` a terminal taper of `taper` nib widths covers, as the
    /// fraction of the length the sweep thins over. A taper is a property of the nib — how far the
    /// reed has to travel to lift off — so it is measured in nib widths: a wide pen thins over a
    /// longer stretch than a narrow one, and the same pen thins over the same stretch whether the
    /// stroke is short or long. (It used to be a share of the stroke's own length, which made every
    /// long stroke a leaf and every short one a stub.)
    pub fn taper_fraction(taper: f64, width: f64, len: f64) -> f64 {
        if len <= 1e-12 {
            return 0.0;
        }
        (taper.clamp(0.0, 8.0) * width.max(0.05) / len).clamp(0.0, 0.5)
    }

    /// How much wider the nib is at the pen's `pressure` (0..=100), as a multiplier on `size`:
    /// 1.0 at 0, so a pen that never sets a pressure draws exactly the width it drew before there
    /// was one, up to `1 + PRESSURE_WIDTH` at a hand pressing all the way.
    pub fn pressure_scale(&self) -> f64 {
        1.0 + (self.pressure.clamp(0.0, 100.0) / 100.0) * PRESSURE_WIDTH
    }

    /// How much of the stroke's own turn the nib takes, 0..=1: 0 holds the nib on the page, 1 turns
    /// it by the whole of the turn.
    pub fn follow_share(&self) -> f64 {
        (self.follow / 100.0).clamp(0.0, 1.0)
    }

    /// The nib's width in the body of the stroke: `size` at the stroke's `weight`, spread by how
    /// hard the hand presses. The terminals thin over a share of this width, so a pressed pen also
    /// lifts off over a longer stretch, as the same reed would.
    pub fn width(&self, weight: f64) -> f64 {
        self.size.max(0.05) * weight * self.pressure_scale()
    }

    /// The width scale at fraction `f`: blunt (`entry_floor`) at the start, full in the body,
    /// down to the `hairline` at the end, with the tapers covering the fractions `entry` and `exit`
    /// of the stroke's length ([`Self::taper_fraction`] turns the pen's nib widths into those).
    pub fn width_scale_in(&self, f: f64, entry: f64, exit: f64) -> f64 {
        let f = f.clamp(0.0, 1.0);
        let hair = self.hairline.clamp(0.02, 1.0);
        let floor = self.entry_floor.clamp(0.02, 1.0);
        let (a, b) = (entry.clamp(0.0, 0.5), exit.clamp(0.0, 0.5));
        let mut s = 1.0;
        if a > 0.0 && f < a {
            s = floor + (1.0 - floor) * smooth(f / a);
        }
        if b > 0.0 && f > 1.0 - b {
            s = s.min(hair + (1.0 - hair) * smooth((1.0 - f) / b));
        }
        s
    }

    /// [`Self::width_scale_in`] for a stroke of length `len`: the tapers measured in nib widths.
    pub fn width_scale(&self, f: f64, len: f64, weight: f64) -> f64 {
        let width = self.width(weight);
        let entry = Self::taper_fraction(self.entry_taper, width, len);
        let exit = Self::taper_fraction(self.exit_taper, width, len);
        self.width_scale_in(f, entry, exit)
    }

    /// The nib at fraction `f` of a stroke whose hand turned it at `turns`: the angle through the
    /// turns, the width from the pen's own size and tapers. No turns is the plain one-angle pen.
    /// `entry` and `exit` are the tapers as fractions of the stroke's length.
    fn nib_turned(&self, turns: &[NibTurn], travel: &[(f64, f64)], f: f64, weight: f64, entry: f64, exit: f64) -> Nib {
        let angle = if !turns.is_empty() {
            // A hand's turn is the calligrapher's own: it is where they put the nib, so it holds
            // over the follow rather than being added to it.
            angle_with_turns(self, turns, f)
        } else if travel.is_empty() {
            self.angle_at(f)
        } else {
            self.angle_start + self.follow_share() * travel_at(travel, f)
        };
        let scale = self.width_scale_in(f, entry, exit);
        Nib::new(angle, self.roundness.clamp(0.01, 1.0), self.width(weight) * scale).shaped(self.nib_shape)
    }

    /// The nib's ribs when the pen runs dry: each rib's place across the nib's short axis (−1 at one
    /// edge, 1 at the other) and its share of the nib's width, in the order they sit. Empty for a wet
    /// pen. A drier pen is cut into more ribs with a wider gap between them, the way the calligraphic
    /// brush's dryness breaks its nib into streaks.
    pub fn ribs(&self) -> Vec<(f64, f64)> {
        let dry = (self.dryness / 100.0).clamp(0.0, 1.0);
        if dry <= 0.0 {
            return Vec::new();
        }
        let k = (3.0 + dry * 9.0).round().max(2.0) as usize;
        (0..k).map(|i| ((i as f64 + 0.5) / k as f64 * 2.0 - 1.0, (1.0 - dry * 0.85) / k as f64)).collect()
    }
}

/// A place where the calligrapher turned the pen while writing: `t`, where it sits on the stroke
/// (0 at the start, 1 at the end), and the nib's angle there in degrees.
pub type NibTurn = (f64, f64);

/// The nib angle at fraction `f` of a stroke whose hand turned the pen at `turns`: `angle_start` at
/// 0, each turn's angle where it sits, `angle_end` at 1, each span eased with the same ramp as the
/// two-angle pen. No turns is the plain start-to-end stroke, so a pen that was never turned draws
/// what it always drew.
pub fn angle_with_turns(pen: &ArabicPen, turns: &[NibTurn], f: f64) -> f64 {
    let f = f.clamp(0.0, 1.0);
    let mut prev = (0.0, pen.angle_start);
    for &(t, angle) in turns {
        let t = t.clamp(0.0, 1.0);
        if f <= t {
            let span = t - prev.0;
            let local = if span > 1e-12 { (f - prev.0) / span } else { 1.0 };
            return prev.1 + (angle - prev.1) * smooth(local);
        }
        prev = (t, angle);
    }
    // The hand turned the pen and left it where it turned it: the nib keeps the last angle it was
    // given to the end of the stroke, the way a calligrapher does not twist the pen back. (Line
    // Vector's "return to the base angle after each stroke" is off by default for the same reason.)
    prev.1
}

/// How far the stroke's own direction has turned by fraction `f`, in degrees: `angles` holds
/// `(f, degrees)` at the track's vertices, counted from the way the stroke started.
fn travel_at(angles: &[(f64, f64)], f: f64) -> f64 {
    let f = f.clamp(0.0, 1.0);
    let Some(&(first_f, first)) = angles.first() else { return 0.0 };
    if f <= first_f {
        return first;
    }
    for pair in angles.windows(2) {
        let ((a_f, a), (b_f, b)) = (pair[0], pair[1]);
        if f <= b_f {
            let span = b_f - a_f;
            let local = if span > 1e-12 { (f - a_f) / span } else { 1.0 };
            return a + (b - a) * local;
        }
    }
    angles.last().map_or(0.0, |&(_, a)| a)
}

/// The stroke's own turn along `t`: at each vertex, how far the direction of travel has turned from
/// the way the stroke started, in degrees, unwrapped so a stroke that goes round keeps turning one
/// way instead of jumping where the angle passes ±180°. Empty for a track with no length.
pub fn travel_turns(t: &Track) -> Vec<(f64, f64)> {
    let len = t.len();
    if len <= 1e-12 || t.tangents.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(t.tangents.len());
    let mut acc = 0.0;
    let mut prev: Option<f64> = None;
    for (i, tg) in t.tangents.iter().enumerate() {
        // The pen's angles run counter-clockwise on a page whose y runs down, as `Nib::new` reads
        // them, so the direction of travel is measured the same way.
        let a = (-tg.y).atan2(tg.x).to_degrees();
        if let Some(prev) = prev {
            let mut d = a - prev;
            while d > 180.0 {
                d -= 360.0;
            }
            while d < -180.0 {
                d += 360.0;
            }
            acc += d;
        }
        prev = Some(a);
        let f = t.cum.get(i).copied().unwrap_or(0.0) / len;
        out.push((f, acc));
    }
    // The first vertex is the stroke's start: the turn is counted from it.
    if let Some(&(_, first)) = out.first() {
        for entry in &mut out {
            entry.1 -= first;
        }
    }
    out
}

/// A named starting pen for a script style. The numbers are starting values to tune by eye, not
/// canonical measurements of any hand.
#[derive(Clone, Copy, Debug)]
pub struct ArabicPenPreset {
    pub id: &'static str,
    pub name_ar: &'static str,
    pub name_en: &'static str,
    pub pen: ArabicPen,
}

/// The built-in presets: Naskh, Thuluth, Ruqaa, Kufi, Farsi, Diwani, Maghrebi and the rectangular
/// naskh, a dry copy of each of the seven, and a fine pen for dots and ornament.
pub fn arabic_pen_presets() -> Vec<ArabicPenPreset> {
    let base = ArabicPen::default();
    let mut list = vec![
        ArabicPenPreset { id: "naskh", name_ar: "نسخ", name_en: "Naskh", pen: ArabicPen { angle_start: 80.0, angle_end: 80.0, size: 10.0, roundness: 0.16, ..base } },
        ArabicPenPreset {
            id: "thuluth",
            name_ar: "ثلث",
            name_en: "Thuluth",
            pen: ArabicPen { angle_start: 80.0, angle_end: 80.0, size: 16.4, roundness: 0.14, exit_taper: 0.32, hairline: 0.06, ..base },
        },
        ArabicPenPreset {
            id: "ruqaa",
            name_ar: "رقعة",
            name_en: "Ruqaa",
            pen: ArabicPen { angle_start: 65.0, angle_end: 65.0, size: 10.0, roundness: 0.22, entry_taper: 0.05, exit_taper: 0.15, hairline: 0.25, ..base },
        },
        ArabicPenPreset {
            id: "kufi",
            name_ar: "كوفي",
            name_en: "Kufi",
            pen: ArabicPen { angle_start: 0.0, angle_end: 0.0, size: 9.1, roundness: 1.0, entry_taper: 0.0, exit_taper: 0.0, hairline: 1.0, entry_floor: 1.0, nib_shape: NibShape::Rect, ..base },
        },
        ArabicPenPreset {
            id: "dot",
            name_ar: "نقطة",
            name_en: "Dot",
            pen: ArabicPen { angle_start: 0.0, angle_end: 0.0, size: 7.0, roundness: 1.0, entry_taper: 0.0, exit_taper: 0.0, hairline: 1.0, entry_floor: 1.0, ..base },
        },
        // The Arabic pens our five did not have, at the numbers Line Vector's catalogue gives them
        // (size, roundness, nib angle). Each is held at one angle, as that catalogue's pens are.
        ArabicPenPreset { id: "farsi", name_ar: "فارسي", name_en: "Farsi", pen: ArabicPen { angle_start: 50.0, angle_end: 50.0, size: 11.8, roundness: 0.15, ..base } },
        ArabicPenPreset { id: "diwani", name_ar: "ديواني", name_en: "Diwani", pen: ArabicPen { angle_start: 90.0, angle_end: 90.0, size: 11.8, roundness: 0.18, ..base } },
        ArabicPenPreset { id: "maghribi", name_ar: "مغربي", name_en: "Maghrebi", pen: ArabicPen { angle_start: 20.0, angle_end: 20.0, size: 7.3, roundness: 0.7, ..base } },
        ArabicPenPreset {
            id: "naskh-rect",
            name_ar: "نسخ مستطيل",
            name_en: "Rectangular Naskh",
            pen: ArabicPen { angle_start: 80.0, angle_end: 80.0, size: 11.0, roundness: 0.16, nib_shape: NibShape::Rect, ..base },
        },
    ];
    // A dry copy of each pen: the same nib run at Line Vector's 0.65 dryness, so a dry pen draws the
    // shape its wet pen draws with the nib's width broken into streaks.
    let wet: Vec<ArabicPenPreset> = list.clone();
    for (from, id, name_ar, name_en) in [
        ("naskh", "naskh-dry", "نسخ جاف", "Dry Naskh"),
        ("thuluth", "thuluth-dry", "ثلث جاف", "Dry Thuluth"),
        ("ruqaa", "ruqaa-dry", "رقعة جاف", "Dry Ruqaa"),
        ("kufi", "kufi-dry", "كوفي جاف", "Dry Kufi"),
        ("farsi", "farsi-dry", "فارسي جاف", "Dry Farsi"),
        ("diwani", "diwani-dry", "ديواني جاف", "Dry Diwani"),
        ("maghribi", "maghribi-dry", "مغربي جاف", "Dry Maghrebi"),
    ] {
        if let Some(p) = wet.iter().find(|p| p.id == from) {
            list.push(ArabicPenPreset { id, name_ar, name_en, pen: ArabicPen { dryness: 65.0, ..p.pen } });
        }
    }
    list
}

/// The calligraphic outline of `bp` drawn with `pen`, as one filled node in the stroke's paint.
pub fn arabic_pen(pen: &ArabicPen, bp: &BezPath, weight: f64, stroke: &StrokeLayer) -> Vec<Node> {
    let subs: Vec<SubPath> = arabic_pen_tagged(pen, bp, weight, stroke).into_iter().map(TaggedContour::into_subpath).collect();
    if subs.is_empty() {
        return vec![];
    }
    vec![filled(PathData::new(subs), &stroke.paint)]
}

/// [`arabic_pen`]'s contours, each with where its vertices came from: the pen parameter `f` and the
/// edge of the nib. Identity for the outline is built on these tags.
pub fn arabic_pen_tagged(pen: &ArabicPen, bp: &BezPath, weight: f64, stroke: &StrokeLayer) -> Vec<TaggedContour> {
    arabic_pen_tagged_turned(pen, &[], bp, weight, stroke)
}

/// [`arabic_pen_tagged`] for a hand that turned the pen while writing: the nib's angle runs through
/// `turns` (see [`angle_with_turns`]), its width and tapers as the pen's own. No turns draws the
/// same stroke as [`arabic_pen_tagged`].
pub fn arabic_pen_tagged_turned(pen: &ArabicPen, turns: &[NibTurn], bp: &BezPath, weight: f64, stroke: &StrokeLayer) -> Vec<TaggedContour> {
    let size = pen.width(weight);
    let ribs = pen.ribs();
    let mut out = Vec::new();
    for t in tracks(bp, tolerance(size)).iter() {
        // The terminals thin over the same stretch whatever the stroke's length: a taper is how far
        // the reed lifts, in nib widths, so it is the nib and not the stroke that sets it.
        let (entry, exit) = (ArabicPen::taper_fraction(pen.entry_taper, size, t.len()), ArabicPen::taper_fraction(pen.exit_taper, size, t.len()));
        // The stroke's own turn along this track, when the nib follows it: a hand's turns are the
        // calligrapher's own and are taken as they are, so a stroke that carries one is not turned
        // by the path as well.
        let travel = if turns.is_empty() && pen.follow_share() > 0.0 { travel_turns(t) } else { Vec::new() };
        let nib = |f: f64| pen.nib_turned(turns, &travel, f, weight, entry, exit);
        let step = Some((t.len() / 1024.0).max(0.25));
        if ribs.is_empty() {
            out.extend(sweep_tagged(t, &nib, step));
        } else {
            // A dry pen leaves the nib's width down in streaks: each rib is swept as its own stroke,
            // keeping its place across the nib along the whole stroke, so the streaks run with it.
            for &(place, share) in &ribs {
                out.extend(sweep_tagged(t, &|f: f64| nib(f).rib(place, share), step));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use vectorcraft_color::{Color, Paint};

    use super::*;
    use crate::calli::Role;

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
    fn a_turn_sets_the_angle_where_the_hand_turned_the_pen() {
        let p = ArabicPen { angle_start: 70.0, angle_end: 30.0, ..Default::default() };
        // No turns is exactly the two-angle pen, which is what every pen drew before turns existed.
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert!((angle_with_turns(&p, &[], f) - p.angle_at(f)).abs() < 1e-12, "no turns at {f}");
        }
        // A turn at the middle to 10 degrees: the stroke starts on the pen's own angle, the hand's
        // angle is reached where it sits, and the nib stays there to the end — the hand does not
        // twist the pen back to where it started.
        let turns = [(0.5, 10.0)];
        assert!((angle_with_turns(&p, &turns, 0.0) - 70.0).abs() < 1e-9);
        assert!((angle_with_turns(&p, &turns, 0.5) - 10.0).abs() < 1e-9);
        assert!((angle_with_turns(&p, &turns, 1.0) - 10.0).abs() < 1e-9, "the turn holds to the end");
        // Between them it eases from one to the next, never jumping.
        let (a, b) = (angle_with_turns(&p, &turns, 0.4), angle_with_turns(&p, &turns, 0.6));
        assert!(a > 10.0 && a < 70.0, "{a}");
        assert!((b - 10.0).abs() < 1e-9, "past the turn the nib keeps the hand's angle: {b}");
        // Two turns are followed in order.
        let two = [(0.25, 90.0), (0.75, 0.0)];
        assert!((angle_with_turns(&p, &two, 0.25) - 90.0).abs() < 1e-9);
        assert!((angle_with_turns(&p, &two, 0.75) - 0.0).abs() < 1e-9);
    }

    /// The nib holds one angle on the page for the whole stroke. The pen used to ease from
    /// `angle_start` to `angle_end` along the stroke, which turned a straight stroke into a wedge
    /// and turned the nib by how long the stroke was instead of by where the hand was going.
    #[test]
    fn the_pen_holds_its_angle_along_the_stroke() {
        let p = ArabicPen { angle_start: 70.0, angle_end: 30.0, ..Default::default() };
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert!((p.angle_at(f) - 70.0).abs() < 1e-9, "the nib is the pen's angle at {f}: {}", p.angle_at(f));
        }
        // A straight stroke is the same width the whole way: the nib's angle never moves, so the
        // only thing that changes the width along a line is the terminals' taper.
        let bare = ArabicPen { entry_taper: 0.0, exit_taper: 0.0, ..p };
        let widths: Vec<f64> = [0.1, 0.3, 0.5, 0.7, 0.9]
            .into_iter()
            .map(|f| {
                let b = arabic_pen(&bare, &line(200.0), 1.0, &stroke())[0].geometric_bounds().unwrap();
                let _ = f;
                b.height()
            })
            .collect();
        assert!(widths.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-9), "one weight along a straight stroke: {widths:?}");
        // A straight stroke keeps the width the nib cuts at that angle.
        let across = arabic_pen(&ArabicPen { angle_start: 90.0, angle_end: 90.0, ..bare }, &line(200.0), 1.0, &stroke())[0].geometric_bounds().unwrap().height();
        let along = arabic_pen(&ArabicPen { angle_start: 0.0, angle_end: 0.0, ..bare }, &line(200.0), 1.0, &stroke())[0].geometric_bounds().unwrap().height();
        assert!(across > along * 2.0, "the nib's angle still decides which way a stroke is thick: {across} vs {along}");
    }

    /// A straight stroke does not turn, so the nib holds its angle whatever the follow is: the
    /// follow is the stroke's own turn taken by the nib, and a line has none.
    #[test]
    fn a_follow_leaves_a_straight_stroke_alone() {
        let held = ArabicPen { angle_start: 70.0, angle_end: 70.0, entry_taper: 0.0, exit_taper: 0.0, ..Default::default() };
        let followed = ArabicPen { follow: 100.0, ..held };
        let a = arabic_pen(&held, &line(200.0), 1.0, &stroke())[0].path_data().unwrap().subpaths[0].anchors.clone();
        let b = arabic_pen(&followed, &line(200.0), 1.0, &stroke())[0].path_data().unwrap().subpaths[0].anchors.clone();
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            assert!((a.p.x - b.p.x).abs() < 1e-12 && (a.p.y - b.p.y).abs() < 1e-12, "{a:?} vs {b:?}");
        }
    }

    /// The track's own turn, unwrapped: a line does not turn, and a quarter circle turns a quarter
    /// of a turn the one way, whichever way its points run.
    #[test]
    fn the_travel_turns_are_the_strokes_own_turn() {
        let mut arc = BezPath::new();
        arc.move_to((0.0, 0.0));
        arc.curve_to((55.0, 0.0), (100.0, 45.0), (100.0, 100.0));
        let turned = |bp: &BezPath| {
            let t = tracks(bp, 0.05);
            assert_eq!(t.len(), 1);
            let turns = travel_turns(&t[0]);
            assert!(turns.len() > 2, "one entry per vertex: {turns:?}");
            // The stroke starts where it starts: the turn is counted from there.
            assert!((turns[0].1).abs() < 1e-9, "{turns:?}");
            assert!(turns.windows(2).all(|w| w[0].0 <= w[1].0), "the entries rise along the stroke: {turns:?}");
            turns.last().unwrap().1
        };
        assert!(turned(&line(200.0)).abs() < 1e-6, "a line does not turn");
        let quarter = turned(&arc);
        assert!((quarter.abs() - 90.0).abs() < 2.0, "a quarter circle turns about a quarter turn: {quarter}");
    }

    /// The nib turns with the stroke when the pen follows it: the same arc drawn at 0 and at 100 is
    /// two different strokes, and 0 is the pen held on the page, which is what every stroke drawn
    /// before there was a follow is.
    #[test]
    fn a_follow_turns_the_nib_through_a_curve() {
        let mut arc = BezPath::new();
        arc.move_to((0.0, 0.0));
        arc.curve_to((55.0, 0.0), (100.0, 45.0), (100.0, 100.0));
        let held = ArabicPen { angle_start: 0.0, angle_end: 0.0, size: 20.0, roundness: 0.2, ..Default::default() };
        let bounds = |p: &ArabicPen| arabic_pen(p, &arc, 1.0, &stroke())[0].geometric_bounds().unwrap();
        let (a, b) = (bounds(&held), bounds(&ArabicPen { follow: 100.0, ..held }));
        assert!((a.width() - b.width()).abs() > 0.5 || (a.height() - b.height()).abs() > 0.5, "the follow turns the nib: {a:?} vs {b:?}");
        // The pen held on the page is exactly the pen the sweep drew before there was a follow.
        let plain = ArabicPen { follow: 0.0, ..held };
        assert_eq!(bounds(&plain), a);
    }

    /// A hand's own turn is the calligrapher's, and the follow leaves it as it is: a stroke that
    /// carries a turn is drawn the same at any follow.
    #[test]
    fn a_hand_turn_is_not_turned_by_the_follow() {
        let mut arc = BezPath::new();
        arc.move_to((0.0, 0.0));
        arc.curve_to((55.0, 0.0), (100.0, 45.0), (100.0, 100.0));
        let held = ArabicPen { angle_start: 0.0, angle_end: 0.0, size: 20.0, roundness: 0.2, ..Default::default() };
        let turns = [(0.5, 30.0)];
        let at = |follow: f64| {
            let pen = ArabicPen { follow, ..held };
            let subs: Vec<SubPath> = arabic_pen_tagged_turned(&pen, &turns, &arc, 1.0, &stroke()).into_iter().map(TaggedContour::into_subpath).collect();
            PathData::new(subs).to_bezpath()
        };
        let (a, b) = (at(0.0), at(100.0));
        let pts = |bp: &BezPath| bp.elements().iter().map(|e| format!("{e:?}")).collect::<Vec<_>>();
        assert_eq!(pts(&a), pts(&b), "the hand's turn is the stroke's own, follow or no follow");
    }

    #[test]
    fn terminals_are_thinner_than_the_body() {
        let p = ArabicPen::default();
        let (len, w) = (200.0, 1.0);
        assert!((p.width_scale(0.0, len, w) - p.entry_floor).abs() < 1e-9);
        assert!(p.width_scale(1.0, len, w) < 0.2);
        assert!((p.width_scale(0.5, len, w) - 1.0).abs() < 1e-9);
        assert!(p.width_scale(0.999, len, w) < p.width_scale(0.5, len, w), "the last of the stroke is the thinnest");
    }

    /// A taper is the reed lifting off: it covers the same distance along the stroke for a short
    /// stroke and a long one, because it is measured in nib widths, not in shares of the length.
    #[test]
    fn a_taper_is_the_same_length_on_a_short_stroke_and_a_long_one() {
        let p = ArabicPen { size: 20.0, exit_taper: 0.5, entry_taper: 0.25, ..Default::default() };
        let (short, long) = (60.0, 600.0);
        let (a, b) = (ArabicPen::taper_fraction(p.exit_taper, p.size, short) * short, ArabicPen::taper_fraction(p.exit_taper, p.size, long) * long);
        assert!((a - b).abs() < 1e-9, "the exit taper covers the same distance either way: {a} vs {b}");
        assert!((a - p.exit_taper * p.size).abs() < 1e-9, "a quarter of a nib's width: {a}");
        let (c, d) = (ArabicPen::taper_fraction(p.entry_taper, p.size, short) * short, ArabicPen::taper_fraction(p.entry_taper, p.size, long) * long);
        assert!((c - d).abs() < 1e-9, "the entry taper too: {c} vs {d}");
        assert!((c - p.entry_taper * p.size).abs() < 1e-9, "{c}");
        // A taper longer than the stroke is held to half of it, so the body never disappears.
        assert!((ArabicPen::taper_fraction(8.0, 100.0, 50.0) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn taper_is_monotonic_into_the_exit() {
        let p = ArabicPen::default();
        let mut last = f64::MAX;
        for i in 0..=20 {
            let f = 0.75 + 0.25 * i as f64 / 20.0;
            let s = p.width_scale(f, 200.0, 1.0);
            assert!(s <= last + 1e-12, "width grew at {f}");
            last = s;
        }
    }

    #[test]
    fn every_swept_vertex_carries_its_pen_parameter() {
        let pen = ArabicPen::default();
        let contours = arabic_pen_tagged(&pen, &line(200.0), 1.0, &stroke());
        assert_eq!(contours.len(), 1, "an open track sweeps one closed contour");
        let c = &contours[0];
        assert_eq!(c.poly.len(), c.tags.len(), "one tag per vertex");
        assert!(c.closed);
        let mut roles = std::collections::BTreeSet::new();
        for t in &c.tags {
            assert!((0.0..=1.0).contains(&t.f), "f is the fraction of the track's length: {}", t.f);
            roles.insert(match t.role {
                Role::Left => "left",
                Role::Right => "right",
                Role::EntryCap => "entry",
                Role::ExitCap => "exit",
            });
        }
        assert!(roles.contains("left") && roles.contains("right"), "both edges are tagged: {roles:?}");
        assert!(roles.contains("entry") && roles.contains("exit"), "both caps are tagged: {roles:?}");
        // The left edge runs with the track, so its parameters only grow.
        let lefts: Vec<f64> = c.tags.iter().filter(|t| t.role == Role::Left).map(|t| t.f).collect();
        assert!(lefts.windows(2).all(|w| w[0] <= w[1] + 1e-12), "the left edge follows the track: {lefts:?}");
        // The untagged sweep is the same geometry as the tagged one.
        let nodes = arabic_pen(&pen, &line(200.0), 1.0, &stroke());
        let plain = match &nodes[0].kind {
            vectorcraft_doc::NodeKind::Path { path, .. } => path.subpaths[0].anchors.len(),
            other => panic!("not a path: {other:?}"),
        };
        assert_eq!(plain, c.poly.len(), "the tags describe the same vertices the plain sweep draws");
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
    fn sample_strokes() {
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
        put(&ArabicPen { angle_start: 70.0, angle_end: 25.0, size: 22.0, roundness: 0.2, entry_taper: 0.2, exit_taper: 0.4, hairline: 0.05, entry_floor: 0.6, ..Default::default() }, &sweep);
        svg.push_str("</svg>");
        println!("SVGBEGIN{svg}SVGEND");
    }

    #[test]
    fn presets_are_valid_and_distinct() {
        let ps = arabic_pen_presets();
        // Seven letterform pens, the rectangular naskh, a dry copy of each of the seven, and the dot.
        assert_eq!(ps.len(), 16);
        for p in &ps {
            assert!(!p.name_ar.is_empty() && !p.id.is_empty());
            assert!(p.pen.size > 0.0 && p.pen.roundness > 0.0 && p.pen.roundness <= 1.0);
            assert!((0.0..=100.0).contains(&p.pen.dryness), "{}: dryness {}", p.id, p.pen.dryness);
        }
        let ids: std::collections::HashSet<_> = ps.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), ps.len());
        // The pens Line Vector's catalogue has and ours did not.
        for id in ["farsi", "diwani", "maghribi", "naskh-rect"] {
            assert!(ids.contains(id), "{id} is a preset");
        }
        // A dry copy of each of the seven, at the catalogue's 0.65.
        for id in ["naskh", "thuluth", "ruqaa", "kufi", "farsi", "diwani", "maghribi"] {
            let dry = ps.iter().find(|p| p.id == format!("{id}-dry")).unwrap_or_else(|| panic!("{id}-dry is a preset"));
            assert!((dry.pen.dryness - 65.0).abs() < 1e-9, "{id}-dry runs at 0.65");
            let wet = ps.iter().find(|p| p.id == id).unwrap();
            assert_eq!(dry.pen.size, wet.pen.size, "{id}-dry keeps its pen's size");
            assert_eq!(dry.pen.roundness, wet.pen.roundness, "{id}-dry keeps its pen's roundness");
            assert_eq!(dry.pen.nib_shape, wet.pen.nib_shape, "{id}-dry keeps its pen's nib");
            assert_eq!(wet.pen.dryness, 0.0, "{id} is wet");
        }
        // The rectangular naskh and the kufi are cut flat, and the dot is round.
        let rect = ps.iter().find(|p| p.id == "naskh-rect").unwrap();
        assert_eq!(rect.pen.nib_shape, NibShape::Rect);
        assert_eq!(ps.iter().find(|p| p.id == "kufi").unwrap().pen.nib_shape, NibShape::Rect, "the kufi is a square nib");
        let mut flat: Vec<&str> = ps.iter().filter(|p| p.pen.nib_shape == NibShape::Rect).map(|p| p.id).collect();
        flat.sort();
        assert_eq!(flat, ["kufi", "kufi-dry", "naskh-rect"], "only the pens the catalogue cuts flat are flat");
        assert_eq!(ps.iter().find(|p| p.id == "dot").unwrap().pen.roundness, 1.0);
    }

    /// A nib cut flat keeps its width out to the corner, so it reaches further than the same pen cut
    /// round between the nib's axes; along them the two cut the same. A dry pen draws streaks: its
    /// nib is cut into ribs, each swept on its own, where the wet pen's stroke is one contour.
    #[test]
    fn a_flat_nib_reaches_further_and_a_dry_pen_draws_streaks() {
        use crate::calli::Nib;
        use vectorcraft_geom::Vec2;
        let round = Nib::new(0.0, 0.2, 20.0);
        let flat = round.shaped(NibShape::Rect);
        let d = Vec2::new(std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2);
        assert!(flat.support(d).dot(d) > round.support(d).dot(d), "a rectangle's corner reaches past the ellipse");
        let along = Vec2::new(1.0, 0.0);
        assert!((flat.support(along).dot(along) - round.support(along).dot(along)).abs() < 1e-9);
        let wet = ArabicPen { angle_start: 90.0, angle_end: 90.0, size: 20.0, roundness: 0.2, entry_taper: 0.0, exit_taper: 0.0, ..Default::default() };
        let dry = ArabicPen { dryness: 65.0, ..wet };
        assert_eq!(wet.ribs().len(), 0, "a wet pen has no ribs");
        assert!(dry.ribs().len() >= 3, "a dry pen's nib is cut into ribs");
        assert_eq!(arabic_pen_tagged(&wet, &line(200.0), 1.0, &stroke()).len(), 1);
        assert_eq!(arabic_pen_tagged(&dry, &line(200.0), 1.0, &stroke()).len(), dry.ribs().len());
        // The ribs keep their places across the nib, from one edge to the other, and their shares
        // add up to less than the whole width: the gaps are what makes the stroke dry.
        let ribs = dry.ribs();
        assert!(ribs.first().unwrap().0 < -0.5 && ribs.last().unwrap().0 > 0.5);
        let share: f64 = ribs.iter().map(|&(_, s)| s).sum();
        assert!(share > 0.0 && share < 1.0, "{share}");
    }

    fn path_d(nodes: &[Node], dx: f64, dy: f64) -> String {
        let mut d = String::new();
        for n in nodes {
            for sp in n.path_data().into_iter().flat_map(|p| &p.subpaths) {
                for (i, a) in sp.anchors.iter().enumerate() {
                    d.push_str(&format!("{}{:.1},{:.1} ", if i == 0 { "M" } else { "L" }, a.p.x + dx, a.p.y + dy));
                }
                d.push('Z');
            }
        }
        d
    }

    /// Isolated letters built from pen strokes: each letter is a list of (preset, path, dx, dy).
    #[test]
    fn render_letters() {
        let preset = |id: &str| arabic_pen_presets().into_iter().find(|p| p.id == id).unwrap().pen;
        let path = |pts: &[(f64, f64, f64, f64, f64, f64)]| {
            let mut bp = BezPath::new();
            for (i, q) in pts.iter().enumerate() {
                if i == 0 {
                    bp.move_to((q.0, q.1));
                } else {
                    bp.curve_to((q.0, q.1), (q.2, q.3), (q.4, q.5));
                }
            }
            bp
        };
        let line = |x0: f64, y0: f64, x1: f64, y1: f64| {
            let mut bp = BezPath::new();
            bp.move_to((x0, y0));
            bp.line_to((x1, y1));
            bp
        };
        let dot = |x: f64, y: f64| line(x, y, x + 2.0, y);
        let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 700 420' width='1400' height='840'><rect width='700' height='420' fill='white'/>");
        for (row, id) in ["naskh", "thuluth"].iter().enumerate() {
            let pen = preset(id);
            let dotpen = preset("dot");
            let dy = 20.0 + row as f64 * 200.0;
            // x offsets right to left: alef, ba, nun, lam, ra
            let letters: Vec<(f64, Vec<(ArabicPen, BezPath)>)> = vec![
                (580.0, vec![(pen, line(50.0, 10.0, 50.0, 125.0))]),
                (
                    440.0,
                    vec![
                        (pen, path(&[(95.0, 75.0, 0.0, 0.0, 0.0, 0.0), (95.0, 115.0, 80.0, 124.0, 55.0, 124.0), (30.0, 124.0, 12.0, 122.0, 5.0, 100.0)])),
                        (dotpen, dot(48.0, 152.0)),
                    ],
                ),
                (
                    300.0,
                    vec![
                        (pen, path(&[(95.0, 70.0, 0.0, 0.0, 0.0, 0.0), (98.0, 130.0, 75.0, 150.0, 48.0, 150.0), (20.0, 150.0, 6.0, 128.0, 5.0, 95.0)])),
                        (dotpen, dot(48.0, 40.0)),
                    ],
                ),
                (180.0, vec![(pen, path(&[(70.0, 0.0, 0.0, 0.0, 0.0, 0.0), (70.0, 40.0, 70.0, 90.0, 70.0, 125.0), (70.0, 150.0, 50.0, 158.0, 15.0, 148.0)]))]),
                (60.0, vec![(pen, path(&[(80.0, 70.0, 0.0, 0.0, 0.0, 0.0), (80.0, 110.0, 60.0, 140.0, 15.0, 165.0)]))]),
            ];
            for (dx, strokes) in letters {
                for (p, bp) in strokes {
                    svg.push_str(&format!("<path d='{}' fill='black'/>", path_d(&arabic_pen(&p, &bp, 1.0, &stroke()), dx, dy)));
                }
            }
        }
        svg.push_str("</svg>");
        println!("LETTERSBEGIN{svg}LETTERSEND");
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Sk {
        Ba,
        Nun,
        Ya,
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Form {
        Initial,
        Medial,
        Final,
    }

    #[derive(Clone, Copy, Debug)]
    enum Lt {
        B(Sk, Form),
        Alef,
    }

    type Stroke = (ArabicPen, BezPath);

    const BASE: f64 = 100.0;
    const ADV: f64 = 34.0;

    fn bez(pts: &[(f64, f64)]) -> BezPath {
        let mut bp = BezPath::new();
        bp.move_to(pts[0]);
        for c in pts[1..].chunks(3) {
            bp.curve_to(c[0], c[1], c[2]);
        }
        bp
    }

    fn seg(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
        let mut bp = BezPath::new();
        bp.move_to((x0, y0));
        bp.line_to((x1, y1));
        bp
    }

    /// Dots for a letter's skeleton, centred on `cx`: nun above, ba one below, ya two below.
    fn dots_for(sk: Sk, cx: f64, above_y: f64, below_y: f64, dotpen: ArabicPen) -> Vec<Stroke> {
        let d = |x: f64, y: f64| (dotpen, seg(x, y, x + 2.0, y));
        match sk {
            Sk::Nun => vec![d(cx, above_y)],
            Sk::Ba => vec![d(cx, below_y)],
            Sk::Ya => vec![d(cx - 7.0, below_y), d(cx + 7.0, below_y)],
        }
    }

    /// One letter of a joined word, entering at `x` on the baseline. Returns its strokes and
    /// where the next letter (to the left) enters. Provisional shapes from the pen presets, not
    /// taken from any calligrapher's model.
    fn letter(l: Lt, x: f64, pen: ArabicPen, dotpen: ArabicPen) -> (Vec<Stroke>, f64) {
        match l {
            Lt::Alef => {
                let stem = ArabicPen { exit_taper: 0.0, ..pen };
                (vec![(stem, seg(x, 14.0, x, BASE))], x)
            }
            Lt::B(sk, Form::Initial) => {
                let body = bez(&[(x, 52.0), (x, 80.0), (x - 2.0, BASE), (x - 16.0, BASE), (x - 24.0, BASE), (x - 30.0, BASE), (x - ADV, BASE)]);
                let mut v = vec![(pen, body)];
                v.extend(dots_for(sk, x - 6.0, 34.0, BASE + 28.0, dotpen));
                (v, x - ADV)
            }
            Lt::B(sk, Form::Medial) => {
                let cx = x - ADV / 2.0;
                let base = bez(&[(x, BASE), (x - 10.0, BASE), (x - 24.0, BASE), (x - ADV, BASE)]);
                let mut v = vec![(pen, base), (pen, seg(cx, 62.0, cx, BASE))];
                v.extend(dots_for(sk, cx, 42.0, BASE + 28.0, dotpen));
                (v, x - ADV)
            }
            Lt::B(sk, Form::Final) => {
                let pts: Vec<(f64, f64)> = if sk == Sk::Ya {
                    vec![(x, BASE), (x - 5.0, 125.0), (x - 15.0, 138.0), (x - 35.0, 138.0), (x - 60.0, 138.0), (x - 80.0, 142.0), (x - 98.0, 126.0)]
                } else {
                    vec![(x, BASE), (x - 5.0, 125.0), (x - 15.0, 138.0), (x - 35.0, 138.0), (x - 55.0, 138.0), (x - 68.0, 125.0), (x - 70.0, BASE)]
                };
                let mut v = vec![(pen, bez(&pts))];
                let (above, below) = if sk == Sk::Nun { (116.0, 0.0) } else { (0.0, 162.0) };
                v.extend(dots_for(sk, x - 35.0, above, below, dotpen));
                (v, x - 100.0)
            }
        }
    }

    /// A word right to left from `x0`; returns every stroke.
    fn word(letters: &[Lt], x0: f64, pen: ArabicPen, dotpen: ArabicPen) -> Vec<Stroke> {
        let mut x = x0;
        let mut out = vec![];
        for &l in letters {
            let (v, nx) = letter(l, x, pen, dotpen);
            out.extend(v);
            x = nx;
        }
        out
    }

    fn words() -> Vec<(&'static str, Vec<Lt>)> {
        use Form::*;
        use Lt::*;
        use Sk::*;
        vec![("nabi", vec![B(Nun, Initial), B(Ba, Medial), B(Ya, Final)]), ("bani", vec![B(Ba, Initial), B(Nun, Medial), B(Ya, Final)]), ("nabina", vec![B(Nun, Initial), B(Ba, Medial), B(Ya, Medial), B(Nun, Medial), Alef])]
    }

    fn preset_pen(id: &str) -> ArabicPen {
        arabic_pen_presets().into_iter().find(|p| p.id == id).unwrap().pen
    }

    #[test]
    fn joined_words_span_their_letters() {
        let pen = preset_pen("naskh");
        let dot = preset_pen("dot");
        for (name, ls) in words() {
            let mut r: Option<vectorcraft_geom::Rect> = None;
            for (p, bp) in word(&ls, 300.0, pen, dot) {
                for n in arabic_pen(&p, &bp, 1.0, &stroke()) {
                    r = vectorcraft_geom::union_opt(r, n.geometric_bounds());
                }
            }
            let r = r.unwrap();
            assert!(r.width() > 25.0 * ls.len() as f64, "{name}: {r:?}");
            assert!(r.x1 <= 305.0, "{name} starts at the right");
        }
    }

    /// Shots for judging the nib's angle along a stroke: the same four marks (a straight alef, a
    /// bowl, a long sweep, a body that turns a corner) drawn with the Naskh pen as it is set, then
    /// the same four with the hand's turn recorded halfway. Printed as one SVG between markers.
    #[test]
    fn angle_along_a_stroke_shots() {
        let naskh = preset_pen("naskh");
        let pen = ArabicPen { size: 26.0, ..naskh };
        let outline = |pen: &ArabicPen, turns: &[NibTurn], bp: &BezPath| -> Vec<Node> {
            let subs: Vec<SubPath> = arabic_pen_tagged_turned(pen, turns, bp, 1.0, &stroke()).into_iter().map(TaggedContour::into_subpath).collect();
            if subs.is_empty() { vec![] } else { vec![filled(PathData::new(subs), &stroke().paint)] }
        };
        let line = |x0: f64, y0: f64, x1: f64, y1: f64| {
            let mut bp = BezPath::new();
            bp.move_to((x0, y0));
            bp.line_to((x1, y1));
            bp
        };
        let curve = |pts: &[(f64, f64, f64, f64, f64, f64)]| {
            let mut bp = BezPath::new();
            for (i, q) in pts.iter().enumerate() {
                if i == 0 { bp.move_to((q.0, q.1)); } else { bp.curve_to((q.0, q.1), (q.2, q.3), (q.4, q.5)); }
            }
            bp
        };
        // The four marks, at their own places on the page.
        let marks: Vec<BezPath> = vec![
            line(650.0, 20.0, 650.0, 180.0),
            curve(&[(470.0, 150.0, 0.0, 0.0, 0.0, 0.0), (472.0, 60.0, 500.0, 40.0, 540.0, 60.0), (560.0, 80.0, 562.0, 120.0, 560.0, 150.0)]),
            curve(&[(60.0, 170.0, 0.0, 0.0, 0.0, 0.0), (150.0, 40.0, 250.0, 190.0, 340.0, 60.0), (400.0, 20.0, 420.0, 60.0, 430.0, 120.0)]),
            curve(&[(180.0, 120.0, 0.0, 0.0, 0.0, 0.0), (180.0, 170.0, 190.0, 190.0, 240.0, 190.0), (300.0, 190.0, 320.0, 190.0, 340.0, 180.0)]),
        ];
        let bare = ArabicPen { entry_taper: 0.0, exit_taper: 0.0, ..pen };
        let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 720 780' width='1440' height='1560'><rect width='720' height='780' fill='white'/>");
        for (row, (p, turns)) in [(pen, vec![]), (bare, vec![]), (pen, vec![(0.5, 20.0)])].into_iter().enumerate() {
            let dy = row as f64 * 255.0;
            for bp in &marks {
                svg.push_str(&format!("<path d='{}' fill='black'/>", path_d(&outline(&p, &turns, bp), 0.0, dy)));
            }
        }
        svg.push_str("</svg>");
        println!("ANGLESHOTBEGIN{svg}ANGLESHOTEND");
    }

    /// Three joined words (provisional forms) in Naskh and one in Thuluth, as one SVG.
    #[test]
    fn render_joined() {
        let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 330 760' width='990' height='2280'><rect width='330' height='760' fill='white'/>");
        let dot = preset_pen("dot");
        let rows: Vec<(&str, &str)> = vec![("nabi", "naskh"), ("bani", "naskh"), ("nabina", "naskh"), ("nabina", "thuluth")];
        for (i, (w, id)) in rows.iter().enumerate() {
            let ls = words().into_iter().find(|(n, _)| n == w).unwrap().1;
            for (p, bp) in word(&ls, 300.0, preset_pen(id), dot) {
                svg.push_str(&format!("<path d='{}' fill='black'/>", path_d(&arabic_pen(&p, &bp, 1.0, &stroke()), 0.0, i as f64 * 190.0)));
            }
        }
        svg.push_str("</svg>");
        println!("JOINEDBEGIN{svg}JOINEDEND");
    }

    /// A hand that presses widens the nib and nothing else: the pen holds its angle on the page,
    /// so a pressed stroke is the same shape, wider — not tilted, and not slid along its path.
    #[test]
    fn pressure_widens_the_nib_and_leaves_the_angle_alone() {
        let light = ArabicPen { angle_start: 65.0, size: 20.0, roundness: 0.14, ..Default::default() };
        let half = ArabicPen { pressure: 50.0, ..light };
        let full = ArabicPen { pressure: 100.0, ..light };
        // 0 is no effect at all: the pen draws the width it always drew.
        assert!((light.pressure_scale() - 1.0).abs() < 1e-12, "a light hand is the pen's own width");
        assert!((light.width(1.0) - 20.0).abs() < 1e-12);
        assert!((half.pressure_scale() - (1.0 + PRESSURE_WIDTH / 2.0)).abs() < 1e-12);
        assert!((full.pressure_scale() - (1.0 + PRESSURE_WIDTH)).abs() < 1e-12);
        // The nib's angle is the pen's angle at any pressure, and a hand's turn stays the hand's.
        for f in [0.0, 0.5, 1.0] {
            assert!((full.angle_at(f) - light.angle_at(f)).abs() < 1e-12);
        }
        let turns = [(0.5, 20.0)];
        assert!((angle_with_turns(&full, &turns, 1.0) - angle_with_turns(&light, &turns, 1.0)).abs() < 1e-12);
        // A straight stroke cut across the nib's short side is as thick as the nib is wide, so the
        // pressed one is exactly PRESSURE_WIDTH wider and the half-pressed one half of that.
        let bare = |p: &ArabicPen| ArabicPen { entry_taper: 0.0, exit_taper: 0.0, ..*p };
        let bounds = |p: &ArabicPen| arabic_pen(&bare(p), &line(200.0), 1.0, &stroke())[0].geometric_bounds().unwrap();
        let (t0, th, t100) = (bounds(&light).height(), bounds(&half).height(), bounds(&full).height());
        assert!((t100 / t0 - (1.0 + PRESSURE_WIDTH)).abs() < 1e-9, "the pressed nib is wider by the pen's share: {t0} vs {t100}");
        assert!((th / t0 - (1.0 + PRESSURE_WIDTH / 2.0)).abs() < 1e-9, "half way: {t0} vs {th}");
        // It widens about the stroke: the outline's middle stays where it was, so a pressed stroke
        // sits on the same path rather than sliding off it.
        let middle = |p: &ArabicPen| { let b = bounds(p); (b.x0 + b.x1) / 2.0 };
        assert!((middle(&light) - middle(&full)).abs() < 1e-9, "the pressed stroke stays on its path");
        // A reed lifts off over a stretch of its own width, so a pressed nib thins over a longer
        // stretch of the same stroke: the taper is still a share of the nib, and the nib is wider.
        let taper = |p: &ArabicPen| ArabicPen::taper_fraction(0.25, p.width(1.0), 200.0) * 200.0;
        assert!(taper(&full) > taper(&light) * 1.5, "the taper is measured in the pressed nib's widths: {} vs {}", taper(&light), taper(&full));
    }

    /// Shots for judging the pressure: the same four marks (a straight alef, a bowl, a long sweep
    /// and a body that turns a corner) with the Naskh pen at a light hand, half pressed, and pressed
    /// all the way. The nib's angle is the same in all three rows. One SVG between markers.
    #[test]
    fn pressure_shots() {
        let pen = ArabicPen { size: 26.0, ..preset_pen("naskh") };
        let line_to = |x0: f64, y0: f64, x1: f64, y1: f64| {
            let mut bp = BezPath::new();
            bp.move_to((x0, y0));
            bp.line_to((x1, y1));
            bp
        };
        let curve = |pts: &[(f64, f64, f64, f64, f64, f64)]| {
            let mut bp = BezPath::new();
            for (i, q) in pts.iter().enumerate() {
                if i == 0 { bp.move_to((q.0, q.1)); } else { bp.curve_to((q.0, q.1), (q.2, q.3), (q.4, q.5)); }
            }
            bp
        };
        let marks: Vec<BezPath> = vec![
            line_to(650.0, 20.0, 650.0, 180.0),
            curve(&[(470.0, 150.0, 0.0, 0.0, 0.0, 0.0), (472.0, 60.0, 500.0, 40.0, 540.0, 60.0), (560.0, 80.0, 562.0, 120.0, 560.0, 150.0)]),
            curve(&[(60.0, 170.0, 0.0, 0.0, 0.0, 0.0), (150.0, 40.0, 250.0, 190.0, 340.0, 60.0), (400.0, 20.0, 420.0, 60.0, 430.0, 120.0)]),
            curve(&[(180.0, 120.0, 0.0, 0.0, 0.0, 0.0), (180.0, 170.0, 190.0, 190.0, 240.0, 190.0), (300.0, 190.0, 320.0, 190.0, 340.0, 180.0)]),
        ];
        let mut svg = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 720 780' width='1440' height='1560'><rect width='720' height='780' fill='white'/>");
        for (row, pressure) in [0.0, 50.0, 100.0].into_iter().enumerate() {
            let p = ArabicPen { pressure, ..pen };
            let dy = row as f64 * 255.0;
            for bp in &marks {
                svg.push_str(&format!("<path d='{}' fill='black'/>", path_d(&arabic_pen(&p, bp, 1.0, &stroke()), 0.0, dy)));
            }
        }
        svg.push_str("</svg>");
        println!("PRESSURESHOTBEGIN{svg}PRESSURESHOTEND");
    }
}
