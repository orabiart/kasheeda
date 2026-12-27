//! What Logo Grid reads of the selection: every anchor point of its paths, in the order they are
//! read, and every straight segment, as its two ends. Guides, clipping paths and the grid layers
//! themselves are left out, as the Illustrator panel leaves them out.

use vectorcraft_doc::{Document, NodeId, NodeKind};
use vectorcraft_geom::Point;

use super::{LAYER, LEGACY_LAYER};

/// The selection's geometry.
#[derive(Default)]
pub(super) struct Scan {
    /// Every anchor point of the selected paths.
    pub points: Vec<Point>,
    /// Every straight segment, as its two ends.
    pub straight: Vec<(Point, Point)>,
}

impl Scan {
    /// Reads `ids` and everything inside them.
    pub fn of(d: &Document, ids: &[NodeId]) -> Self {
        let mut scan = Self::default();
        for id in ids {
            // A grid an earlier draw left is not artwork: its lines are not anchors to align to.
            // The lines sit on the grid layer's own sublayers, so the whole ancestry is read and
            // not only the nearest layer.
            if in_grid(d, *id) {
                continue;
            }
            scan.walk(d, *id);
        }
        scan
    }

    fn walk(&mut self, d: &Document, id: NodeId) {
        let Some(n) = d.node(id) else { return };
        match &n.kind {
            NodeKind::Path { path, clipping, guide, .. } => {
                if *clipping || *guide {
                    return;
                }
                for sub in &path.subpaths {
                    for anchor in sub.anchors.iter() {
                        self.points.push(anchor.p);
                    }
                    let count = sub.segment_count();
                    for i in 0..count {
                        if !sub.segment_is_line(i) {
                            continue;
                        }
                        let Some(a) = sub.anchors.get(i) else { continue };
                        let Some(b) = sub.anchors.get((i + 1) % sub.anchors.len()) else { continue };
                        self.straight.push((a.p, b.p));
                    }
                }
            }
            _ => {
                if let Some(children) = n.children() {
                    for c in children {
                        self.walk(d, c.id);
                    }
                }
            }
        }
    }
}

/// Whether `name` is one of the grid layers.
fn is_grid(name: Option<&str>) -> bool {
    name == Some(LAYER) || name == Some(LEGACY_LAYER)
}

/// Whether `id` or any layer above it is a grid layer.
fn in_grid(d: &Document, id: NodeId) -> bool {
    d.ancestry(id)
        .is_some_and(|a| a.iter().any(|i| d.node(*i).is_some_and(|n| is_grid(n.name.as_deref()))))
}
