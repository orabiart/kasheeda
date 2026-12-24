//! Dictation (`dictate.status`, `dictate.key`, `dictate.transcribe`): the key is the person's and
//! nothing is recorded for sending or sent without it, and a recording comes back as the text the
//! service heard.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::json;

use crate::capture::{self, Recorder};
use crate::dictate::{self, Backend};
use crate::*;

/// Tests that set the process-wide dictation backend take turns.
fn dictate_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A service that answers with `text` and counts the requests it was sent.
struct Stub {
    text: String,
    calls: AtomicUsize,
}

impl Backend for Stub {
    fn has_key(&self) -> bool {
        true
    }
    fn transcribe(&self, wav: &[u8]) -> std::result::Result<String, String> {
        assert!(wav.starts_with(b"RIFF"), "the request carries a WAV");
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.text.clone())
    }
}

/// A WAV file of `seconds` of silence, in the folder this test made.
fn recording(name: &str, samples: usize) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("vc-dictate-{name}-{}.wav", std::process::id()));
    std::fs::write(&path, dictate::wav(&vec![0i16; samples], dictate::RATE)).unwrap();
    path
}

#[test]
fn a_recording_comes_back_as_the_text_the_service_heard() {
    let _turn = dictate_lock();
    let stub = Arc::new(Stub { text: "بسم الله الرحمن الرحيم".into(), calls: AtomicUsize::new(0) });
    dictate::set_backend(Some(stub.clone() as Arc<dyn Backend>));
    let mut s = Session::new();
    let status = s.execute("dictate.status", &json!({})).unwrap();
    assert_eq!(status["ready"], true, "a key is kept: {status}");
    assert_eq!(status["language"], "ar", "the words are taken to be Arabic");
    assert_eq!(status["model"], dictate::MODEL);
    assert_eq!(status["endpoint"], dictate::DEFAULT_ENDPOINT);
    let audio = recording("words", dictate::RATE as usize / 4);
    let out = s.execute("dictate.transcribe", &json!({"audio": audio.to_string_lossy()})).unwrap();
    assert_eq!(out["text"], "بسم الله الرحمن الرحيم");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 1, "one request for one recording");
    let _ = std::fs::remove_file(&audio);
    dictate::set_backend(None);
}

#[test]
fn a_file_that_is_not_a_wav_is_refused_before_anything_is_sent() {
    let _turn = dictate_lock();
    let stub = Arc::new(Stub { text: "x".into(), calls: AtomicUsize::new(0) });
    dictate::set_backend(Some(stub.clone() as Arc<dyn Backend>));
    let mut s = Session::new();
    let path = std::env::temp_dir().join(format!("vc-dictate-text-{}.txt", std::process::id()));
    std::fs::write(&path, b"not audio").unwrap();
    let refused = s.execute("dictate.transcribe", &json!({"audio": path.to_string_lossy()})).unwrap_err();
    assert!(format!("{refused}").contains("is not a WAV"), "the refusal names the file: {refused}");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 0, "nothing was sent");
    assert!(s.execute("dictate.transcribe", &json!({})).is_err(), "the audio is required");
    let _ = std::fs::remove_file(&path);
    dictate::set_backend(None);
}

#[test]
fn the_key_command_refuses_something_that_is_not_a_key() {
    let _turn = dictate_lock();
    let mut s = Session::new();
    assert!(s.execute("dictate.key", &json!({"key": 42})).is_err(), "a key is text");
}

/// A microphone that hands back a fixed WAV, so the commands around it are tested without a device.
struct FakeMic {
    audio: std::sync::Mutex<Option<Vec<u8>>>,
    running: AtomicUsize,
}

impl Recorder for FakeMic {
    fn start(&self) -> std::result::Result<(), String> {
        self.running.store(1, Ordering::SeqCst);
        Ok(())
    }
    fn stop(&self) -> std::result::Result<Vec<u8>, String> {
        if self.running.swap(0, Ordering::SeqCst) == 0 {
            return Err("nothing is being recorded".into());
        }
        self.audio.lock().unwrap().take().ok_or_else(|| "the microphone heard nothing".to_owned())
    }
    fn recording(&self) -> bool {
        self.running.load(Ordering::SeqCst) == 1
    }
}

#[test]
fn a_press_of_the_microphone_becomes_the_text_of_what_was_said() {
    let _turn = dictate_lock();
    let stub = Arc::new(Stub { text: "الحمد لله".into(), calls: AtomicUsize::new(0) });
    dictate::set_backend(Some(stub.clone() as Arc<dyn Backend>));
    let mic = Arc::new(FakeMic { audio: std::sync::Mutex::new(Some(dictate::wav(&vec![0i16; dictate::RATE as usize], dictate::RATE))), running: AtomicUsize::new(0) });
    capture::set_recorder(Some(mic.clone() as Arc<dyn Recorder>));
    let mut s = Session::new();
    let started = s.execute("dictate.listen", &json!({})).unwrap();
    assert_eq!(started["recording"], true);
    assert!(s.execute("dictate.status", &json!({})).unwrap()["recording"].as_bool().unwrap(), "the status says the microphone is open");
    let out = s.execute("dictate.stop", &json!({})).unwrap();
    assert_eq!(out["text"], "الحمد لله");
    assert_eq!(out["seconds"].as_f64().unwrap().round(), 1.0, "a second of audio is a second");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 1);
    assert!(!s.execute("dictate.status", &json!({})).unwrap()["recording"].as_bool().unwrap(), "the microphone is closed");
    assert!(s.execute("dictate.stop", &json!({})).is_err(), "a second stop has nothing to send");
    capture::set_recorder(None);
    dictate::set_backend(None);
}

#[test]
fn without_a_key_the_microphone_is_not_opened() {
    let _turn = dictate_lock();
    struct Keyless;
    impl Backend for Keyless {
        fn has_key(&self) -> bool {
            false
        }
        fn transcribe(&self, _wav: &[u8]) -> std::result::Result<String, String> {
            Err(dictate::no_key())
        }
    }
    dictate::set_backend(Some(Arc::new(Keyless) as Arc<dyn Backend>));
    let mic = Arc::new(FakeMic { audio: std::sync::Mutex::new(None), running: AtomicUsize::new(0) });
    capture::set_recorder(Some(mic.clone() as Arc<dyn Recorder>));
    let mut s = Session::new();
    let refused = s.execute("dictate.listen", &json!({})).unwrap_err();
    assert!(format!("{refused}").contains("Settings › Dictation"), "the refusal says where the key goes: {refused}");
    assert_eq!(mic.running.load(Ordering::SeqCst), 0, "nothing was opened");
    capture::set_recorder(None);
    dictate::set_backend(None);
}
