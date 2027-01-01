//! A logo show's numbers, kept with the object it drew.
//!
//! The sheet is one path, so changing the grid's divisions or the clear space afterwards means
//! drawing it again: the object keeps the outlines it was built from and the numbers it was built
//! with, and `logo.update` redraws the sheet in place from them. Without this the panel would have
//! nothing to show and no way to change anything but by undoing the whole call.

use serde::{Deserialize, Serialize};

/// What a show was drawn with, and the mark it was drawn around.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogoShow {
    /// The grid the mark was drawn on.
    pub grid: bool,
    /// The chain of circles that measures the mark.
    pub circles: bool,
    /// The mark's width and height, drawn beside it.
    pub dimensions: bool,
    /// The empty band kept around the mark.
    pub clear_space: bool,
    /// Where the grid's lines fall, as fractions of the mark's box across and down.
    pub divisions: Vec<f64>,
    /// The band's width, as a fraction of the mark's height.
    pub clear_fraction: f64,
    /// The construction lines' width, in points.
    pub weight: f64,
    /// The mark's outlines the sheet was built from, one point list per subpath, as `[x, y]`.
    pub outlines: Vec<Vec<[f64; 2]>>,
    /// The measured dimensions drawn beside the mark, so a redraw can take them away and draw them
    /// again on the new numbers. Empty when the sheet has none.
    #[serde(default)]
    pub dimension_ids: Vec<u64>,
}
