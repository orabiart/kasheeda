//! Logo Grid's panel form: the presets' grids, the numbers it starts with, and what it hands the
//! command.

use serde_json::json;

use super::Form;

#[test]
fn the_form_starts_on_presentation_with_the_illustrator_panels_numbers() {
    let form = Form::default();
    assert_eq!(form.preset, "presentation");
    // presentation: the bounds, the alignment lines, the straight edges and the symmetry axis.
    assert!(form.bounds && form.align && form.straight && form.symmetry);
    assert!(!form.clearspace && !form.modular);
    assert_eq!(form.clear_pct, 25.0);
    assert_eq!(form.divisions, 20.0);
    assert_eq!(form.margin, 15.0);
    assert_eq!(form.stroke, 0.0);
    assert_eq!(form.theme, "color");
    assert!(form.replace);
}

#[test]
fn a_preset_sets_its_own_grids() {
    let mut form = Form::default();
    form.preset = "geometry".to_owned();
    form.apply_preset();
    assert!(form.clearspace, "geometry has the clear space");
    form.preset = "kufi".to_owned();
    form.apply_preset();
    assert!(!form.clearspace && !form.symmetry && form.straight);
    form.preset = "all".to_owned();
    form.apply_preset();
    assert!(form.bounds && form.clearspace && form.modular && form.align && form.straight && form.symmetry);
}

#[test]
fn the_params_carry_every_control() {
    let mut form = Form::default();
    form.clear_pct = 40.0;
    form.divisions = 12.0;
    form.theme = "mono".to_owned();
    form.replace = false;
    let p = form.params();
    assert_eq!(p["preset"], json!("presentation"));
    assert_eq!(p["clearPct"], json!(40.0));
    assert_eq!(p["divisions"], json!(12.0));
    assert_eq!(p["theme"], json!("mono"));
    assert_eq!(p["replace"], json!(false));
    for key in ["bounds", "clearspace", "modular", "align", "straight", "symmetry", "margin", "stroke"] {
        assert!(p.get(key).is_some(), "{key}");
    }
}

#[test]
fn the_summary_reads_what_the_draw_reports() {
    let mut form = Form::default();
    form.took(&json!({"layer": 12, "lines": 41, "points": 96, "sym": "VH"}));
    let last = form.last.clone().expect("a summary");
    assert_eq!((last.lines, last.points), (41, 96));
    assert_eq!(last.sym, "VH");
}
