//! Kasheeda's rail on look: the accent's solid fill under the strong ink.

use craft_theme::variant::Tone;
use craft_theme::{Emphasis, Stateful, States, Variant};

use crate::style::{StyleCx, VariantParts};

/// The on look of Kasheeda's rail: `accent.solid` with `text.on_strong` on it, as the approved comp
/// draws the active tool. The disabled ink follows the soft accent look's.
pub(crate) fn on_parts(cx: &StyleCx<'_>) -> VariantParts {
    let soft = cx.with_variant(Variant::look(Emphasis::Soft, Tone::Accent)).variant_look();
    let colors = &cx.tokens.color;
    let fill = cx.color(colors.accent.solid);
    let ink = cx.color(colors.text.on_strong);
    VariantParts { fill: Stateful::new(fill), text: Stateful::new(ink).off(States::new(ink, ink, ink, soft.text.off.disabled)), ..soft }
}
