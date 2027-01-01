//! Logo Construction's dialog: Object › Logo Construction › Draw… and Options….
//!
//! The show is the construction sheet `logo.show` draws around a mark: the grid it was drawn on, the
//! circle chain that measures it, the space that must stay clear around it and its dimensions. The
//! object keeps the numbers it was drawn with, so the Options dialog opens on them (`logo.info`) and
//! OK runs `logo.update`, which draws the sheet again in place in one undo step. Draw always makes a
//! new sheet from the selected artwork.
//!
//! Fields: `grid`, `circles`, `clearSpace` and `dimensions` (bool), `divisions` (the grid's lines as
//! fractions of the mark's box, written `1/3, 0.618`), `clearFraction` (the clear band's width in
//! percent of the mark's height) and `weight` (the construction lines' width, pt).

use craft::ui::contract::Bind;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use serde_json::{Map, Value, json};

use super::{form, host};
use crate::VectorcraftApp;

/// The dialog kind.
pub const KIND: &str = "logoShow";

const SHOW: &str = "logo.show";
const UPDATE: &str = "logo.update";

/// The grid's lines a show opens with: thirds and the golden section, as `vectorcraft-logoshow` has them.
const DIVISIONS: &str = "1/3, 2/3, 0.618, 0.382";

/// Does the menu item of command `id` open this dialog?
pub fn opens(id: &str) -> bool {
    matches!(id, SHOW | UPDATE)
}

/// The dialog's rows. The two commands take the same numbers.
fn params() -> Vec<Param> {
    vec![
        Param::section(tl!("Parts")),
        Param::new("grid", tl!("Grid"), ParamKind::bool(true)),
        Param::new("circles", tl!("Circles"), ParamKind::bool(true)),
        Param::new("clearSpace", tl!("Clear Space"), ParamKind::bool(true)),
        Param::new("dimensions", tl!("Dimensions"), ParamKind::bool(true)),
        Param::section(tl!("Grid")),
        Param::new("divisions", tl!("Lines at:"), ParamKind::text(DIVISIONS)),
        Param::section(tl!("Clear Space")),
        Param::new("clearFraction", tl!("Width:"), ParamKind::number(Some(0.0), Some(200.0), 25.0, 1.0, 0))
            .enabled_when("clearSpace", true)
            .unit_label("%"),
        Param::section(tl!("Lines")),
        Param::new("weight", tl!("Weight:"), ParamKind::number(Some(0.0), Some(100.0), 0.5, 0.1, 2)).unit_label("pt"),
    ]
}

/// A record's divisions as the dialog's text.
fn divisions_text(divisions: &Value) -> String {
    let Some(list) = divisions.as_array() else { return DIVISIONS.to_string() };
    let parts: Vec<String> = list.iter().filter_map(|v| v.as_f64()).map(|f| format!("{f:.3}")).collect();
    if parts.is_empty() { DIVISIONS.to_string() } else { parts.join(", ") }
}

/// The fractions the dialog's text names, or the reason it names none.
fn fractions(text: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in text.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        let value = match part.split_once('/') {
            Some((a, b)) => {
                let (a, b): (f64, f64) = match (a.trim().parse(), b.trim().parse()) {
                    (Ok(a), Ok(b)) => (a, b),
                    _ => return Err(format!("{}: {part}", String::from(tl!("Grid lines are fractions like 1/3 or numbers like 0.618")))),
                };
                if b == 0.0 {
                    return Err(format!("{}: {part}", String::from(tl!("A grid line divides by zero"))));
                }
                a / b
            }
            None => match part.parse::<f64>() {
                Ok(v) => v,
                Err(_) => return Err(format!("{}: {part}", String::from(tl!("Grid lines are fractions like 1/3 or numbers like 0.618")))),
            },
        };
        if !(0.0..=1.0).contains(&value) {
            return Err(format!("{}: {part}", String::from(tl!("A grid line must be from 0 to 1"))));
        }
        out.push(value);
    }
    if out.is_empty() {
        return Err(tl!("Give at least one grid line, or turn the grid off.").to_string());
    }
    Ok(out)
}

/// Open the dialog command `id`'s menu item opens, on the selected show's numbers.
pub fn open(app: &mut VectorcraftApp, id: &str) -> Result<Value, String> {
    let info = app.session.execute("logo.info", &json!({})).map_err(|e| e.to_string())?;
    let mut values = Map::new();
    values.insert("__want".into(), json!(id));
    let flag = |key: &str| info[key].as_bool().unwrap_or(true);
    values.insert("grid".into(), json!(flag("grid")));
    values.insert("circles".into(), json!(flag("circles")));
    values.insert("clearSpace".into(), json!(flag("clearSpace")));
    values.insert("dimensions".into(), json!(flag("dimensions")));
    values.insert("divisions".into(), json!(divisions_text(&info["divisions"])));
    values.insert("clearFraction".into(), json!(info["clearFraction"].as_f64().unwrap_or(0.25) * 100.0));
    values.insert("weight".into(), json!(info["weight"].as_f64().unwrap_or(0.5)));
    let params = params();
    let fields = form::fields_of(&params, &values);
    let heading = if id == UPDATE { tl!("Logo Construction Options") } else { tl!("Logo Construction") };
    let shown = params.clone();
    let ok = move |app: &mut VectorcraftApp, result: &ParamResult| {
        let command = result.fields.text("__want").unwrap_or(UPDATE).to_string();
        let map = form::json_of(&params, &result.fields);
        let p = payload(&map)?;
        app.run(&command, p).map(|_| ())
    };
    let opened = app.ui_ctx.clone().and_then(|ctx| {
        let dialog =
            HostedParamDialog::new(&ctx, KIND, fields, move |f| ParamDialog::new(KIND, heading.clone(), shown.clone()).values(Bind::bound(f)));
        host::open_held(app, dialog, ok)
    });
    if opened.is_none() {
        app.status(tl!("No window to show the dialog in.").to_string());
    }
    Ok(Value::Null)
}

/// The command's parameters from the dialog's values.
fn payload(map: &Map<String, Value>) -> Result<Value, String> {
    let flag = |key: &str| map.get(key).and_then(Value::as_bool).unwrap_or(true);
    let num = |key: &str, fallback: f64| map.get(key).and_then(Value::as_f64).unwrap_or(fallback);
    Ok(json!({
        "grid": flag("grid"),
        "circles": flag("circles"),
        "clearSpace": flag("clearSpace"),
        "dimensions": flag("dimensions"),
        "divisions": fractions(map.get("divisions").and_then(Value::as_str).unwrap_or(DIVISIONS))?,
        "clearFraction": num("clearFraction", 25.0) / 100.0,
        "weight": num("weight", 0.5),
    }))
}

/// The dialog's values, for tests and for a host that asks.
pub fn fields_of(values: &Map<String, Value>) -> DialogFields {
    form::fields_of(&params(), values)
}
