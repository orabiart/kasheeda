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
/// The word the panel last placed: the node it made, its parameters, and where it was put. The
/// canvas reads it to draw a handle on each join, and a dragged handle rebuilds the word from these
/// same values.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placed {
    pub id: u64,
    pub text: String,
    pub style: String,
    pub size: f64,
    pub x: f64,
    pub y: f64,
    /// The joins this word stretches: the letter each one follows, and its length in the
    /// letterforms' units (about 50 to the em).
    pub kashidas: Vec<(usize, f64)>,
    /// The letters drawn in a form of their own: the letter's place in the word, and the form
    /// (n isolated, i initial, m medial, f final).
    pub alternates: Vec<(usize, char)>,
}

#[derive(Clone, Debug, PartialEq)]
struct Form {
    text: String,
    style: String,
    size: f64,
    /// The join a kashida stretches: 0 for none, else the 1-based index of the letter it follows.
    join: f64,
    /// How much that join stretches, in points on the page.
    stretch: f64,
    /// The word the last Place Word made, kept for the canvas handles.
    placed: Option<Placed>,
    /// The letter being drawn another way: 1 for the first letter of the word, 0 for none.
    letter: f64,
    /// The form that letter takes: "auto" as its neighbours shape it, else n, i, m or f.
    form: String,
}

impl Default for Form {
    fn default() -> Self {
        Self { text: String::new(), style: "naskh".to_owned(), size: 120.0, join: 0.0, stretch: 0.0, placed: None, letter: 0.0, form: "auto".to_owned() }
    }
}

pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut form: Form = pstate(&ctx, ID);
    let before = form.clone();

    // KASHEEDA: the pen comes first in the panel, not after the word's fields: a calligrapher
    // opens this panel for the pen, and everything it holds was below the panel's edge.
    pen_section(app, ui);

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

    let size = named(ui, tl!("Size:"), |ui| {
        NumberField::new(tl!("Size:"), Bind::given(Some(form.size))).id_salt("arabic-word-size").range(8.0..=2000.0).show(ui)
    });
    if let Some(n) = size.value().copied().flatten() {
        form.size = n;
    }

    // The kashida: which join stretches, and by how much. 0 leaves every join as the pen drew it.
    let join = named(ui, tl!("Kashida Join"), |ui| {
        NumberField::new(tl!("Kashida Join"), Bind::given(Some(form.join))).id_salt("arabic-word-join").range(0.0..=20.0).show(ui)
    });
    if let Some(n) = join.value().copied().flatten() {
        form.join = n;
    }
    let stretch = named(ui, tl!("Kashida Length"), |ui| {
        NumberField::new(tl!("Kashida Length"), Bind::given(Some(form.stretch))).id_salt("arabic-word-stretch").range(0.0..=400.0).show(ui)
    });
    if let Some(n) = stretch.value().copied().flatten() {
        form.stretch = n;
    }

    let has_text = !form.text.trim().is_empty();
    if Button::new(tl!("Place Word")).variant(Variant::PRIMARY).enabled(has_text).show(ui).clicked() {
        // Left edge 20 pt in, baseline low enough that the tallest letters (about 0.76 of the size) fit.
        let (x, y) = (20.0, 20.0 + form.size * 0.8);
        // The letterforms are about 50 units to the em, so a length in points is that many units.
        let mut kashidas: Vec<(usize, f64)> = Vec::new();
        let after = form.join.round().max(0.0) as usize;
        if after >= 1 && form.stretch > 0.0 {
            kashidas.push((after - 1, form.stretch * 50.0 / form.size.max(8.0)));
        }
        let mut params = json!({ "text": form.text, "style": form.style, "size": form.size, "x": x, "y": y });
        if !kashidas.is_empty() {
            params["kashidas"] = json!(kashidas.iter().map(|(a, l)| json!({ "after": a, "length": l })).collect::<Vec<_>>());
        }
        match app.run("shape.arabicWord", params) {
            Ok(v) => {
                if let Some(id) = v.get("id").and_then(|x| x.as_u64()) {
                    form.placed = Some(Placed { id, text: form.text.clone(), style: form.style.clone(), size: form.size, x, y, kashidas, alternates: Vec::new() });
                    form.letter = 0.0;
                    form.form = "auto".to_owned();
                }
            }
            Err(e) => app.status(e.to_string()),
        }
    }
    // The letters of the word last placed: pick one and draw it in a form of its own. A letter that
    // can be drawn another way carries a badge on its own, and one drawn in a form its neighbours did
    // not ask for keeps a stronger one, so the control is found without being looked for.
    let mut rebuild_now: Option<Placed> = None;
    if let Some(placed) = form.placed.clone() {
        let letters = vectorcraft_brush::qalam::word_letters(&placed.text);
        if !letters.is_empty() {
            Text::new(tl!("Letters")).show(ui);
            let mut picked: Option<usize> = None;
            ui.horizontal_wrapped(|ui| {
                // The word reads right to left, so the first letter is drawn at the right.
                for i in (0..letters.len()).rev() {
                    let letter = &letters[i];
                    // A space is one of the tokens the word is laid out from, so the letters keep
                    // their places, but there is nothing to pick: it is a gap, drawn as one.
                    if letter.chars().all(char::is_whitespace) {
                        ui.add_space(6.0);
                        continue;
                    }
                    let carries = placed.alternates.iter().find(|(at, _)| *at == i).map(|(_, f)| *f);
                    let mut label = letter.clone();
                    if carries.is_some() {
                        label.push('\u{2022}');
                    }
                    let selected = form.letter.round().max(0.0) as usize == i + 1;
                    let button = Button::new(label).variant(if selected { Variant::PRIMARY } else { Variant::SECONDARY });
                    if button.show(ui).clicked() {
                        picked = Some(i);
                    }
                }
            });
            if let Some(i) = picked {
                form.letter = (i + 1) as f64;
                form.form = placed.alternates.iter().find(|(at, _)| *at == i).map(|(_, f)| f.to_string()).unwrap_or_else(|| "auto".to_owned());
            }
            let forms = [
                Entry::new("auto".to_owned(), tl!("As drawn")),
                Entry::new("n".to_owned(), tl!("Isolated")),
                Entry::new("i".to_owned(), tl!("Initial")),
                Entry::new("m".to_owned(), tl!("Medial")),
                Entry::new("f".to_owned(), tl!("Final")),
            ];
            let pick = Select::new(tl!("Letter form"), Bind::given(Mixed::Same(form.form.clone())), &forms).show(ui);
            if let Some(choice) = pick.events.committed() {
                form.form = choice.clone();
                let at = form.letter.round().max(0.0) as usize;
                if at >= 1 {
                    let mut next = placed.clone();
                    next.alternates = alternate_list(&placed, at - 1, &form.form);
                    rebuild_now = Some(next);
                }
            }
        }
    }
    if !has_text {
        Text::new(tl!("Type a word, choose a pen, then Place Word.")).shade(Shade::Muted).show(ui);
    }

    if let Some(next) = rebuild_now {
        form.placed = Some(next.clone());
        rebuild(app, &next);
    }

    if form != before {
        set_pstate(&ctx, ID, form);
    }
}

/// The letter forms the word carries once letter `at` (0-based) is drawn in `form`, "auto" leaving it
/// to its neighbours: the list the engine takes, with the letter's old form replaced.
fn alternate_list(placed: &Placed, at: usize, form: &str) -> Vec<(usize, char)> {
    let mut list = placed.alternates.clone();
    list.retain(|(i, _)| *i != at);
    if let Some(f) = form.chars().next().filter(|_| form != "auto") {
        list.push((at, f));
        list.sort();
    }
    list
}

/// Draw letter `at` (0-based) of the word placed last in `form`: "auto" as its neighbours shape it,
/// else n isolated, i initial, m medial, f final. The same step the panel's own control takes, for a
/// trial that cannot work a popup.
pub(crate) fn set_alternate(app: &mut VectorcraftApp, ctx: &egui::Context, at: usize, form: &str) {
    let mut state: Form = pstate(ctx, ID);
    let Some(placed) = state.placed.clone() else { return };
    let mut next = placed.clone();
    next.alternates = alternate_list(&placed, at, form);
    state.placed = Some(next.clone());
    state.letter = (at + 1) as f64;
    state.form = form.to_owned();
    set_pstate(ctx, ID, state);
    rebuild(app, &next);
}

/// The word placed last, rebuilt with the joins and the letter forms it now carries. The engine
/// rebuilds it in place, so one choice is one undo step, and the letters around the chosen one take
/// the forms its change leaves them in the same step.
fn rebuild(app: &mut VectorcraftApp, placed: &Placed) {
    let mut params = json!({ "id": placed.id, "text": placed.text, "style": placed.style, "size": placed.size, "x": placed.x, "y": placed.y });
    if !placed.kashidas.is_empty() {
        params["kashidas"] = json!(placed.kashidas.iter().filter(|(_, l)| *l > 0.0).map(|(a, l)| json!({ "after": a, "length": l })).collect::<Vec<_>>());
    }
    if !placed.alternates.is_empty() {
        params["alternates"] = json!(placed.alternates.iter().map(|(at, f)| json!({ "index": at, "form": f.to_string() })).collect::<Vec<_>>());
    }
    if let Err(e) = app.run("shape.arabicWord", params) {
        app.status(e.to_string());
    }
}

/// The word the panel last placed, if any: the canvas draws a handle on each of its joins and rebuilds
/// it through `shape.arabicWord {id}` while a handle is dragged.
pub(crate) fn placed(ctx: &egui::Context) -> Option<Placed> {
    pstate::<Form>(ctx, ID).placed
}

/// The joins the placed word has now: the canvas writes them after a handle drag, so the next pass
/// draws that handle where the join has moved to instead of where it started.
pub(crate) fn set_kashidas(ctx: &egui::Context, list: &[(usize, f64)]) {
    let mut form: Form = pstate(ctx, ID);
    let Some(placed) = form.placed.as_mut() else { return };
    if placed.kashidas == list {
        return;
    }
    placed.kashidas = list.to_vec();
    set_pstate(ctx, ID, form);
}

/// KASHEEDA: record the forms the word's letters are drawn in, so the canvas and the next rebuild
/// work from the choice the person made rather than the one the letters' neighbours ask for.
pub(crate) fn set_alternates(ctx: &egui::Context, list: &[(usize, char)]) {
    let mut form: Form = pstate(ctx, ID);
    if let Some(placed) = form.placed.as_mut() {
        placed.alternates = list.to_vec();
    }
    set_pstate(ctx, ID, form);
}

/// KASHEEDA: record `word` as the word the panel placed, so a trial can draw and drag its handles
/// without clicking through the panel, and so a program started with `KASHEEDA_KASHIDA_PROBE` set has
/// one word to be dragged with a real mouse.
pub(crate) fn set_placed(ctx: &egui::Context, word: Placed) {
    let mut form: Form = pstate(ctx, ID);
    // The panel shows the word it placed: the field, the pen and the size are the ones that made it.
    form.text = word.text.clone();
    form.style = word.style.clone();
    form.size = word.size;
    form.placed = Some(word);
    set_pstate(ctx, ID, form);
}

#[cfg(test)]
mod tests {
    use craft::ui::contract::Role;
    use vectorcraft_engine::Session;

    use super::*;
    use crate::tests::panel_harness::Panel;

    /// The app's undo depth: one choice made in the panel is one step.
    fn undo_depth(panel: &Panel) -> usize {
        panel.app().session.doc().unwrap().history.undo.len()
    }

    /// The panel with the word ب س م placed through its own controls: the field, then Place Word.
    fn panel_with_a_word() -> Panel {
        let mut app = VectorcraftApp::new(Session::new(), Default::default());
        app.run("file.new", json!({"width": 400, "height": 400})).unwrap();
        let mut panel = Panel::new(app, show);
        panel.room(egui::vec2(400.0, 600.0));
        panel.type_into("Arabic text", "بسم");
        panel.click("Place Word");
        panel.frame();
        panel
    }

    /// The Letter form menu is chosen with the mouse, the way a person chooses it: a click opens it, a second
    /// click on a form redraws the letter picked in that form, the letter keeps the badge that says it is drawn
    /// another way, and the whole change is one undo step. Choosing a letter is not a change at all.
    #[test]
    fn a_form_clicked_in_the_letter_menu_redraws_the_picked_letter_in_it() {
        let mut panel = panel_with_a_word();
        let placed = placed(panel.ctx()).expect("the panel placed the word");
        assert_eq!(placed.text, "بسم");
        let before = panel.app().session.active().unwrap().doc.clone();
        let undo = undo_depth(&panel);

        // The word's letters are chips, the first drawn at the right; the middle letter is the one to redraw.
        // A chip that carries a badge is named for the letter and the mark, so it is found by its letter.
        let chip = panel.names().into_iter().find(|name| name.starts_with('س')).unwrap_or_else(|| panic!("the middle letter's chip: {:?}", panel.names()));
        panel.click(&chip);
        let state: Form = pstate(panel.ctx(), ID);
        assert_eq!(state.letter, 2.0, "the second letter of the word is the one the form applies to");
        assert!(panel.app().session.active().unwrap().doc == before, "picking a letter changes no shape");
        assert_eq!(undo_depth(&panel), undo, "and adds no undo step");

        panel.click_role("Letter form", Role::COMBO_BOX);
        panel.frame();
        assert!(panel.shows("Final") && panel.shows("As drawn"), "the menu lists the forms: {:?}", panel.names());
        assert!(panel.app().session.active().unwrap().doc == before, "opening the menu changes no shape");
        panel.click("Final");
        panel.frame();

        let state: Form = pstate(panel.ctx(), ID);
        assert_eq!(state.form, "f", "the panel holds the form the click chose");
        assert_eq!(state.placed.as_ref().map(|p| p.alternates.clone()), Some(vec![(1usize, 'f')]), "the second letter is drawn in its final form");
        assert!(panel.app().session.active().unwrap().doc != before, "the word is redrawn in the form the click chose");
        assert_eq!(undo_depth(&panel), undo + 1, "one click on the menu is one undo step");
        assert!(panel.shows("س\u{2022}"), "the redrawn letter carries its badge: {:?}", panel.names());
        assert_eq!(panel.value_role("Letter form", Role::COMBO_BOX).as_deref(), Some("Final"), "the menu shows the form it chose");

        // The form belongs to the letter: another letter of the same word still reads as drawn.
        let other = panel.names().into_iter().find(|name| name.starts_with('ب')).unwrap_or_else(|| panic!("the first letter's chip: {:?}", panel.names()));
        panel.click(&other);
        assert_eq!(panel.value_role("Letter form", Role::COMBO_BOX).as_deref(), Some("As drawn"), "a letter without a form of its own reads as drawn");
        let redrawn = panel.names().into_iter().find(|name| name.starts_with('س')).unwrap_or_else(|| panic!("the middle letter's chip: {:?}", panel.names()));
        panel.click(&redrawn);
        assert_eq!(panel.value_role("Letter form", Role::COMBO_BOX).as_deref(), Some("Final"), "the redrawn letter reads as the form it has");

        // One undo takes the whole change back, as it was one click that made it.
        panel.app().run("edit.undo", json!({})).unwrap();
        assert!(panel.app().session.active().unwrap().doc == before, "one undo puts the word back as it was");
        assert_eq!(undo_depth(&panel), undo);
    }
}

/// The three pens the panel offers, in the order a calligrapher names them, with the name the
/// header shows: the engine's own presets carry the same ids.
const PENS: [(&str, &str); 3] = [("thuluth", "قلم ثلث"), ("naskh", "قلم نسخ"), ("diwani", "قلم ديواني")];

/// The pen, whole: the pen it is, its nib's numbers with the nib drawn at them, and the angle it
/// holds on the page as a dial and a field. Each number is written with `tool.setOption`, the call
/// the Control bar makes, so the panel and the bar are one pen and not two.
/// One named field: the name, then the field beside it. A number field draws only its number, so the
/// name it is of is drawn here, in the row.
fn named<R>(ui: &mut Ui, label: &'static str, field: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        Text::new(label).shade(Shade::Muted).show(ui);
        field(ui)
    })
    .inner
}

fn pen_section(app: &mut VectorcraftApp, ui: &mut Ui) {
    // The pen the panel is of, by the name a calligrapher reads: قلم ثلث، قلم نسخ، قلم ديواني.
    let presets = vectorcraft_brush::arabic_pen_presets();
    let opts = app.session.tool_options();
    let same = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-9);
    let numbers = |p: &vectorcraft_brush::ArabicPenPreset| {
        same(opts["size"].as_f64(), p.pen.size)
            && same(opts["angleStart"].as_f64(), p.pen.angle_start)
            && same(opts["roundness"].as_f64(), p.pen.roundness)
            && same(opts["entryTaper"].as_f64(), p.pen.entry_taper)
            && same(opts["exitTaper"].as_f64(), p.pen.exit_taper)
            && same(opts["pressure"].as_f64(), p.pen.pressure)
    };
    let current = PENS.iter().find(|(id, _)| presets.iter().find(|p| p.id == *id).is_some_and(&numbers)).map(|(id, _)| *id);
    // The header: the pen's own name, then the kinds a brush comes in. Only the pen is drawn here:
    // the scattered, art and pattern brushes are not what this pen is, so their tabs stand closed.
    Text::new(current.and_then(|id| PENS.iter().find(|(i, _)| *i == id)).map_or("القلم", |(_, name)| *name)).show(ui);
    ui.horizontal_wrapped(|ui| {
        let _ = Button::new(tl!("Pen")).variant(Variant::PRIMARY).show(ui);
        let _ = Button::new(tl!("Scatter")).enabled(false).show(ui);
        let _ = Button::new(tl!("Art")).enabled(false).show(ui);
        let _ = Button::new(tl!("Pattern")).enabled(false).show(ui);
    });
    let entries: Vec<Entry<&'static str>> = PENS.iter().map(|(id, name)| Entry::new(*id, *name)).collect();
    let picked = Select::new(tl!("Pen:"), Bind::given(current.map_or(Mixed::Mixed, Mixed::Same)), &entries)
        .show(ui)
        .events
        .committed()
        .copied();
    let mut set: Vec<(&'static str, f64)> = Vec::new();
    let mut shape: Option<&'static str> = None;
    if let Some(id) = picked
        && let Some(p) = presets.iter().find(|p| p.id == id)
    {
        for (key, value) in [
            ("size", p.pen.size),
            ("angleStart", p.pen.angle_start),
            ("roundness", p.pen.roundness),
            ("entryTaper", p.pen.entry_taper),
            ("exitTaper", p.pen.exit_taper),
            ("pressure", p.pen.pressure),
        ] {
            set.push((key, value));
        }
        shape = Some(p.pen.nib_shape.id());
        set.push(("dryness", p.pen.dryness));
    }
    // The nib's width is a length in points, shown in the unit the document is in, as the bar shows
    // it: 11 pt reads 11 pt on a page in points and 3.88 mm on one in millimetres.
    let widths = crate::canvas::stroke_lengths(app);
    let size = opts["size"].as_f64();
    let width = named(ui, tl!("Nib Width:"), |ui| {
        NumberField::length(tl!("Nib Width:"), Bind::given(size), widths)
            .id_salt("pen-nib-width")
            .range(0.05..=2000.0)
            .show(ui)
    });
    if let Some(v) = width.value().copied().flatten()
        && size.is_none_or(|c| (c - v).abs() > 1e-9)
    {
        set.push(("size", v));
    }
    // The nib's thickness as a share of its width: a flat reed cuts at 100%, a fine one near 10%.
    let round = opts["roundness"].as_f64().unwrap_or(0.15);
    let thick = named(ui, tl!("Nib Thickness:"), |ui| {
        NumberField::new(tl!("Nib Thickness:"), Bind::given(Some(round * 100.0)))
            .id_salt("pen-nib-thickness")
            .range(1.0..=100.0)
            .show(ui)
    });
    if let Some(v) = thick.value().copied().flatten()
        && (v / 100.0 - round).abs() > 1e-9
    {
        set.push(("roundness", v / 100.0));
    }
    for (key, label, lo, hi) in [
        ("pressure", tl!("Pressure in Width:"), 0.0, 100.0),
        ("follow", tl!("Nib Follow:"), 0.0, 100.0),
        ("steadiness", tl!("Hand Steadiness:"), 0.0, 100.0),
        ("entryTaper", tl!("Entry Taper:"), 0.0, 0.5),
        ("exitTaper", tl!("Exit Taper:"), 0.0, 0.5),
    ] {
        let current = opts[key].as_f64();
        let field = named(ui, label, |ui| NumberField::new(label, Bind::given(current)).id_salt(key).range(lo..=hi).show(ui));
        if let Some(v) = field.value().copied().flatten()
            && current.is_none_or(|c| (c - v).abs() > 1e-9)
        {
            set.push((key, v));
        }
    }
    // The angle the pen holds on the page: the dial and the field write the same number.
    let angle = opts["angleStart"].as_f64().unwrap_or(60.0);
    // The angle the pen is of, which Escape puts the dial back to.
    let base = current.and_then(|id| presets.iter().find(|p| p.id == id)).map_or(angle, |p| p.pen.angle_start);
    if let Some(turned) = angle_dial(ui, angle, base) {
        set.push(("angleStart", turned));
    }
    let field = named(ui, tl!("Nib Angle:"), |ui| {
        NumberField::new(tl!("Nib Angle:"), Bind::given(Some(angle)))
            .id_salt("pen-angle")
            .range(-180.0..=180.0)
            .show(ui)
    });
    if let Some(v) = field.value().copied().flatten()
        && (v - angle).abs() > 1e-9
    {
        set.push(("angleStart", v));
    }
    for (key, value) in set {
        let _ = app.run("tool.setOption", json!({"key": key, "value": value}));
    }
    if let Some(shape) = shape {
        let _ = app.run("tool.setOption", json!({"key": "nibShape", "value": shape}));
    }
    // The pen as a brush of its own, written into the user's brush library: a pen set today is a
    // pen again next week, in the Brushes panel, instead of a morning of setting it again.
    if Button::new(tl!("Save Pen…")).show(ui).clicked() {
        let name = current.and_then(|id| PENS.iter().find(|(i, _)| *i == id)).map_or("قلم", |(_, n)| *n);
        let params = json!({
            "angle": angle,
            "roundness": round * 100.0,
            "size": size.unwrap_or(11.0),
        });
        let made = app.run("brush.new", json!({"type": "calligraphic", "name": name, "params": params}));
        match made {
            Ok(made) => {
                let saved = made["name"].as_str().unwrap_or(name).to_owned();
                match app.run("brush.saveLibrary", json!({"user": true, "names": [saved.clone()]})) {
                    Ok(_) => app.status(format!("{saved} ✓")),
                    Err(e) => app.status(e),
                }
            }
            Err(e) => app.status(e),
        }
    }
    let after = app.session.tool_options();
    nib_sample(ui, after["angleStart"].as_f64().unwrap_or(60.0), after["size"].as_f64().unwrap_or(11.0), after["roundness"].as_f64().unwrap_or(0.15));
}

/// The angle the pen holds on the page, as a dial: a ring, a red hand at the angle, and the number
/// in the middle. The dial reads the angle; the hand's own keys turn it — the arrows step it, the
/// wheel turns it — and Escape puts it back to the angle the pen is of (`base`). It is not dragged:
/// the angle a stroke is drawn with is the pen's, not the pointer's.
fn angle_dial(ui: &mut Ui, angle: f64, base: f64) -> Option<f64> {
    let side = 104.0;
    // A name of its own: the dial is a bare allocated rect, and with the pen drawn before the word's
    // fields its automatic id met the angle field's and egui painted "second use of widget id" over
    // both. The picture of the panel is where that showed.
    let (rect, response) =
        ui.push_id("pen-angle-dial", |ui| ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click())).inner;
    let centre = rect.center();
    let radius = side * 0.42;
    let ink = ui.visuals().text_color();
    let faint = ui.visuals().weak_text_color();
    let painter = ui.painter();
    painter.circle_stroke(centre, radius, egui::Stroke::new(1.0, faint));
    let (sin, cos) = (angle.to_radians() as f32).sin_cos();
    let tip = centre + egui::vec2(cos, -sin) * radius;
    painter.line_segment([centre, tip], egui::Stroke::new(2.0, egui::Color32::from_rgb(0xC2, 0x41, 0x0C)));
    painter.text(centre, egui::Align2::CENTER_CENTER, format!("{angle:.0}°"), egui::FontId::proportional(15.0), ink);
    if response.clicked() {
        response.request_focus();
    }
    let mut next: Option<f64> = None;
    if response.has_focus() {
        let step = if ui.input(|i| i.modifiers.shift) { 10.0 } else { 1.0 };
        if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowUp)) {
            next = Some(angle + step);
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowDown)) {
            next = Some(angle - step);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            next = Some(base);
        }
    }
    if response.hovered() {
        let wheel = ui.input(|i| i.smooth_scroll_delta.y);
        if wheel.abs() > 0.0 {
            next = Some(angle + f64::from(wheel.signum()));
        }
    }
    next.map(|a| ((a + 180.0).rem_euclid(360.0) - 180.0).round())
}

/// The nib at its numbers: an ellipse turned to the angle the pen holds on the page, as long as the
/// nib cuts and as round as its cut is, so the panel shows the pen and not only its figures.
fn nib_sample(ui: &mut Ui, angle: f64, width: f64, roundness: f64) {
    let height = 72.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(240.0), height), egui::Sense::hover());
    let centre = rect.center();
    let half = (width as f32 * 0.5).clamp(1.5, height * 0.45);
    let thin = (half * roundness as f32).clamp(0.5, half);
    let (sin, cos) = (angle.to_radians() as f32).sin_cos();
    // The page's y runs down, so an angle counted counter-clockwise on the page is (cos, -sin).
    let along = egui::vec2(cos, -sin);
    let across = egui::vec2(sin, cos);
    let points: Vec<egui::Pos2> = (0..32)
        .map(|i| {
            let t = i as f32 / 32.0 * std::f32::consts::TAU;
            centre + along * (half * t.cos()) + across * (thin * t.sin())
        })
        .collect();
    let ink = ui.visuals().text_color();
    let fill = ui.visuals().weak_text_color();
    ui.painter().add(egui::Shape::convex_polygon(points, fill, egui::Stroke::new(1.0, ink)));
}
