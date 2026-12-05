//! Arabic Word panel (Window › Arabic Word): type a word, pick the pen (Naskh or Thuluth) and a
//! size, and Place Word draws it joined on one baseline as a path in the active document
//! (`shape.arabicWord`). The letterforms are the private Qalam data in `vectorcraft-brush`.

use craft::behavior::Mixed;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use craft::ui::display::{Shade, Text};
use craft::ui::pickers::Select;
use craft::ui::style::Variant;
use craft::ui::text::{NumberField, TextField};
use egui::Ui;
use serde_json::json;

use super::{pstate, set_pstate};
use crate::VectorcraftApp;

pub const ID: &str = "arabicWord";

/// The longest text the panel takes, in characters.
const MAX_TEXT: usize = 100;

/// What the panel's controls hold, kept in the window's memory (not document state).
#[derive(Clone, Debug, PartialEq)]
struct Form {
    text: String,
    style: String,
    size: f64,
}

impl Default for Form {
    fn default() -> Self {
        Self { text: String::new(), style: "naskh".to_owned(), size: 120.0 }
    }
}

pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut form: Form = pstate(&ctx, ID);
    let before = form.clone();

    let typed = TextField::new(tl!("Arabic text"), Bind::given(Mixed::Same(form.text.clone())))
        .placeholder(tl!("Type an Arabic word"))
        .keeps_on_escape()
        .limit(MAX_TEXT)
        .show(ui);
    if let Some(text) = typed.events.value() {
        form.text = text.clone();
    }

    let pens = [Entry::new("naskh".to_owned(), tl!("Naskh")), Entry::new("thuluth".to_owned(), tl!("Thuluth"))];
    let pick = Select::new(tl!("Pen"), Bind::given(Mixed::Same(form.style.clone())), &pens).show(ui);
    if let Some(style) = pick.events.committed() {
        form.style = style.clone();
    }

    let size = NumberField::new(tl!("Size:"), Bind::given(Some(form.size))).id_salt("arabic-word-size").range(8.0..=2000.0).show(ui);
    if let Some(n) = size.value().copied().flatten() {
        form.size = n;
    }

    let has_text = !form.text.trim().is_empty();
    if Button::new(tl!("Place Word")).variant(Variant::PRIMARY).enabled(has_text).show(ui).clicked() {
        // Left edge 20 pt in, baseline low enough that the tallest letters (about 0.76 of the size) fit.
        let params = json!({ "text": form.text, "style": form.style, "size": form.size, "x": 20.0, "y": 20.0 + form.size * 0.8 });
        if let Err(e) = app.run("shape.arabicWord", params) {
            app.status(e.to_string());
        }
    }
    if !has_text {
        Text::new(tl!("Type a word, choose a pen, then Place Word.")).shade(Shade::Muted).show(ui);
    }

    if form != before {
        set_pstate(&ctx, ID, form);
    }
}
