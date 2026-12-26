//! Type › Fix Arabic Text: Midad's «مُصلح النص العربي» inside Kasheeda.
//!
//! The rules live in `vectorcraft_text::arabic_fix`; this command finds the type objects, previews
//! or applies the fix, and reports what it changed. The edits are character-level (the smallest
//! range inside each line), so a frame with mixed fonts, sizes and colours keeps its formatting:
//! replacing a whole frame's text would flatten it to one style.
//!
//! Preview is the default. `apply: true` makes the change one undo step, and the panel shows the
//! same report either way.

use serde_json::{Value, json};
use vectorcraft_doc::{Document, NodeId, NodeKind};
use vectorcraft_text::arabic_fix::{self, Category, Counts, Digits, Options, Warning};
use vectorcraft_text::edit;

use super::textedit::text_mut;
use super::typecmd::refresh_bounds;
use super::{CommandSpec, Result, Session, bad, cmd, has_doc, str_param, switch_or, targets, text_param};

/// The undo step's name.
const STEP: &str = "Fix Arabic Text";

/// The most a corrections file may hold, in bytes, and the most corrections taken from it.
const MAX_FIXES_BYTES: u64 = 64 * 1024;
const MAX_FIXES: usize = 200;

pub fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "text.fixArabic",
        "Fix Arabic Text",
        [],
        None,
        "{apply?: bool = false, fixesFile?: path (a corrections file the user names: one correction a line, `from = to` or `from → to`, optionally prefixed `typo:`, `hamza:`, `tamarbuta:` or `maqsura:`; at most 64 KiB and 200 corrections, UTF-8, read only where the automation roots allow), scope?: \"selection\"|\"document\" = \"selection\", ids?: [id…] (the type objects to fix, in place of `scope`), digits?: \"keep\"|\"arabic\"|\"western\" = \"keep\", punctuation?, doubleSpaces?, lineEdges?, letterForms?, quotes?, ellipsisDash?: bool (defaults on), tatweel?, repeatedWords?, diacritics?, spelling?, hamza?, tamarbuta?, maqsura?: bool (defaults off except `spelling`), warnings?: bool = true (defaults on)} fix the Arabic in type objects the way Midad's Arabic Text Fixer script does, and change nothing unless `apply` is true: the spaces around punctuation, the doubled spaces, the spaces at a line's ends, Persian and Urdu letter forms to Arabic ones, quotation marks to « » by context, dots to an ellipsis and a dash between two words to an em dash, repeated tatweels, a doubled diacritic or a shadda after its vowel, a word written twice, and the common misspellings of the word list (hamza, taa marbuta, alef maqsura) — each one a switch. Applied character by character, so mixed formatting inside a frame stays → {objects, changed, skipped: {locked, empty}, counts: {punct, spaces, edges, letters, quotes, digits, tatweel, dashes, repeated, diacritics, words, total}, previews: [{id, before, after}], warnings: [{kind, text}]}; `previews` holds up to three type objects that change, and `warnings` what looks wrong and is left alone",
        has_doc,
        fix_arabic
    )]
}

/// The options `p` gives, each switch falling back to the fixer's default.
fn options_from(p: &Value) -> Result<Options> {
    const C: &str = "text.fixArabic";
    let d = Options::default();
    let digits = match str_param(p, "digits") {
        None => d.digits,
        Some("keep") => Digits::Keep,
        Some("arabic") => Digits::Arabic,
        Some("western") => Digits::Western,
        Some(other) => return Err(bad(C, format!("`digits` must be keep, arabic or western, not {other}"))),
    };
    Ok(Options {
        punctuation: switch_or(p, "punctuation", d.punctuation, C)?,
        double_spaces: switch_or(p, "doubleSpaces", d.double_spaces, C)?,
        line_edges: switch_or(p, "lineEdges", d.line_edges, C)?,
        letter_forms: switch_or(p, "letterForms", d.letter_forms, C)?,
        quotes: switch_or(p, "quotes", d.quotes, C)?,
        ellipsis_dash: switch_or(p, "ellipsisDash", d.ellipsis_dash, C)?,
        tatweel: switch_or(p, "tatweel", d.tatweel, C)?,
        repeated_words: switch_or(p, "repeatedWords", d.repeated_words, C)?,
        diacritics: switch_or(p, "diacritics", d.diacritics, C)?,
        spelling: switch_or(p, "spelling", d.spelling, C)?,
        hamza: switch_or(p, "hamza", d.hamza, C)?,
        tamarbuta: switch_or(p, "tamarbuta", d.tamarbuta, C)?,
        maqsura: switch_or(p, "maqsura", d.maqsura, C)?,
        digits,
        warnings: switch_or(p, "warnings", d.warnings, C)?,
    })
}

/// Read the corrections file `fixesFile` names: a path the user gives, never one taken from the
/// document. Bounded: 64 KiB, one correction a line, at most 200 corrections, UTF-8 only. The
/// automation roots still apply, so a confined agent can only read inside the folders it was given.
fn corrections(p: &Value) -> Result<Vec<(String, String, Category)>> {
    const C: &str = "text.fixArabic";
    let Some(path) = text_param(p, "fixesFile", C)? else { return Ok(Vec::new()) };
    let path = path.trim();
    if path.is_empty() {
        return Ok(Vec::new());
    }
    crate::file_access::check_read(path).map_err(|e| bad(C, format!("`fixesFile` cannot be read: {e}")))?;
    let meta = std::fs::metadata(path).map_err(|e| bad(C, format!("`fixesFile` cannot be read: {e}")))?;
    if !meta.is_file() {
        return Err(bad(C, "`fixesFile` must name a file, not a folder"));
    }
    if meta.len() > MAX_FIXES_BYTES {
        return Err(bad(C, format!("`fixesFile` is larger than {MAX_FIXES_BYTES} bytes; a corrections file is a short list")));
    }
    let text = std::fs::read_to_string(path).map_err(|e| bad(C, format!("`fixesFile` must be UTF-8 text: {e}")))?;
    let mut fixes = arabic_fix::parse_corrections(&text);
    fixes.truncate(MAX_FIXES);
    Ok(fixes)
}

/// Every type object under `id`, the object itself included when it is type.
fn type_objects_under(doc: &Document, id: NodeId, out: &mut Vec<NodeId>) {
    let Some(node) = doc.node(id) else { return };
    if matches!(node.kind, NodeKind::Text(_)) {
        if !out.contains(&id) {
            out.push(id);
        }
        return;
    }
    if let Some(children) = node.children() {
        for child in children {
            type_objects_under(doc, child.id, out);
        }
    }
}

/// The type objects the command works on: `ids` when given, else the selection or the whole
/// document.
fn type_objects(s: &Session, p: &Value) -> Result<Vec<NodeId>> {
    const C: &str = "text.fixArabic";
    let st = s.doc()?;
    let doc = &st.doc;
    let mut out = Vec::new();
    if p.get("ids").is_some_and(|v| !v.is_null()) {
        for id in targets(s, p)? {
            type_objects_under(doc, id, &mut out);
        }
        return Ok(out);
    }
    let scope = str_param(p, "scope").unwrap_or("selection");
    match scope {
        "selection" => {
            for id in &st.selection.objects {
                type_objects_under(doc, *id, &mut out);
            }
        }
        "document" => doc.walk(|n| {
            if matches!(n.kind, NodeKind::Text(_)) && !out.contains(&n.id) {
                out.push(n.id);
            }
        }),
        other => return Err(bad(C, format!("`scope` must be selection or document, not {other}"))),
    }
    Ok(out)
}

/// One type object that the fix changes.
struct Found {
    id: NodeId,
    before: String,
    after: String,
    counts: Counts,
    warnings: Vec<Warning>,
}

/// Read and fix every object; also count the locked ones and the empty ones it passed over.
fn scan(doc: &Document, ids: &[NodeId], opts: &Options, fixes: &[(String, String, Category)]) -> (Vec<Found>, usize, usize) {
    let mut found = Vec::new();
    let (mut locked, mut empty) = (0usize, 0usize);
    for id in ids {
        let text = match doc.node(*id).map(|n| &n.kind) {
            Some(NodeKind::Text(t)) => t.runs.iter().map(|r| r.text.as_str()).collect::<String>(),
            _ => continue,
        };
        if !doc.is_editable(*id) {
            locked += 1;
            continue;
        }
        if text.trim().is_empty() {
            empty += 1;
            continue;
        }
        let report = arabic_fix::clean_with(&text, opts, fixes);
        if report.text == text {
            continue;
        }
        found.push(Found { id: *id, before: text, after: report.text, counts: report.counts, warnings: report.warnings });
    }
    (found, locked, empty)
}

/// Apply one object's fix as the smallest character edits, so the styles around them stay.
fn apply_one(doc: &mut Document, found: &Found) {
    let current = match doc.node(found.id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => t.runs.iter().map(|r| r.text.as_str()).collect::<String>(),
        _ => return,
    };
    // The document moved under the report (a plug-in, another edit): leave it rather than edit
    // text this report never saw.
    if current != found.before {
        return;
    }
    let edits = arabic_fix::diff_edits(&found.before, &found.after);
    let Some(t) = text_mut(doc, found.id) else { return };
    for e in edits.iter().rev() {
        t.splice_paras(e.start, e.end, &e.insert);
        edit::replace_range(&mut t.runs, e.start, e.end, &e.insert);
        t.ruby_after_replace(e.start, e.end, e.insert.len());
    }
    refresh_bounds(t);
}

/// A preview line: the text with its line breaks shown, cut to a length a panel can show.
fn preview_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str(" / ");
            }
            '\n' | '\u{3}' => out.push_str(" / "),
            other => out.push(other),
        }
        if out.chars().count() > 160 {
            out.push('…');
            break;
        }
    }
    out
}

fn report_json(found: &[Found], locked: usize, empty: usize, corrections: usize, applied: bool) -> Value {
    let mut counts = Counts::default();
    for f in found {
        counts.add(&f.counts);
    }
    let previews: Vec<Value> =
        found.iter().take(3).map(|f| json!({"id": f.id.0, "before": preview_text(&f.before), "after": preview_text(&f.after)})).collect();
    let warnings: Vec<Value> = found.iter().flat_map(|f| f.warnings.iter()).take(40).map(|w| json!({"kind": w.kind(), "text": w.text()})).collect();
    json!({
        "applied": applied,
        "objects": found.len(),
        "changed": found.len(),
        "corrections": corrections,
        "skipped": { "locked": locked, "empty": empty },
        "counts": {
            "punct": counts.punct,
            "spaces": counts.spaces,
            "edges": counts.edges,
            "letters": counts.letters,
            "quotes": counts.quotes,
            "digits": counts.digits,
            "tatweel": counts.tatweel,
            "dashes": counts.dashes,
            "repeated": counts.repeated,
            "diacritics": counts.diacritics,
            "words": counts.words,
            "total": counts.total(),
        },
        "previews": previews,
        "warnings": warnings,
    })
}

fn fix_arabic(s: &mut Session, p: &Value) -> Result<Value> {
    let opts = options_from(p)?;
    let apply = switch_or(p, "apply", false, "text.fixArabic")?;
    let fixes = corrections(p)?;
    let ids = type_objects(s, p)?;
    let (found, locked, empty) = {
        let st = s.doc()?;
        scan(&st.doc, &ids, &opts, &fixes)
    };
    if apply && !found.is_empty() {
        s.edit(STEP, |d, _| {
            for f in &found {
                apply_one(d, f);
            }
            Ok(())
        })?;
    }
    Ok(report_json(&found, locked, empty, fixes.len(), apply))
}

#[cfg(test)]
mod tests;
