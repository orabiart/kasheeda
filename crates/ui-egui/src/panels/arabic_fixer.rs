//! Window › Arabic Text Fixer («مُصلح النص العربي»): Midad's Illustrator script as a panel.
//!
//! The rules are `vectorcraft_text::arabic_fix` and the work is the engine command
//! `text.fixArabic`, so the panel only holds the switches and shows the report: preview first,
//! then apply as one undo step. Character-level edits keep a frame's mixed formatting.

use craft::behavior::Mixed;
use craft::theme::variant::Tone;
use craft::ui::buttons::Button;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::{Divider, Shade, Text};
use craft::ui::form::{Field, FieldGroup};
use craft::ui::notices::{Notice, NoticeLayout};
use craft::ui::pickers::Select;
use craft::ui::text::TextField;
use egui::Ui;
use serde_json::{Value, json};
use vectorcraft_text::arabic_fix::Options;

use super::{pstate, set_pstate};
use crate::VectorcraftApp;

pub const ID: &str = "arabicFixer";

/// What the panel holds between frames: the switches and the last report.
#[derive(Clone, Debug, PartialEq)]
struct Form {
    /// 0: the selection, 1: the whole document.
    scope: usize,
    /// 0: leave the digits, 1: ٠١٢٣, 2: 0123.
    digits: usize,
    /// The corrections file the user named, if any.
    fixes_file: String,
    punctuation: bool,
    double_spaces: bool,
    line_edges: bool,
    letter_forms: bool,
    quotes: bool,
    ellipsis_dash: bool,
    tatweel: bool,
    repeated_words: bool,
    diacritics: bool,
    spelling: bool,
    hamza: bool,
    tamarbuta: bool,
    maqsura: bool,
    warnings: bool,
    /// The report of the last preview or apply.
    report: Option<Value>,
    error: Option<String>,
}

impl Default for Form {
    fn default() -> Self {
        let o = Options::default();
        Self {
            scope: 0,
            digits: 0,
            fixes_file: String::new(),
            punctuation: o.punctuation,
            double_spaces: o.double_spaces,
            line_edges: o.line_edges,
            letter_forms: o.letter_forms,
            quotes: o.quotes,
            ellipsis_dash: o.ellipsis_dash,
            tatweel: o.tatweel,
            repeated_words: o.repeated_words,
            diacritics: o.diacritics,
            spelling: o.spelling,
            hamza: o.hamza,
            tamarbuta: o.tamarbuta,
            maqsura: o.maqsura,
            warnings: o.warnings,
            report: None,
            error: None,
        }
    }
}

impl Form {
    /// The command's parameters for one run.
    fn params(&self, apply: bool) -> Value {
        // json! has no rule for a method chain after an array, so the digit rule is chosen first.
        let digits = ["keep", "arabic", "western"].get(self.digits).copied().unwrap_or("keep");
        json!({
            "scope": if self.scope == 1 { "document" } else { "selection" },
            "digits": digits,
            "fixesFile": self.fixes_file,
            "apply": apply,
            "punctuation": self.punctuation,
            "doubleSpaces": self.double_spaces,
            "lineEdges": self.line_edges,
            "letterForms": self.letter_forms,
            "quotes": self.quotes,
            "ellipsisDash": self.ellipsis_dash,
            "tatweel": self.tatweel,
            "repeatedWords": self.repeated_words,
            "diacritics": self.diacritics,
            "spelling": self.spelling,
            "hamza": self.hamza,
            "tamarbuta": self.tamarbuta,
            "maqsura": self.maqsura,
            "warnings": self.warnings,
        })
    }
}

/// A checkbox whose label is a translated key.
fn check(ui: &mut Ui, on: bool, label: &str) -> Option<bool> {
    Checkbox::new(Bind::given(on)).label(label.to_owned()).show(ui).events.landed().copied()
}

/// One line of the report: how many of each kind of fix.
fn counts_line(counts: &Value) -> String {
    let n = |key: &str| counts[key].as_u64().unwrap_or(0);
    let parts = [
        (tl!("Punctuation"), n("punct")),
        (tl!("Spaces"), n("spaces")),
        (tl!("Line ends"), n("edges")),
        (tl!("Letters"), n("letters")),
        (tl!("Quotes"), n("quotes")),
        (tl!("Digits"), n("digits")),
        (tl!("Dashes"), n("dashes")),
        (tl!("Tatweel"), n("tatweel")),
        (tl!("Words"), n("words")),
        (tl!("Repeated words"), n("repeated")),
        (tl!("Diacritics"), n("diacritics")),
    ];
    parts.iter().filter(|(_, v)| *v > 0).map(|(name, v)| format!("{name} {v}")).collect::<Vec<_>>().join(" · ")
}

/// The warning as one line, translated by its kind.
fn warning_line(kind: &str, text: &str) -> String {
    match kind {
        "repeatedPunctuation" => format!("{}: {text}", tl!("Punctuation repeated")),
        "missingSpaceAfterPunctuation" => format!("{}: {text}", tl!("No space after punctuation")),
        "possibleTamarbuta" => format!("{}: {text}", tl!("May want a taa marbuta")),
        "colloquialYeh" => tl!("«الي» is usually «التي» or «الذي»").to_owned(),
        "colloquialDhal" => tl!("«الذى» is written «الذي»").to_owned(),
        "doubledLam" => tl!("«اللذي» is written «الذي»").to_owned(),
        _ => text.to_owned(),
    }
}

fn show_report(ui: &mut Ui, report: &Value) {
    let changed = report["changed"].as_u64().unwrap_or(0);
    let applied = report["applied"].as_bool().unwrap_or(false);
    if changed == 0 {
        Text::new(tl!("Nothing to fix in the text chosen.").to_owned()).shade(Shade::Muted).show(ui);
        let locked = report["skipped"]["locked"].as_u64().unwrap_or(0);
        if locked > 0 {
            Text::new(format!("{} {locked}", tl!("Locked or hidden type left out:"))).shade(Shade::Muted).show(ui);
        }
        return;
    }
    let headline =
        if applied { format!("{} {changed} · {}", tl!("Applied"), tl!("one undo step")) } else { format!("{} {changed}", tl!("Would change")) };
    Text::new(headline).tone(if applied { Tone::Good } else { Tone::Neutral }).show(ui);
    let counts = counts_line(&report["counts"]);
    if !counts.is_empty() {
        Text::new(counts).shade(Shade::Muted).show(ui);
    }
    for preview in report["previews"].as_array().into_iter().flatten() {
        let before = preview["before"].as_str().unwrap_or_default();
        let after = preview["after"].as_str().unwrap_or_default();
        Text::new(format!("{} {before}", tl!("Before:"))).shade(Shade::Muted).show(ui);
        Text::new(format!("{} {after}", tl!("After:"))).show(ui);
    }
    let warnings = report["warnings"].as_array().cloned().unwrap_or_default();
    if !warnings.is_empty() {
        Divider::horizontal().show(ui);
        Text::new(format!("{} {}", tl!("Warnings (not changed):"), warnings.len())).tone(Tone::Warn).show(ui);
        for w in warnings.iter().take(6) {
            let kind = w["kind"].as_str().unwrap_or_default();
            let text = w["text"].as_str().unwrap_or_default();
            Text::new(format!("• {}", warning_line(kind, text))).tone(Tone::Warn).show(ui);
        }
    }
}

pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut form: Form = pstate(&ctx, ID);
    let before = form.clone();

    if app.session.active().is_none() {
        Notice::new(Tone::Neutral, tl!("Open a document to fix its Arabic text.").to_owned())
            .title(tl!("Arabic Text Fixer").to_owned())
            .layout(NoticeLayout::Centred)
            .show(ui);
        return;
    }

    let mut preview = false;
    let mut apply = false;
    // The two runs come first: a panel this tall would otherwise hide them below its switches.
    // Their names are the panel's own ("the fix"), so the tool options bar's Apply, which draws
    // the same word, can never be taken for them.
    // `|=`, not `=`: the panel's body runs more than once in a frame — a measuring pass lays the
    // buttons out at a corner with no size, where they report no click — so the pass that saw the
    // click must not be undone by the one after it.
    let mut diag = String::new();
    FieldGroup::new(String::new()).show(ui, |ui, _| {
        let p = Button::new(tl!("Preview the fix").to_owned()).show(ui);
        let a = Button::new(tl!("Apply the fix").to_owned()).show(ui);
        let ctx = ui.ctx();
        let at = ctx.input(|i| i.pointer.latest_pos());
        diag.push_str(&format!(
            "\nDIAG2 pass={} measuring={} down={} ptr={:?} layer_at={:?} | preview rect={:?} hovered={} held={} clicks={} | apply rect={:?} hovered={} held={} clicks={}",
            ctx.cumulative_pass_nr(),
            craft::ui::runtime::measure::active(ctx),
            ctx.input(|i| i.pointer.any_down()),
            at,
            at.and_then(|p| ctx.layer_id_at(p)),
            p.response.rect,
            p.response.hovered(),
            p.held,
            p.clicks,
            a.response.rect,
            a.response.hovered(),
            a.held,
            a.clicks,
        ));
        preview |= p.clicks == 1;
        apply |= a.clicks == 1;
    });
    eprintln!("{diag}");

    let scopes = [Entry::new(0usize, tl!("Selection").to_owned()), Entry::new(1usize, tl!("Whole document").to_owned())];
    let digits = [
        Entry::new(0usize, tl!("Leave digits").to_owned()),
        Entry::new(1usize, tl!("Arabic-Indic digits").to_owned()),
        Entry::new(2usize, tl!("Western digits").to_owned()),
    ];
    FieldGroup::new(tl!("Scope").to_owned()).show(ui, |ui, _| {
        Field::new(tl!("Fix:").to_owned()).show(ui, |ui, _| {
            if let Some(pick) = Select::new(tl!("Fix:").to_owned(), Bind::given(form.scope), &scopes).show(ui).events.committed().copied() {
                form.scope = pick;
            }
        });
        Field::new(tl!("Digits:").to_owned()).show(ui, |ui, _| {
            if let Some(pick) = Select::new(tl!("Digits:").to_owned(), Bind::given(form.digits), &digits).show(ui).events.committed().copied() {
                form.digits = pick;
            }
        });
        // A corrections file the user names: one correction a line. The command reads it with a
        // size limit, and only where the automation roots allow.
        Field::new(tl!("Corrections file:").to_owned()).show(ui, |ui, _| {
            let typed = TextField::new(tl!("Corrections file:"), Bind::given(Mixed::Same(form.fixes_file.clone())))
                .placeholder(tl!("A file of your own corrections"))
                .keeps_on_escape()
                .limit(400)
                .show(ui);
            if let Some(text) = typed.events.value() {
                form.fixes_file = text.clone();
            }
        });
    });

    FieldGroup::new(tl!("Shape and spacing").to_owned()).show(ui, |ui, _| {
        let labels = [
            tl!("Spaces around punctuation"),
            tl!("Doubled spaces"),
            tl!("Spaces at a line's ends"),
            tl!("Persian and Urdu letters to Arabic"),
            tl!("Quotation marks to « »"),
            tl!("Dots (…) and dashes (—)"),
            tl!("Join repeated tatweels"),
        ];
        let on = [form.punctuation, form.double_spaces, form.line_edges, form.letter_forms, form.quotes, form.ellipsis_dash, form.tatweel];
        let mut landed = [None; 7];
        for i in 0..labels.len() {
            landed[i] = check(ui, on[i], labels[i]);
        }
        if let Some(v) = landed[0] {
            form.punctuation = v;
        }
        if let Some(v) = landed[1] {
            form.double_spaces = v;
        }
        if let Some(v) = landed[2] {
            form.line_edges = v;
        }
        if let Some(v) = landed[3] {
            form.letter_forms = v;
        }
        if let Some(v) = landed[4] {
            form.quotes = v;
        }
        if let Some(v) = landed[5] {
            form.ellipsis_dash = v;
        }
        if let Some(v) = landed[6] {
            form.tatweel = v;
        }
    });

    FieldGroup::new(tl!("Spelling (a word list, not a dictionary)").to_owned()).show(ui, |ui, _| {
        let labels = [
            tl!("Common misspellings"),
            tl!("Hamza in common words"),
            tl!("Taa marbuta in common words"),
            tl!("Alef maqsura"),
            tl!("Diacritics: doubled marks, shadda order"),
            tl!("Repeated words"),
        ];
        let on = [form.spelling, form.hamza, form.tamarbuta, form.maqsura, form.diacritics, form.repeated_words];
        let mut landed = [None; 6];
        for i in 0..labels.len() {
            landed[i] = check(ui, on[i], labels[i]);
        }
        if let Some(v) = landed[0] {
            form.spelling = v;
        }
        if let Some(v) = landed[1] {
            form.hamza = v;
        }
        if let Some(v) = landed[2] {
            form.tamarbuta = v;
        }
        if let Some(v) = landed[3] {
            form.maqsura = v;
        }
        if let Some(v) = landed[4] {
            form.diacritics = v;
        }
        if let Some(v) = landed[5] {
            form.repeated_words = v;
        }
        if let Some(v) = check(ui, form.warnings, tl!("Warnings only (change nothing)")) {
            form.warnings = v;
        }
    });

    if preview || apply {
        match app.run("text.fixArabic", form.params(apply)) {
            Ok(report) => {
                form.report = Some(report);
                form.error = None;
            }
            Err(error) => {
                form.report = None;
                form.error = Some(error);
            }
        }
    }

    if let Some(error) = form.error.clone() {
        Notice::new(Tone::Bad, crate::i18n::msg(&error)).title(tl!("The fix did not run").to_owned()).show(ui);
    } else if let Some(report) = form.report.clone() {
        Divider::horizontal().show(ui);
        show_report(ui, &report);
    }
    Text::new(tl!("Preview first. Apply is one undo step.").to_owned()).shade(Shade::Muted).show(ui);

    if form != before {
        set_pstate(&ctx, ID, form);
    }
}

/// The last report the panel showed, for the window test.
#[cfg(test)]
pub(crate) fn last_report(ctx: &egui::Context) -> Option<Value> {
    pstate::<Form>(ctx, ID).report
}

#[cfg(test)]
mod tests;
