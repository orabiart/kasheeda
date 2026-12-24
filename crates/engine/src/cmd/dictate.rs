//! The microphone, as commands ([`crate::dictate`]): a recording starts, and the WAV of what was said
//! comes back to be transcribed. The device itself is [`crate::capture`]; a test sets a stand-in.
//!
//! Nothing is opened until `dictate.listen` is called, and nothing is kept after `dictate.stop`: one
//! recording is one press.

use serde_json::{Value, json};

use super::{CommandSpec, EngineError, Result, Session, always, bad, cmd};
use crate::capture;
use crate::dictate;

/// The Dictation commands.
pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "dictate.status",
            "Dictation",
            [],
            None,
            "{} what dictation needs and where it sends → {ready: bool (a key is kept, so a recording may be sent), hasKey: bool, endpoint: string (the transcription service), model: string, language: string (the language the words are taken to be in), maxSeconds: number, recording: bool (the microphone is open now)}",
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
            query "dictate.listen",
            "Start Dictation",
            [],
            None,
            "{} opens the microphone and records until `dictate.stop` → {recording: true}. Needs a key: without one nothing is recorded, and the refusal says where the key goes",
            always,
            listen
        ),
        cmd!(
            query "dictate.stop",
            "Stop Dictation",
            [],
            None,
            "{} stops the recording and sends it → {text: string, seconds: number}. The microphone is closed either way",
            always,
            stop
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
        "recording": capture::recorder().recording(),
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

fn listen(_s: &mut Session, _p: &Value) -> Result<Value> {
    const C: &str = "dictate.listen";
    if !dictate::backend().has_key() {
        return Err(EngineError::Other(dictate::no_key()));
    }
    capture::recorder().start().map_err(|e| bad(C, e))?;
    Ok(json!({"recording": true}))
}

fn stop(_s: &mut Session, _p: &Value) -> Result<Value> {
    const C: &str = "dictate.stop";
    let wav = capture::recorder().stop().map_err(|e| bad(C, e))?;
    let seconds = wav_seconds(&wav);
    if seconds > dictate::MAX_SECONDS as f64 {
        return Err(bad(C, format!("that was {seconds:.0} seconds, longer than the {} a dictation takes", dictate::MAX_SECONDS)));
    }
    let text = dictate::transcribe(&wav).map_err(EngineError::Other)?;
    Ok(json!({"text": text, "seconds": seconds}))
}

fn transcribe(_s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "dictate.transcribe";
    let path = super::text_param(p, "audio", C)?.ok_or_else(|| bad(C, "`audio` (a WAV of what was said) is required"))?;
    let wav = std::fs::read(&path).map_err(|e| bad(C, format!("couldn't read {path}: {e}")))?;
    if wav.len() < 44 || &wav[0..4] != b"RIFF" {
        return Err(bad(C, format!("{path} is not a WAV")));
    }
    let text = dictate::transcribe(&wav).map_err(EngineError::Other)?;
    Ok(json!({"text": text}))
}

/// How long the WAV `wav` holds, from its header: the data's length over the rate and the sample
/// size the header gives.
fn wav_seconds(wav: &[u8]) -> f64 {
    if wav.len() < 44 {
        return 0.0;
    }
    let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]) as f64;
    let channels = u16::from_le_bytes([wav[22], wav[23]]).max(1) as f64;
    let bits = u16::from_le_bytes([wav[34], wav[35]]).max(8) as f64;
    let data = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as f64;
    if rate <= 0.0 {
        return 0.0;
    }
    data / (rate * channels * bits / 8.0)
}
