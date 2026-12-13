//! An outlined stroke that keeps the stroke it came from.
//!
//! Object › Path › Outline Stroke (and Expand's Stroke option) replaces a stroke by the filled
//! outline of its path. With the source kept here, the outline can go back to the stroke it was
//! made from (`object.path.returnToStroke`), and the object knows which of its two
//! representations the editing tools work on ([`OutlineMode`]).

use serde::{Deserialize, Serialize};
use vectorcraft_geom::{FillRule, PathData};

use crate::Appearance;

/// Which of an outlined stroke's two representations its editing tools work on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutlineMode {
    /// The Direct Selection tool edits the source path (the centre line); the outline follows it.
    #[default]
    Brush,
    /// The Direct Selection tool edits the outline itself.
    Outline,
}

/// The stroke an outline was made from: the path the brush drew and the appearance it had.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutlinedStroke {
    /// The path the stroke was drawn on: the centre line the outline was swept from.
    pub source: PathData,
    /// The source path's fill rule, as the outline's geometry was built with.
    #[serde(default)]
    pub rule: FillRule,
    /// The appearance the object had before outlining: its fills, strokes, effects and opacity,
    /// which returning to the stroke puts back.
    pub appearance: Appearance,
    /// Which representation the editing tools work on.
    #[serde(default)]
    pub mode: OutlineMode,
}
