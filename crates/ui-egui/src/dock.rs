//! Panel bodies: what the dock area ([`crate::panel_docking`]) draws inside a docked, floating or
//! flyout panel.

use craft::ui::contract::{Props as _, Scroll, Show as _, ShowContainer as _};
use craft::ui::display::{Shade, Text};
use craft::ui::layout_components::Stack;
use egui::Ui;

use crate::state::DockTab;
use crate::{VectorcraftApp, panels};

/// Panel `id`'s contents in the room its group gives it; content taller than the group scrolls in
/// the group's body.
pub(crate) fn panel_body(app: &mut VectorcraftApp, ui: &mut Ui, id: &str) {
    // The dock's own dispatch, so Properties and Layers are timed with the rest: they have their
    // own bodies and never reach `show_icon_panel`.
    #[cfg(test)]
    let started = craft::platform::clock::monotonic_ms();
    panel_body_inner(app, ui, id);
    #[cfg(test)]
    crate::test_perf::panel_ms(id, craft::platform::clock::monotonic_ms() - started);
}

fn panel_body_inner(app: &mut VectorcraftApp, ui: &mut Ui, id: &str) {
    match DockTab::from_id(id) {
        // The floating card is the one that draws the body while it is open: a docked tab beside it
        // would draw the same sections a second time in the same frame for a panel that is already
        // on screen.
        Some(DockTab::Properties) if crate::kasheeda_floating::properties_shown(app) => {
            Text::new(tl!("This panel is open as a card")).shade(Shade::Muted).show(ui);
        }
        Some(DockTab::Properties) => panels::properties::show(app, ui),
        Some(DockTab::Layers) => panels::layers::show(app, ui),
        Some(DockTab::Libraries) => panels::libraries(app, ui),
        None if matches!(
            id,
            "align"
                | "attributes"
                | "blend"
                | "character"
                | "color"
                | "docInfo"
                | "arabicWord"
                | "magicWand"
                | "openType"
                | "paragraph"
                | "pathfinder"
                | "patternOptions"
                | "stroke"
                | "tabs"
                | "transform"
                | "transparency"
        ) =>
        {
            // These panels lay out forms. Collection panels own their scrolling viewport
            // and reserve their own footer outside it.
            Stack::new().id_salt(id).fill().scroll(Scroll::vertical()).show(ui, |ui, _| panels::show_icon_panel(app, ui, id));
        }
        None => panels::show_icon_panel(app, ui, id),
    }
}
