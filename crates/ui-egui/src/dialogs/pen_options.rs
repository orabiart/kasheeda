//! Pen Tool Options (double-click the Pen tool, or `tool.options`): the three settings the Pen
//! keeps. Illustrator keeps them in its preferences rather than as options of the tool, and so
//! does this app: Enable Rubber Band for the Pen Tool, Disable Auto Add/Delete (shown here as the
//! behaviour, Add/Delete Anchor Points on Path) and the General Constrain Angle. The dialog reads
//! them from the preferences and OK writes them back with `prefs.set`; the Pen holds no copy, so
//! this dialog, the Preferences dialog and the Control bar always agree.

use craft::ui::contract::Bind;
use craft::ui::patterns::form_dialogs::{HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use serde_json::{Map, Value, json};

use super::{form, host};
use crate::VectorcraftApp;

/// The dialog kind of Pen Tool Options.
pub const KIND: &str = "penOptions";

/// The rows: the Pen's rubber band, its add/delete on a path, and the angle Shift holds to.
fn params() -> Vec<Param> {
    vec![
        Param::new("penRubberBand", tl!("Rubber Band"), ParamKind::bool(true)),
        Param::new("autoAddDelete", tl!("Add/Delete Anchor Points on Path"), ParamKind::bool(true)),
        Param::new("constrainAngle", tl!("Constrain Angle:"), ParamKind::number(Some(-360.0), Some(360.0), 0.0, 1.0, 1)),
    ]
}

/// The preferences the dialog shows, under the rows' keys: the Disable preference is read as the
/// behaviour it turns off.
fn values(app: &VectorcraftApp) -> Map<String, Value> {
    let p = &app.session.prefs;
    Map::from_iter([
        ("penRubberBand".to_string(), json!(p.pen_rubber_band)),
        ("autoAddDelete".to_string(), json!(!p.disable_auto_add_delete)),
        ("constrainAngle".to_string(), json!(p.constrain_angle)),
    ])
}

/// Set the preferences `result` holds, each through `prefs.set` as any other preference is set.
fn set(app: &mut VectorcraftApp, result: &ParamResult) -> Result<(), String> {
    let params = params();
    let v = form::json_of(&params, &result.fields);
    if let Some(on) = v.get("penRubberBand").and_then(Value::as_bool) {
        app.run("prefs.set", json!({"key": "penRubberBand", "value": on}))?;
    }
    if let Some(on) = v.get("autoAddDelete").and_then(Value::as_bool) {
        app.run("prefs.set", json!({"key": "disableAutoAddDelete", "value": !on}))?;
    }
    if let Some(angle) = v.get("constrainAngle").and_then(Value::as_f64) {
        app.run("prefs.set", json!({"key": "constrainAngle", "value": angle}))?;
    }
    Ok(())
}

/// Open the Pen's options with their current values.
pub fn open(app: &mut VectorcraftApp) -> Value {
    let params = params();
    let fields = form::fields_of(&params, &values(app));
    let shown = params.clone();
    let title = tl!("Pen Tool Options").to_string();
    let ok = move |app: &mut VectorcraftApp, result: &ParamResult| set(app, result);
    let opened = app.ui_ctx.clone().and_then(|ctx| {
        let dialog = HostedParamDialog::new(&ctx, KIND, fields, move |f| ParamDialog::new(KIND, title.clone(), shown.clone()).values(Bind::bound(f)));
        host::open_held(app, dialog, ok)
    });
    if opened.is_none() {
        app.status(tl!("No window to show the dialog in.").to_string());
    }
    json!({ "dialog": KIND })
}

#[cfg(test)]
mod tests;
