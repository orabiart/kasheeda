//! Dictation as commands ([`crate::dictate`]): the key the person's own transcription service takes,
//! and the text of a recording. Nothing here opens a document or changes one: the app records, calls
//! `dictate.transcribe`, and puts the text where the person is typing.

use serde_json::{Value, json};

use super::{CommandSpec, EngineError, Result, Session, always, bad, cmd, text_param};
use crate::dictate;

/// The Dictation commands.
pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "dictate.status",
            "Dictation",
            [],
            None,
            "what dictation needs and where it sends → {ready: bool (a key is kept, so a recording may be sent), hasKey: bool, endpoint: string (the transcription service), model: string, language: string (the language the words are taken to be in), maxSeconds: number}",
            always,
            status
        ),
        cmd!(
            query "dictate.key",
            "Dictation Key",
            [],
            None,
            "{key?: string (the person's own transcription key; \"\" or null deletes the one kept)} keeps the key in the system key store, where it is never a file and never part of a build; nothing is recorded for sending and nothing is sent until a key is kept → {hasKey: bool}. Not journaled: the key is never written down",
            always,
            key
        ),
        cmd!(
            query "dictate.transcribe",
            "Transcribe",
            [],
            None,
            "{audio: path (a WAV of what was said, 16-bit mono)} sends it to the transcription service with the key kept and returns the text → {text: string}. Without a key nothing is sent (the command fails and says where the key goes)",
            always,
            transcribe
        ),
    ]
}

fn status(_s: &mut Session, _p: &Value) -> Result<Value> {
    let backend = dictate::backend();
    Ok(json!({
        "ready": backend.has_key(),
        "hasKey": backend.has_key(),
        "endpoint": dictate::endpoint(),
        "model": dictate::MODEL,
        "language": dictate::LANGUAGE,
        "maxSeconds": dictate::MAX_SECONDS,
    }))
}

fn key(_s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "dictate.key";
    match p.get("key") {
        None | Some(Value::Null) => {}
        Some(Value::String(key)) => dictate::key::set(key).map_err(EngineError::Other)?,
        Some(_) => return Err(bad(C, "`key` must be a string")),
    }
    Ok(json!({"hasKey": dictate::backend().has_key()}))
}

fn transcribe(_s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "dictate.transcribe";
    let path = text_param(p, "audio", C)?.ok_or_else(|| bad(C, "`audio` (a WAV of what was said) is required"))?;
    let wav = std::fs::read(&path).map_err(|e| bad(C, format!("couldn't read {path}: {e}")))?;
    if wav.len() < 44 || &wav[0..4] != b"RIFF" {
        return Err(bad(C, format!("{path} is not a WAV")));
    }
    let text = dictate::transcribe(&wav).map_err(EngineError::Other)?;
    Ok(json!({"text": text}))
}
