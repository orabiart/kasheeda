//! An SVG or SVGZ whose import left something out asks before Save writes over the file it was
//! read from: the file still holds what the document does not, so the engine refuses the write
//! until the person says `acknowledgeLoss`. The same case is covered in the engine's own suite
//! (`crates/engine/src/tests/save.rs`); this copy runs in the UI workflow, which is what CI runs.

use serde_json::json;
use vectorcraft_engine::Session;

/// A file of `name` holding `bytes` in a folder of this test's own, made new for each call.
fn file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kasheeda-svg-lossy-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn an_svg_import_that_left_something_out_requires_confirmation_before_save_back() {
    // Flowed text with no region to set it in, and an inline script: the import leaves both out.
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 200 100">
  <rect x="10" y="10" width="80" height="40" fill="#0a0"/>
  <flowRoot xml:space="preserve"><flowPara>Flowed</flowPara></flowRoot>
  <script type="text/javascript">alert("kept as text, never run")</script>
</svg>"##;
    let files = [("lossy.svg", svg.as_bytes().to_vec()), ("lossy.svgz", vectorcraft_svg::compress(svg))];
    for (name, bytes) in files {
        let path = file(name, &bytes);
        let path = path.to_string_lossy().into_owned();
        let mut s = Session::new();
        let opened = s.execute("document.open", &json!({ "path": path })).unwrap();
        assert!(opened["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().contains("flowRoot")), "{name}: {opened}");
        s.execute("shape.rectangle", &json!({"x": 10, "y": 10, "width": 20, "height": 20})).unwrap();
        // The refusal names what was left out, so the person sees what the file keeps.
        let err = s.execute("document.save", &json!({})).unwrap_err().to_string();
        assert!(err.contains("acknowledgeLoss"), "{name}: {err}");
        assert!(err.contains("flowed text") || err.contains("inline scripts"), "{name}: {err}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: the file is untouched");
        // Save As to another name is not writing over the source: it keeps all it has.
        let copy = format!("{path}.copy.svg");
        s.execute("file.saveAs", &json!({ "path": copy })).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}: Save As leaves the source alone");
        // With the person's word, Save writes over the file it was read from.
        s.execute("file.saveAs", &json!({ "path": path, "acknowledgeLoss": true })).unwrap();
        assert_ne!(std::fs::read(&path).unwrap(), bytes, "{name}: the write went through");
        let _ = std::fs::remove_dir_all(std::path::Path::new(&path).parent().unwrap());
    }
}
