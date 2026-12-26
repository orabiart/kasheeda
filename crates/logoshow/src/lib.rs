//! Kasheeda's logo show: the construction sheet drawn around a logo.
//!
//! A *show* is the artwork a designer hands over with a mark: the grid it was drawn on, the
//! construction points, the circle chain that measures it, the space that must stay clear around
//! it, its dimensions and its colours. This crate holds the geometry only — no egui, no document,
//! no commands — so the numbers can be checked without a window, and the engine command that
//! turns a show into document objects is a thin layer over [`build`].
//!
//! Coordinates are document points (1/72 in), y pointing down, like the rest of the app.
//!
//! The circle chain is built from the mark's own measure rather than from an arbitrary centre: the
//! base circle's diameter is the logo's height (its largest element), it is tangent to the box's
//! top edge, and every circle after it is the previous diameter over [`PHI`], tangent to the same
//! edge. The chain therefore reads as a proportional study of the mark, not as rings drawn round it.
#![forbid(unsafe_code)]

/// The golden ratio.
pub const PHI: f64 = 1.618_033_988_749_894_8;

/// Two document points are the same construction point within this distance.
const SAME_POINT: f64 = 1e-6;

/// A point in document space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// The distance to another point.
    pub fn distance(self, other: Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

/// An axis-aligned rectangle in document space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    /// The smallest rectangle holding every point, or `None` when there are none.
    pub fn around(points: &[Point]) -> Option<Self> {
        let first = points.first()?;
        let mut min_x = first.x;
        let mut min_y = first.y;
        let mut max_x = first.x;
        let mut max_y = first.y;
        for p in points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        Some(Self::new(min_x, min_y, max_x - min_x, max_y - min_y))
    }

    pub fn max_x(self) -> f64 {
        self.x + self.w
    }

    pub fn max_y(self) -> f64 {
        self.y + self.h
    }

    pub fn centre(self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// The same rectangle grown by `by` on every side.
    pub fn grown(self, by: f64) -> Self {
        Self::new(self.x - by, self.y - by, self.w + 2.0 * by, self.h + 2.0 * by)
    }

    /// Whether `other` lies inside this rectangle (touching its edges counts).
    pub fn holds(self, other: Rect) -> bool {
        other.x >= self.x - SAME_POINT
            && other.y >= self.y - SAME_POINT
            && other.max_x() <= self.max_x() + SAME_POINT
            && other.max_y() <= self.max_y() + SAME_POINT
    }
}

/// A straight guide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub a: Point,
    pub b: Point,
}

/// A construction circle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub centre: Point,
    pub radius: f64,
}

impl Circle {
    /// The circle's topmost point.
    pub fn top(self) -> Point {
        Point::new(self.centre.x, self.centre.y - self.radius)
    }
}

/// A measured distance, drawn beside the mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimension {
    pub a: Point,
    pub b: Point,
    /// The distance in document points.
    pub value: f64,
}

/// Which parts of a show are drawn. A part that is off is left out of [`Show`] entirely, so the
/// caller writes no objects for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    pub grid: bool,
    pub circles: bool,
    pub clear_space: bool,
    pub dimensions: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Self { grid: true, circles: true, clear_space: true, dimensions: true }
    }
}

/// What to draw, and with which numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub parts: Parts,
    /// Where the grid's lines fall, as fractions of the box across and down. `1.0 / 3.0` puts a
    /// line a third of the way in.
    pub grid_divisions: Vec<f64>,
    /// How many circles the chain may hold at most; it also stops once a circle is under a
    /// twentieth of the box's height.
    pub circle_count: usize,
    /// The clear space as a fraction of the logo's height: `0.25` is a quarter of it.
    pub clear_space: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            parts: Parts::default(),
            grid_divisions: vec![1.0 / 3.0, 2.0 / 3.0, 1.0 / PHI, 1.0 - 1.0 / PHI],
            circle_count: 7,
            clear_space: 0.25,
        }
    }
}

/// Everything a show draws, in document space.
#[derive(Clone, Debug, Default)]
pub struct Show {
    /// The mark's own box.
    pub bounds: Rect,
    /// Every vertex of the mark, each one drawn once.
    pub points: Vec<Point>,
    pub grid: Vec<Segment>,
    pub circles: Vec<Circle>,
    /// The rectangle that must stay empty around the mark.
    pub clear_space: Option<Rect>,
    /// The one-unit square in the band above the mark, which shows what the clear space measures.
    pub unit: Option<Rect>,
    pub dimensions: Vec<Dimension>,
}

impl Show {
    /// The box every part of the show falls inside: the clear space when it is drawn, the mark
    /// otherwise.
    pub fn extent(&self) -> Rect {
        match self.clear_space {
            Some(space) => space,
            None => self.bounds,
        }
    }
}

/// Every vertex of the given outlines, each one once, in the order they are first seen.
pub fn construction_points(outlines: &[Vec<Point>]) -> Vec<Point> {
    let mut points: Vec<Point> = Vec::new();
    for outline in outlines {
        for p in outline {
            if !points.iter().any(|q| q.distance(*p) <= SAME_POINT) {
                points.push(*p);
            }
        }
    }
    points
}

/// The grid: a line across the box and a line down it at each division.
pub fn grid(bounds: Rect, divisions: &[f64]) -> Vec<Segment> {
    let mut lines = Vec::new();
    for f in divisions {
        if !(0.0..=1.0).contains(f) {
            continue;
        }
        let x = bounds.x + bounds.w * f;
        lines.push(Segment {
            a: Point::new(x, bounds.y),
            b: Point::new(x, bounds.max_y()),
        });
        let y = bounds.y + bounds.h * f;
        lines.push(Segment {
            a: Point::new(bounds.x, y),
            b: Point::new(bounds.max_x(), y),
        });
    }
    lines
}

/// The circle chain: the mark's height as the base diameter, tangent to the box's top edge, then
/// each diameter over [`PHI`], tangent to the same edge.
pub fn golden_circles(bounds: Rect, count: usize) -> Vec<Circle> {
    let centre_x = bounds.x + bounds.w / 2.0;
    let smallest = bounds.h / 20.0;
    let mut circles = Vec::new();
    let mut diameter = bounds.h;
    while circles.len() < count && diameter >= smallest {
        let radius = diameter / 2.0;
        circles.push(Circle {
            centre: Point::new(centre_x, bounds.y + radius),
            radius,
        });
        diameter /= PHI;
    }
    circles
}

/// The clear space around the mark, and the one-unit square that shows its size.
///
/// The square sits in the band above the mark, against the mark's top-left corner, so the band it
/// measures is the band it sits in.
pub fn clear_space(bounds: Rect, unit_fraction: f64) -> (Rect, Rect) {
    let unit = (bounds.h * unit_fraction).max(0.0);
    let space = bounds.grown(unit);
    let square = Rect::new(bounds.x - unit, bounds.y - unit, unit, unit);
    (space, square)
}

/// The mark's width and height, drawn under and beside it.
pub fn dimensions(bounds: Rect, gap: f64) -> Vec<Dimension> {
    let under = bounds.max_y() + gap;
    let beside = bounds.x - gap;
    vec![
        Dimension {
            a: Point::new(bounds.x, under),
            b: Point::new(bounds.max_x(), under),
            value: bounds.w,
        },
        Dimension {
            a: Point::new(beside, bounds.y),
            b: Point::new(beside, bounds.max_y()),
            value: bounds.h,
        },
    ]
}

/// Build the show around a mark whose vertices are `outlines`, or `None` when there is nothing to
/// measure.
pub fn build(outlines: &[Vec<Point>], options: &Options) -> Option<Show> {
    let points = construction_points(outlines);
    let bounds = Rect::around(&points)?;
    let mut show = Show { bounds, points, ..Show::default() };
    if options.parts.grid {
        show.grid = grid(bounds, &options.grid_divisions);
    }
    if options.parts.circles {
        show.circles = golden_circles(bounds, options.circle_count);
    }
    if options.parts.clear_space {
        let (space, square) = clear_space(bounds, options.clear_space);
        show.clear_space = Some(space);
        show.unit = Some(square);
    }
    if options.parts.dimensions {
        let gap = show.extent().h * 0.06 + bounds.h * 0.04;
        show.dimensions = dimensions(bounds, gap);
    }
    Some(show)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark() -> Vec<Vec<Point>> {
        // A tall, rectangular mark: wider at the foot than at the head.
        vec![vec![
            Point::new(0.0, 0.0),
            Point::new(675.7, 0.0),
            Point::new(675.7, 1000.0),
            Point::new(0.0, 1000.0),
        ]]
    }

    #[test]
    fn the_chain_is_built_on_the_marks_height() {
        let bounds = Rect::around(&mark()[0]).expect("a box");
        let circles = golden_circles(bounds, 7);
        assert!(circles.len() > 1, "a chain of more than one circle");
        assert!(
            (circles[0].radius * 2.0 - bounds.h).abs() < 1e-9,
            "the base diameter is the mark's height"
        );
        for pair in circles.windows(2) {
            let (outer, inner) = (pair[0], pair[1]);
            assert!(
                (outer.radius / inner.radius - PHI).abs() < 1e-9,
                "each circle is the one before it over phi"
            );
            assert!(
                (inner.top().y - outer.top().y).abs() < 1e-9,
                "every circle is tangent to the same edge"
            );
        }
    }

    #[test]
    fn the_chain_stops_at_the_count_and_at_the_smallest_circle() {
        let bounds = Rect::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(golden_circles(bounds, 3).len(), 3);
        let all = golden_circles(bounds, 40);
        assert!(all.len() < 40, "the chain stops before the count");
        let smallest = all.last().map(|c| c.radius).unwrap_or_default();
        assert!(smallest * 2.0 >= bounds.h / 20.0, "no circle under a twentieth of the box");
    }

    #[test]
    fn clear_space_surrounds_the_mark_evenly() {
        let bounds = Rect::new(10.0, 20.0, 300.0, 400.0);
        let (space, unit) = clear_space(bounds, 0.25);
        assert!(space.holds(bounds), "the mark sits inside its clear space");
        let margin = 400.0 * 0.25;
        assert!((bounds.x - space.x - margin).abs() < 1e-9);
        assert!((space.max_x() - bounds.max_x() - margin).abs() < 1e-9);
        assert!((bounds.y - space.y - margin).abs() < 1e-9);
        assert!((space.max_y() - bounds.max_y() - margin).abs() < 1e-9);
        assert!(
            (unit.max_y() - bounds.y).abs() < 1e-9 && (unit.max_x() - bounds.x).abs() < 1e-9,
            "the unit square sits against the mark's top-left corner"
        );
    }

    #[test]
    fn the_grid_draws_inside_the_box() {
        let bounds = Rect::new(0.0, 0.0, 100.0, 200.0);
        let lines = grid(bounds, &[0.5, 1.0 / 3.0, 2.0]);
        assert_eq!(lines.len(), 4, "two divisions, each a line across and a line down");
        for line in &lines {
            assert!(bounds.holds(Rect::around(&[line.a, line.b]).unwrap_or(bounds)));
        }
    }

    #[test]
    fn a_vertex_seen_twice_is_one_construction_point() {
        let outlines = vec![
            vec![Point::new(0.0, 0.0), Point::new(10.0, 0.0)],
            vec![Point::new(10.0, 0.0), Point::new(0.0, 10.0)],
        ];
        assert_eq!(construction_points(&outlines).len(), 3);
    }

    #[test]
    fn parts_that_are_off_are_left_out() {
        let options = Options {
            parts: Parts { grid: false, circles: false, clear_space: false, dimensions: false },
            ..Options::default()
        };
        let show = build(&mark(), &options).expect("a show");
        assert!(show.grid.is_empty() && show.circles.is_empty() && show.dimensions.is_empty());
        assert!(show.clear_space.is_none() && show.unit.is_none());
        assert_eq!(show.extent(), show.bounds, "with no clear space the mark is the whole show");
    }

    #[test]
    fn nothing_to_measure_builds_nothing() {
        assert!(build(&[], &Options::default()).is_none());
    }

    #[test]
    fn the_whole_show_stays_inside_the_clear_space() {
        let options = Options::default();
        let show = build(&mark(), &options).expect("a show");
        let space = show.extent();
        assert!(space.holds(show.bounds));
        for circle in &show.circles {
            assert!(
                circle.top().y >= show.bounds.y - 1e-9,
                "the circles hang from the mark's top edge, inside the sheet"
            );
        }
        for point in &show.points {
            assert!(space.holds(Rect::new(point.x, point.y, 0.0, 0.0)));
        }
    }
}
