//! The microphone: one press, one recording, as a WAV that [`crate::dictate`] takes.
//!
//! The device is opened when a recording starts and closed when it stops, on the thread that asked
//! ([`Recorder`]). The samples come back from the audio thread into a buffer, the channels are mixed
//! to mono and the rate is brought to the 16 kHz the transcription service works in.
//!
//! The capture itself is cpal, built for the two desktops that have a microphone without a system
//! library to install (Windows, macOS). Linux and the web build record nothing: the runner has no
//! device, and cpal there wants ALSA's headers at build time. A test sets a stand-in with
//! [`set_recorder`], which is how the commands around the microphone are tested.

use std::sync::{Arc, PoisonError, RwLock};

/// A microphone: a recording starts, and the WAV of what was said comes back when it stops.
pub trait Recorder: Send + Sync {
    /// Opens the device and starts recording.
    fn start(&self) -> Result<(), String>;
    /// Stops the recording, closes the device and returns a 16-bit mono WAV of what it heard.
    fn stop(&self) -> Result<Vec<u8>, String>;
    /// Whether a recording is running now.
    fn recording(&self) -> bool;
}

static RECORDER: RwLock<Option<Arc<dyn Recorder>>> = RwLock::new(None);

/// Use `recorder` for dictation (`None`: the platform's, [`platform`]).
pub fn set_recorder(recorder: Option<Arc<dyn Recorder>>) {
    *RECORDER.write().unwrap_or_else(PoisonError::into_inner) = recorder;
}

/// The recorder dictation uses: the one [`set_recorder`] set, else the platform's.
pub fn recorder() -> Arc<dyn Recorder> {
    RECORDER.read().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_else(platform)
}

/// The platform's microphone.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn platform() -> Arc<dyn Recorder> {
    Arc::new(mic::Mic)
}

/// The platform's microphone: there is none here, and the refusal says so rather than pretending.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn platform() -> Arc<dyn Recorder> {
    Arc::new(NoMicrophone)
}

/// A machine with no microphone in this build.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
struct NoMicrophone;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
impl Recorder for NoMicrophone {
    fn start(&self) -> Result<(), String> {
        Err("dictation's microphone is built for Windows and macOS; this build records nothing".into())
    }
    fn stop(&self) -> Result<Vec<u8>, String> {
        Err("dictation's microphone is built for Windows and macOS; this build records nothing".into())
    }
    fn recording(&self) -> bool {
        false
    }
}

/// Brings `samples` at `rate` with `channels` channels to 16 kHz mono, as 16-bit samples: the
/// channels are averaged and the rate is brought down by averaging the samples each output sample
/// covers. Averaging is a low pass of its own, which is what keeps the aliasing a plain decimation
/// would fold into the words out of them.
pub fn mono_16k(samples: &[f32], rate: u32, channels: u16) -> Vec<i16> {
    let channels = channels.max(1) as usize;
    let mono: Vec<f32> = samples.chunks_exact(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32).collect();
    let step = if rate > crate::dictate::RATE { rate as f64 / crate::dictate::RATE as f64 } else { 1.0 };
    let out_len = ((mono.len() as f64) / step).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let from = (i as f64 * step).floor() as usize;
        let to = (((i + 1) as f64 * step).floor() as usize).max(from + 1).min(mono.len());
        let window = &mono[from..to];
        let average = window.iter().sum::<f32>() / window.len() as f32;
        out.push((average.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }
    out
}

/// The microphone, through cpal: a stream opened at the device's own rate and format, the samples
/// gathered on the audio thread and turned into a WAV when the recording stops.
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod mic {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, Sample, SampleFormat, SizedSample};

    use super::{Recorder, mono_16k};

    /// What a running recording holds: the stream (kept alive here, and dropped where it was made),
    /// the samples the audio thread is filling, and the device's own rate and channel count.
    struct Running {
        stream: cpal::Stream,
        samples: Arc<Mutex<Vec<f32>>>,
        rate: u32,
        channels: u16,
    }

    thread_local! {
        /// The recording of this thread. A stream belongs to the thread that made it, so it is kept
        /// here and never in a global.
        static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
    }

    /// The microphone this build records from.
    pub(super) struct Mic;

    impl Mic {
        /// The default input device and its configuration.
        fn device() -> Result<(cpal::Device, cpal::SupportedStreamConfig), String> {
            let host = cpal::default_host();
            let device = host.default_input_device().ok_or_else(|| "there is no microphone to record from".to_owned())?;
            let config = device.default_input_config().map_err(|e| format!("the microphone's configuration couldn't be read: {e}"))?;
            Ok((device, config))
        }
    }

    impl Recorder for Mic {
        fn start(&self) -> Result<(), String> {
            if self.recording() {
                return Ok(());
            }
            let (device, config) = Self::device()?;
            let samples = Arc::new(Mutex::new(Vec::<f32>::new()));
            let running = samples.clone();
            let failed = Arc::new(AtomicBool::new(false));
            let on_error = failed.clone();
            let error = move |e: cpal::Error| {
                // A device that went away mid-recording ends it; the person hears about it from the
                // stop, which finds no samples.
                if !matches!(e.kind(), cpal::ErrorKind::DeviceChanged | cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) {
                    on_error.store(true, Ordering::Relaxed);
                }
            };
            let collect = move |data: &[f32]| {
                if let Ok(mut kept) = running.lock() {
                    kept.extend_from_slice(data);
                }
            };
            let stream = match config.sample_format() {
                SampleFormat::F32 => build::<f32>(&device, &config, collect, error),
                SampleFormat::I16 => build::<i16>(&device, &config, collect, error),
                SampleFormat::I32 => build::<i32>(&device, &config, collect, error),
                other => return Err(format!("this microphone records in a format dictation can't read ({other})")),
            }?;
            stream.play().map_err(|e| format!("the microphone wouldn't start: {e}"))?;
            let rate = config.sample_rate();
            let channels = config.channels();
            RUNNING.with(|running| *running.borrow_mut() = Some(Running { stream, samples, rate, channels }));
            Ok(())
        }

        fn stop(&self) -> Result<Vec<u8>, String> {
            let Some(running) = RUNNING.with(|running| running.borrow_mut().take()) else {
                return Err("nothing is being recorded".into());
            };
            // Dropping the stream closes the device; the samples are what the audio thread filled.
            drop(running.stream);
            let samples = running.samples.lock().map_err(|_| "the recording was lost".to_owned())?.clone();
            let mono = mono_16k(&samples, running.rate, running.channels);
            if mono.is_empty() {
                return Err("the microphone heard nothing".into());
            }
            Ok(crate::dictate::wav(&mono, crate::dictate::RATE))
        }

        fn recording(&self) -> bool {
            RUNNING.with(|running| running.borrow().is_some())
        }
    }

    /// Builds the input stream that calls `collect` with each buffer, in `T`'s own format converted
    /// to `f32`.
    fn build<T>(
        device: &cpal::Device,
        config: &cpal::SupportedStreamConfig,
        mut collect: impl FnMut(&[f32]) + Send + 'static,
        error: impl FnMut(cpal::Error) + Send + 'static,
    ) -> Result<cpal::Stream, String>
    where
        T: SizedSample + Send + 'static,
        f32: FromSample<T>,
    {
        let mut buffer: Vec<f32> = Vec::new();
        device
            .build_input_stream::<T, _, _>(
                config.clone().into(),
                move |data: &[T], _: &cpal::InputCallbackInfo| {
                    buffer.clear();
                    buffer.extend(data.iter().map(|s| f32::from_sample(*s)));
                    collect(&buffer);
                },
                error,
                None,
            )
            .map_err(|e| format!("the microphone wouldn't open: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_are_mixed_and_the_rate_comes_to_sixteen_kilohertz() {
        // Two channels at 48 kHz: a second of a 1 kHz square, one channel inverted.
        let rate = 48_000u32;
        let mut samples = Vec::new();
        for i in 0..rate {
            let value = if (i / 24) % 2 == 0 { 0.5 } else { -0.5 };
            samples.push(value);
            samples.push(-value);
        }
        let mono = mono_16k(&samples, rate, 2);
        assert!((mono.len() as i64 - crate::dictate::RATE as i64).abs() <= 1, "a second stays a second: {}", mono.len());
        // The channels cancel: the same words in both ears with one inverted is silence.
        assert!(mono.iter().all(|s| *s == 0), "the channels are averaged");
    }

    #[test]
    fn a_rate_already_at_sixteen_kilohertz_is_kept() {
        let samples: Vec<f32> = (0..16_000).map(|i| if i % 100 < 50 { 0.25 } else { -0.25 }).collect();
        let mono = mono_16k(&samples, crate::dictate::RATE, 1);
        assert_eq!(mono.len(), 16_000);
        assert!(mono.iter().any(|s| *s > 0) && mono.iter().any(|s| *s < 0), "the words survive");
    }

    #[test]
    fn without_a_recorder_running_stopping_says_so() {
        let mic = platform();
        assert!(!mic.recording(), "nothing is recording before a start");
        assert!(mic.stop().is_err(), "a stop without a start has nothing to send");
    }
}
