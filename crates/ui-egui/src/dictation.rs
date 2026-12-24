//! Dictation in the interface: the microphone button, the key, and what a person reads when either is
//! missing.
//!
//! The engine owns the recording and the service ([`vectorcraft_engine::dictate`]); this holds the
//! two things the interface needs around them: whether a key is kept (asked once and kept until the
//! key changes, so no frame reads the system key store) and the commands themselves.

use std::cell::Cell;

use crate::VectorcraftApp;

thread_local! {
    /// Whether a key is kept, once it has been asked: the system key store is not read every frame.
    static HAS_KEY: Cell<Option<bool>> = const { Cell::new(None) };
    /// The key being typed in Preferences, before it is kept. Never written anywhere else: the field
    /// starts empty and is emptied again once the key is in the store.
    static DRAFT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The key being typed, as it stands.
pub fn draft() -> String {
    DRAFT.with(|draft| draft.borrow().clone())
}

/// Keeps `key` as the draft, while it is typed.
pub fn set_draft(key: String) {
    DRAFT.with(|draft| *draft.borrow_mut() = key);
}

/// Forgets the draft: the key is kept, and the field starts empty again.
pub fn clear_draft() {
    set_draft(String::new());
}

/// Whether a key of the person's is kept, asking the engine the first time.
pub fn has_key(app: &mut VectorcraftApp) -> bool {
    if let Some(kept) = HAS_KEY.with(std::cell::Cell::get) {
        return kept;
    }
    let kept = app.run("dictate.status", serde_json::json!({})).ok().and_then(|v| v["hasKey"].as_bool()).unwrap_or(false);
    HAS_KEY.with(|cell| cell.set(Some(kept)));
    kept
}

/// Sets what is known about the key, for a test that draws the interface with one kept.
#[cfg(test)]
pub fn set_has_key(kept: bool) {
    HAS_KEY.with(|cell| cell.set(Some(kept)));
}

/// Whether the microphone is open now: the engine's recorder, which is a thread-local read and not a
/// command, so the button can ask every frame.
pub fn recording() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        vectorcraft_engine::capture::recorder().recording()
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

/// Keeps `key` in the system key store and forgets what was known about it.
pub fn set_key(app: &mut VectorcraftApp, key: &str) -> Result<(), String> {
    app.run("dictate.key", serde_json::json!({ "key": key })).map_err(|e| e.to_string())?;
    HAS_KEY.with(|cell| cell.set(None));
    Ok(())
}

/// Opens the microphone, or stops it and returns the text of what was said.
pub fn toggle(app: &mut VectorcraftApp) -> Result<Option<String>, String> {
    if recording() {
        let stopped = app.run("dictate.stop", serde_json::json!({})).map_err(|e| e.to_string())?;
        return Ok(stopped.get("text").and_then(|t| t.as_str()).map(str::to_owned));
    }
    app.run("dictate.listen", serde_json::json!({})).map_err(|e| e.to_string())?;
    Ok(None)
}
