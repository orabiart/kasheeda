//! An Arabic reed pen stroke that keeps how it was drawn.
//!
//! `path.arabicPen` sweeps a fitted spine with the reed pen and adds the result as one filled path.
//! The fill alone cannot be drawn again: the nib's angle where the hand turned it, and the spine it
//! was swept along, are gone. With them kept here the stroke can be drawn again from a changed
//! angle (`path.arabicPen.turn`), the way an outlined stroke keeps its centre line to go back to
//! the stroke it came from.
//!
//! A stroke written before this record existed has none, and is a plain path: nothing refuses it.

use serde::{Deserialize, Serialize};
use vectorcraft_geom::PathData;

/// The reed pen a stroke was swept with: the numbers Tool Options gives it, and where the hand
/// turned it while writing. Angles are degrees counter-clockwise on the page, sizes in document
/// units, tapers as a share of the stroke's length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NibPen {
    /// The nib's width in the body of the stroke.
    pub size: f64,
    /// Minor over major axis of the nib, 0.01..=1. A reed pen is flat: about 0.1 to 0.2.
    pub roundness: f64,
    /// The nib's angle where the spine starts.
    #[serde(default)]
    pub angle_start: f64,
    /// The nib's angle where the spine ends.
    #[serde(default)]
    pub angle_end: f64,
    /// Share of the spine's length the entry thins in over, 0..=0.5.
    #[serde(default)]
    pub entry_taper: f64,
    /// Share of the spine's length the exit thins out over, 0..=0.5.
    #[serde(default)]
    pub exit_taper: f64,
    /// Width kept at the very end of the exit taper as a fraction of `size`.
    #[serde(default)]
    pub hairline: f64,
    /// Width at the very start of the entry as a fraction of `size`.
    #[serde(default)]
    pub entry_floor: f64,
    /// Whether the nib is cut flat (a rectangle) instead of round (an ellipse). A stroke written
    /// before the shape was kept has a round nib.
    #[serde(default)]
    pub nib_rect: bool,
    /// How dry the pen runs, 0..=100: the nib's width cut into ribs with gaps between them. A
    /// stroke written before the dryness was kept was drawn wet.
    #[serde(default)]
    pub dryness: f64,
    /// Where the hand turned the pen: `(t, angle)` with `t` from 0 at the spine's start to 1 at its
    /// end, rising. Empty for a stroke written with the pen held at one angle.
    #[serde(default)]
    pub turns: Vec<(f64, f64)>,
    /// How hard the hand pressed, 0..=100: a press widens the nib, and 0 is a stroke written before
    /// the pressure was kept.
    #[serde(default)]
    pub pressure: f64,
    /// How far the nib turned with the way the stroke travelled, 0..=100: 0 is the nib held at one
    /// angle on the page, which is how every stroke written before this was kept was drawn.
    #[serde(default)]
    pub follow: f64,
}

/// An Arabic reed pen stroke: the spine it was swept along and the pen that swept it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArabicPenStroke {
    /// The centre line the outline was swept from.
    pub spine: PathData,
    /// The pen, with the turns the hand made.
    pub pen: NibPen,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stroke keeps its pen through a file, and a stroke written before the record existed reads
    /// as one with none.
    #[test]
    fn the_pen_round_trips_and_an_old_stroke_has_none() {
        let pen = NibPen {
            size: 12.0,
            roundness: 0.15,
            angle_start: 70.0,
            angle_end: 40.0,
            entry_taper: 0.08,
            exit_taper: 0.25,
            hairline: 0.12,
            entry_floor: 0.6,
            nib_rect: true,
            dryness: 65.0,
            turns: vec![(0.5, 15.0)],
            pressure: 0.0,
            follow: 25.0,
        };
        let text = serde_json::to_string(&pen).unwrap();
        assert_eq!(serde_json::from_str::<NibPen>(&text).unwrap(), pen);
        // Every field but the size and the roundness may be left out: a file from a build that kept
        // fewer of them still reads, with the pen's defaults where it says nothing.
        let lean: NibPen = serde_json::from_str(r#"{"size": 8.0, "roundness": 0.2}"#).unwrap();
        assert_eq!((lean.angle_start, lean.turns.len()), (0.0, 0));
        // A pen that kept neither a shape nor a dryness is the round, wet nib it always was.
        assert!(!lean.nib_rect && lean.dryness == 0.0);
        let old: Option<ArabicPenStroke> = serde_json::from_str("null").unwrap();
        assert!(old.is_none());
    }
}
