//! Logo Grid in the interface: its submenu (Object › Plug-ins › Logo Grid), which opens the
//! panel, and the panel itself. The panel holds the presets the Illustrator panel has, the grids
//! each one turns on and their measurements, and draws them with `addon.logogrid.draw` on the
//! selection; Clear runs `addon.logogrid.clear`. The grid itself is the engine's.

use craft::behavior::Mixed;
use craft::menu::Node;
use craft::ui::buttons::Button;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::{Shade, Text};
use craft::ui::form::Field;
use craft::ui::layout_components::Row;
use craft::ui::pickers::Select;
use craft::ui::style::Variant;
use craft::ui::text::NumberField;
use egui::Ui;
use serde_json::{Value, json};

use crate::VectorcraftApp;
use crate::menus::cp;
use crate::panels::{empty_state, section};

/// The panel's id (`window.panel {panel: "logoGrid"}`).
pub const ID: &str = "logoGrid";
/// The command that draws the grid.
pub const DRAW: &str = "addon.logogrid.draw";
/// The command that takes it away.
pub const CLEAR: &str = "addon.logogrid.clear";

/// Object › Plug-ins › Logo Grid.
pub fn menu() -> Vec<Node> {
    vec![cp("Logo Grid Panel", "window.panel", json!({ "panel": ID }))]
}

/// What the panel's controls hold, which lasts for the run.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    /// The preset last picked; the keys below are what it set until one of them is changed.
    pub preset: String,
    pub bounds: bool,
    pub clearspace: bool,
    pub modular: bool,
    pub align: bool,
    pub straight: bool,
    pub symmetry: bool,
    /// The clear space, as a share of the selection's longer side.
    pub clear_pct: f64,
    /// How many steps the modular grid has across that side.
    pub divisions: f64,
    /// How far past the selection the lines run, in the same share.
    pub margin: f64,
    /// The lines' weight (0: scaled to the logo).
    pub stroke: f64,
    /// "color", "mono" or "white".
    pub theme: String,
    /// Replace the grid an earlier draw left.
    pub replace: bool,
    /// What the last draw made, for the line under the buttons.
    pub last: Option<Summary>,
}

/// What a draw reports.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Summary {
    pub lines: u64,
    pub points: u64,
    pub sym: String,
}

impl Default for Form {
    fn default() -> Self {
        let mut form = Self {
            preset: "presentation".to_owned(),
            bounds: false,
            clearspace: false,
            modular: false,
            align: false,
            straight: false,
            symmetry: false,
            clear_pct: 25.0,
            divisions: 20.0,
            margin: 15.0,
            stroke: 0.0,
            theme: "color".to_owned(),
            replace: true,
            last: None,
        };
        form.apply_preset();
        form
    }
}

impl Form {
    /// Turns on the grids the preset has, as the Illustrator panel's presets do.
    fn apply_preset(&mut self) {
        let (bounds, clearspace, modular, align, straight, symmetry) = match self.preset.as_str() {
            "geometry" => (true, true, false, true, true, true),
            "arabic" => (true, false, false, false, false, true),
            "kufi" => (true, false, false, true, true, false),
            "qa" => (true, false, false, true, false, false),
            "all" => (true, true, true, true, true, true),
            // presentation
            _ => (true, false, false, true, true, true),
        };
        self.bounds = bounds;
        self.clearspace = clearspace;
        self.modular = modular;
        self.align = align;
        self.straight = straight;
        self.symmetry = symmetry;
    }

    /// What the command takes.
    fn params(&self) -> Value {
        json!({
            "preset": self.preset,
            "bounds": self.bounds,
            "clearspace": self.clearspace,
            "modular": self.modular,
            "align": self.align,
            "straight": self.straight,
            "symmetry": self.symmetry,
            "clearPct": self.clear_pct,
            "divisions": self.divisions,
            "margin": self.margin,
            "stroke": self.stroke,
            "theme": self.theme,
            "replace": self.replace,
        })
    }

    /// Takes what a draw reported.
    fn took(&mut self, r: &Value) {
        self.last = Some(Summary {
            lines: r["lines"].as_u64().unwrap_or(0),
            points: r["points"].as_u64().unwrap_or(0),
            sym: r["sym"].as_str().unwrap_or_default().to_owned(),
        });
    }
}

/// Draws the grid the form asks for on the selection.
pub(crate) fn draw(app: &mut VectorcraftApp, form: &mut Form) -> Result<(), String> {
    let r = app.run(DRAW, form.params())?;
    form.took(&r);
    Ok(())
}

/// Takes the grid away.
pub(crate) fn clear(app: &mut VectorcraftApp, form: &mut Form) -> Result<(), String> {
    app.run(CLEAR, json!({}))?;
    form.last = None;
    Ok(())
}

pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    if app.session.active().is_none() {
        empty_state(ui, "grid-3x3", tl!("No document"), tl!("Open a document to draw a logo grid."));
        return;
    }
    let selected = app.session.active().is_some_and(|d| !d.selection.is_empty());
    let mut form = std::mem::take(&mut app.addon_panels.logogrid);

    // The controls scroll and the buttons stay at the panel's foot: at the dock's width the panel is
    // taller than the room it is given, and a button below the fold is a button that is not there.
    let room = (ui.available_height() - 104.0).max(160.0);
    egui::ScrollArea::vertical().max_height(room).auto_shrink([false, false]).show(ui, |ui| {
        let presets = [
            Entry::new("presentation".to_owned(), tl!("Presentation")),
            Entry::new("geometry".to_owned(), tl!("Geometry")),
            Entry::new("arabic".to_owned(), tl!("Arabic logo")),
            Entry::new("kufi".to_owned(), tl!("Square Kufic")),
            Entry::new("qa".to_owned(), tl!("Quality check")),
            Entry::new("all".to_owned(), tl!("Everything")),
        ];
        let picked = Select::new(tl!("Preset"), Bind::given(Mixed::Same(form.preset.clone())), &presets).show(ui);
        if let Some(preset) = picked.events.committed() {
            form.preset = preset.clone();
            form.apply_preset();
        }

        section(tl!("Grids")).show(ui, |ui, _| {
            Checkbox::new(Bind::bound(&mut form.bounds)).label(tl!("Bounds and centre lines")).show(ui);
            Checkbox::new(Bind::bound(&mut form.clearspace)).label(tl!("Clear space")).show(ui);
            Checkbox::new(Bind::bound(&mut form.modular)).label(tl!("Modular grid")).show(ui);
            Checkbox::new(Bind::bound(&mut form.align)).label(tl!("Anchor alignment")).show(ui);
            Checkbox::new(Bind::bound(&mut form.straight)).label(tl!("Straight edge extensions")).show(ui);
            Checkbox::new(Bind::bound(&mut form.symmetry)).label(tl!("Symmetry axis")).show(ui);
        });

        // Each measurement is a field with its own name beside it, so a number is never left to guess
        // at.
        section(tl!("Measurements")).show(ui, |ui, _| {
            Field::new(tl!("Clear space %")).show(ui, |ui, _| {
                let clear = NumberField::new(tl!("Clear space %"), Bind::given(Some(form.clear_pct)))
                    .id_salt("logogrid-clear")
                    .range(5.0..=100.0)
                    .show(ui);
                if let Some(n) = clear.value().copied().flatten() {
                    form.clear_pct = n;
                }
            });
            Field::new(tl!("Grid divisions")).show(ui, |ui, _| {
                let divisions = NumberField::new(tl!("Grid divisions"), Bind::given(Some(form.divisions)))
                    .id_salt("logogrid-divisions")
                    .range(2.0..=200.0)
                    .show(ui);
                if let Some(n) = divisions.value().copied().flatten() {
                    form.divisions = n;
                }
            });
            Field::new(tl!("Line margin %")).show(ui, |ui, _| {
                let margin = NumberField::new(tl!("Line margin %"), Bind::given(Some(form.margin)))
                    .id_salt("logogrid-margin")
                    .range(0.0..=100.0)
                    .show(ui);
                if let Some(n) = margin.value().copied().flatten() {
                    form.margin = n;
                }
            });
            Field::new(tl!("Line weight")).show(ui, |ui, _| {
                let stroke = NumberField::new(tl!("Line weight"), Bind::given(Some(form.stroke)))
                    .id_salt("logogrid-stroke")
                    .range(0.0..=1000.0)
                    .show(ui);
                if let Some(n) = stroke.value().copied().flatten() {
                    form.stroke = n;
                }
            });
        });

        let themes =
            [Entry::new("color".to_owned(), tl!("Color")), Entry::new("mono".to_owned(), tl!("Grey")), Entry::new("white".to_owned(), tl!("White"))];
        let theme = Select::new(tl!("Colors"), Bind::given(Mixed::Same(form.theme.clone())), &themes).show(ui);
        if let Some(theme) = theme.events.committed() {
            form.theme = theme.clone();
        }
        Checkbox::new(Bind::bound(&mut form.replace)).label(tl!("Replace the last grid")).show(ui);
    });

    // The foot: the two buttons, what they say about the last draw, and the hint while nothing is
    // selected.
    ui.separator();
    let (mut drew, mut cleared) = (false, false);
    Row::new().show(ui, |ui, _| {
        drew = Button::new(tl!("Draw Grid")).variant(Variant::PRIMARY).enabled(selected).show(ui).clicked();
        cleared = Button::new(tl!("Clear Grid")).show(ui).clicked();
    });
    if !selected {
        Text::new(tl!("Select a logo, then Draw Grid.")).shade(Shade::Muted).show(ui);
    }

    let mut failure = None;
    if drew && let Err(e) = draw(app, &mut form) {
        failure = Some(e);
    }
    if cleared && let Err(e) = clear(app, &mut form) {
        failure = Some(e);
    }
    if let Some(last) = &form.last {
        let sym = if last.sym.is_empty() { tl!("none") } else { last.sym.as_str() };
        Text::new(format!("{} {} · {} {} · {}", tl!("Lines"), last.lines, tl!("Points"), last.points, sym)).shade(Shade::Muted).show(ui);
    }

    app.addon_panels.logogrid = form;
    if let Some(e) = failure {
        app.status(e);
    }
}
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_shot;
