//! Dictation: what a person says becomes text, for the type tools.
//!
//! Three things stand between the microphone and a transcription service, and every one of them
//! is the person's to set:
//!
//! 1. **A key.** Dictation uses Groq's transcription endpoint (Whisper large-v3, which takes
//!    Arabic). Nothing is recorded for sending, and nothing is sent, until a key of the person's
//!    own is in the system key store: Keychain on macOS, Credential Manager on Windows, the Secret
//!    Service on Linux ([`key`]). The key is never in a file and never in the build.
//! 2. **The microphone.** The capture side opens the input device only while the person holds
//!    dictation down, and writes what it heard to a WAV that [`transcribe`] takes.
//! 3. **The audio.** One recording, one request: a 16-bit mono WAV of the words just said, to the
//!    transcription endpoint and nowhere else. The response is the text.
//!
//! Line Vector's macOS app has the same shape (a microphone and Arabic speech recognition for
//! «المساعد الذكي»); this is the dictation half of it, and the half that needs no account of ours:
//! the key is the person's and the service is theirs to change.
//!
//! [`transcribe`] takes the audio already recorded, so everything here can be tested with a stub
//! service and a WAV file: `docs/line-vector-gaps.md` is where the decision to build it this way is
//! written down.

use std::sync::{Arc, PoisonError, RwLock};

/// The transcription endpoint: OpenAI-compatible, so a person may point [`set_endpoint`] at a
/// compatible service of their own instead.
pub const DEFAULT_ENDPOINT: &str = "https://api.groq.com/openai/v1/audio/transcriptions";

/// The model: Whisper large-v3, which transcribes Arabic. The turbo model is faster and less
/// accurate, and dictation is short enough that accuracy is worth more than speed.
pub const MODEL: &str = "whisper-large-v3";

/// The language the words are in, as the endpoint takes it (ISO-639-1). Arabic improves accuracy
/// and latency over letting the service guess.
pub const LANGUAGE: &str = "ar";

/// The longest recording one request sends, in seconds. Groq takes 25 MB on the free tier, which is
/// far more; a minute of dictation is the useful length and a longer one is a mistake.
pub const MAX_SECONDS: u32 = 60;

/// The rate the capture side records at: 16 kHz mono is what the service downsamples to.
pub const RATE: u32 = 16_000;

/// A transcription service, and the key that goes with it. The app uses [`Service`]; a test sets a
/// stand-in with [`set_backend`].
pub trait Backend: Send + Sync {
    /// Whether a key of the person's is kept. Without one, nothing is recorded for sending and
    /// nothing is sent.
    fn has_key(&self) -> bool;
    /// Sends `wav` and returns the text the service heard.
    fn transcribe(&self, wav: &[u8]) -> Result<String, String>;
}

static BACKEND: RwLock<Option<Arc<dyn Backend>>> = RwLock::new(None);
static ENDPOINT: RwLock<Option<String>> = RwLock::new(None);

/// Use `backend` for dictation (`None`: the service, [`Service`]).
pub fn set_backend(backend: Option<Arc<dyn Backend>>) {
    *BACKEND.write().unwrap_or_else(PoisonError::into_inner) = backend;
}

/// The backend dictation uses: the one [`set_backend`] set, else the service.
pub fn backend() -> Arc<dyn Backend> {
    BACKEND.read().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_else(|| Arc::new(Service::new()))
}

/// Send transcriptions to `endpoint` instead of [`DEFAULT_ENDPOINT`] (a compatible service of the
/// person's own), or back to it with `None`.
pub fn set_endpoint(endpoint: Option<String>) {
    *ENDPOINT.write().unwrap_or_else(PoisonError::into_inner) = endpoint;
}

/// The endpoint transcriptions go to.
pub fn endpoint() -> String {
    ENDPOINT.read().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_else(|| DEFAULT_ENDPOINT.to_owned())
}

/// Turns what was recorded into the audio one request carries: a 16-bit mono WAV.
pub fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// The multipart body one request carries: the model, the language and the audio, as the endpoint
/// takes them. `boundary` separates the parts and must not occur in the audio.
pub fn multipart(boundary: &str, wav: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(wav.len() + 512);
    for (name, value) in [("model", MODEL), ("language", LANGUAGE), ("response_format", "json")] {
        out.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
    }
    out.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"dictation.wav\"\r\nContent-Type: audio/wav\r\n\r\n").as_bytes(),
    );
    out.extend_from_slice(wav);
    out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    out
}

/// The text in a transcription response: `{"text": "…"}`.
pub fn transcript(body: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(body).map_err(|e| format!("the transcription service answered with something that isn't JSON: {e}"))?;
    value
        .get("text")
        .and_then(serde_json::Value::as_str)
        .map(|text| text.trim().to_owned())
        .ok_or_else(|| "the transcription service answered without `text`".to_owned())
}

/// A boundary for one request: fixed, since the audio is a WAV whose bytes cannot hold it.
const BOUNDARY: &str = "kasheeda-dictation-boundary-7f3c";

/// The service: Groq's transcription endpoint, with the person's key.
pub struct Service;

impl Service {
    /// The service, reading the key from the system key store as each request needs it.
    pub fn new() -> Self {
        Service
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

impl Backend for Service {
    fn has_key(&self) -> bool {
        key::get().is_some()
    }

    fn transcribe(&self, wav: &[u8]) -> Result<String, String> {
        let Some(key) = key::get() else { return Err(no_key()) };
        let (url, auth, content_type) = (endpoint(), format!("Bearer {key}"), format!("multipart/form-data; boundary={BOUNDARY}"));
        let body = multipart(BOUNDARY, wav);
        let response = ureq::post(url.as_str()).header("Authorization", auth).header("Content-Type", content_type).send(body);
        let response = match response {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(code)) => {
                return Err(match code {
                    401 | 403 => "the transcription service refused the key: check it in Settings, or make a new one".to_owned(),
                    429 => "the transcription service is at its rate limit: try again in a minute".to_owned(),
                    _ => format!("the transcription service answered HTTP {code}"),
                });
            }
            Err(e) => return Err(format!("couldn't reach the transcription service: {e}")),
        };
        let body = response.into_body().read_to_string().map_err(|e| format!("the transcription service's answer didn't arrive: {e}"))?;
        transcript(&body)
    }
}

/// What a person reads when dictation needs a key.
pub fn no_key() -> String {
    "dictation needs your own transcription key: add one in Settings › Dictation, and nothing is recorded for sending until you do".to_owned()
}

/// The key dictation sends with, in the system key store and never in a file.
pub mod key {
    /// The store's service and account: one entry, in the same key store the plug-in grants use.
    const SERVICE: &str = "org.storytold.ka.dictation";
    const ACCOUNT: &str = "groq";

    /// The key kept, if one is.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn get() -> Option<String> {
        let entry = crate::store::grant_keys::connect().ok()?.build(SERVICE, ACCOUNT, None).ok()?;
        match entry.get_secret() {
            Ok(secret) => String::from_utf8(secret).ok().map(|key| key.trim().to_owned()).filter(|key| !key.is_empty()),
            Err(_) => None,
        }
    }

    /// The key kept, if one is. The web build has no system key store.
    #[cfg(target_arch = "wasm32")]
    pub fn get() -> Option<String> {
        None
    }

    /// Keeps `key`, replacing the one kept. `key` is trimmed; an empty key clears it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set(key: &str) -> Result<(), String> {
        let key = key.trim();
        let entry = crate::store::grant_keys::connect()
            .map_err(|e| format!("the system key store can't be reached: {e}"))?
            .build(SERVICE, ACCOUNT, None)
            .map_err(|e| format!("the system key store can't be reached: {e}"))?;
        if key.is_empty() {
            return match entry.delete_credential() {
                Ok(()) => Ok(()),
                Err(keyring_core::Error::NoEntry) => Ok(()),
                Err(e) => Err(format!("the key store wouldn't delete the key: {e}")),
            };
        }
        entry.set_secret(key.as_bytes()).map_err(|e| format!("the key store wouldn't keep the key: {e}"))
    }

    /// Keeps `key`. The web build has no system key store.
    #[cfg(target_arch = "wasm32")]
    pub fn set(_key: &str) -> Result<(), String> {
        Err("the web build has no system key store".into())
    }
}

/// Transcribes `wav` with the backend in use.
pub fn transcribe(wav: &[u8]) -> Result<String, String> {
    backend().transcribe(wav)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A backend that answers with a fixed text and counts the requests, so a command can be tested
    /// without a service or a key.
    struct Stub {
        text: String,
        key: bool,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl Backend for Stub {
        fn has_key(&self) -> bool {
            self.key
        }
        fn transcribe(&self, wav: &[u8]) -> Result<String, String> {
            assert!(wav.starts_with(b"RIFF"), "the audio is a WAV");
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(self.text.clone())
        }
    }

    fn stub(text: &str) -> Arc<Stub> {
        Arc::new(Stub { text: text.to_owned(), key: true, calls: std::sync::atomic::AtomicUsize::new(0) })
    }

    #[test]
    fn a_wav_of_sixteen_kilohertz_mono_sixteen_bit_carries_the_samples() {
        let samples = [0i16, 1, -1, 32_767, -32_768];
        let wav = wav(&samples, RATE);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]), RATE, "the rate");
        assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1, "one channel");
        assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16, "sixteen bits a sample");
        assert_eq!(u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize, samples.len() * 2, "the data's length");
        assert_eq!(wav.len(), 44 + samples.len() * 2);
        let last = i16::from_le_bytes([wav[wav.len() - 2], wav[wav.len() - 1]]);
        assert_eq!(last, -32_768, "the samples are little-endian, in order");
        assert_eq!(u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]) as usize, wav.len() - 8, "the RIFF length counts the rest");
    }

    #[test]
    fn the_request_carries_the_model_the_language_and_the_audio() {
        let audio = wav(&[1i16, 2, 3], RATE);
        let body = multipart(BOUNDARY, &audio);
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains(&format!("name=\"model\"\r\n\r\n{MODEL}")), "the model: {text}");
        assert!(text.contains(&format!("name=\"language\"\r\n\r\n{LANGUAGE}")), "the language: {text}");
        assert!(text.contains("name=\"file\"; filename=\"dictation.wav\""), "the file: {text}");
        assert!(text.contains("Content-Type: audio/wav"), "the file's type: {text}");
        assert!(text.ends_with(&format!("\r\n--{BOUNDARY}--\r\n")), "the body ends the multipart: {text}");
        let at = body.windows(audio.len()).position(|w| w == audio.as_slice()).expect("the audio is in the body");
        assert!(at > 0 && at + audio.len() < body.len(), "the audio is between the parts");
    }

    #[test]
    fn the_transcript_is_the_text_the_service_heard() {
        assert_eq!(transcript(r#"{"text":"  مرحبا  "}"#).unwrap(), "مرحبا");
        assert_eq!(transcript(r#"{"text":""}"#).unwrap(), "");
        assert!(transcript(r#"{"words":[]}"#).is_err(), "an answer without text is an error");
        assert!(transcript("not json").is_err(), "an answer that isn't JSON is an error");
    }

    #[test]
    fn a_recording_reaches_the_backend_and_its_text_comes_back() {
        let backend = stub("بسم الله");
        set_backend(Some(backend.clone() as Arc<dyn Backend>));
        let text = transcribe(&wav(&[0i16; 160], RATE)).expect("a transcription");
        assert_eq!(text, "بسم الله");
        assert_eq!(backend.calls.load(std::sync::atomic::Ordering::SeqCst), 1, "one request");
        set_backend(None);
    }

    #[test]
    fn without_a_key_nothing_is_sent() {
        struct Keyless;
        impl Backend for Keyless {
            fn has_key(&self) -> bool {
                false
            }
            fn transcribe(&self, _wav: &[u8]) -> Result<String, String> {
                Err(no_key())
            }
        }
        set_backend(Some(Arc::new(Keyless) as Arc<dyn Backend>));
        let refused = transcribe(&wav(&[0i16; 16], RATE)).unwrap_err();
        assert!(refused.contains("Settings › Dictation"), "the refusal says where the key goes: {refused}");
        set_backend(None);
    }
}
