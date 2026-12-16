//! Local speech recognition for one finished hold-to-talk turn.
//!
//! The UI ends a hold through the capture stage, then asks for the delivered
//! turn to be transcribed here. Audio never leaves the machine: samples are
//! downmixed to the 16 kHz mono float format the recognition engine expects,
//! transcribed with a locally installed English model, and only the resulting
//! text is handed back to the UI.
//!
//! The model is resolved on every attempt (never cached as a failure), so
//! placing or replacing the model file and trying again works without
//! restarting. A successfully loaded model is kept in memory and reused for
//! later turns.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::capture::{CaptureState, CapturedTurn};

/// File name of the locally installed English recognition model.
pub const MODEL_FILENAME: &str = "ggml-small.en.bin";

/// Environment variable that overrides the model file location. A relative
/// value is resolved against the current working directory.
pub const MODEL_ENV_VAR: &str = "PERLINGUAL_WHISPER_MODEL";

const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Why a transcription could not produce text. Every kind maps to a distinct
/// learner-facing recovery step in the UI; in particular an empty result
/// (nothing recognized in the audio) is never confused with a missing or
/// unloadable model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionFailureKind {
    /// No model file exists at any searched location (or at the override).
    ModelMissing,
    /// A model file exists but the engine cannot load it.
    ModelUnloadable,
    /// The engine ran, but no speech was recognized (empty transcript).
    EmptyTranscript,
    /// There is no captured turn waiting to be transcribed.
    NoCapture,
    /// The engine itself failed while transcribing.
    TranscriptionFailed,
}

#[derive(Debug, Clone, Serialize)]
pub struct TranscriptionFailure {
    pub kind: TranscriptionFailureKind,
    pub detail: String,
}

impl TranscriptionFailure {
    fn new(kind: TranscriptionFailureKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.to_string(),
        }
    }
}

/// Recognized speech for one captured turn, shown to the learner as-is.
#[derive(Debug, Clone, Serialize)]
pub struct Transcript {
    pub turn_id: u64,
    pub text: String,
}

/// Lazily loaded recognition model, shared across turns.
pub struct TranscriptionState {
    context: Arc<Mutex<Option<WhisperContext>>>,
}

impl Default for TranscriptionState {
    fn default() -> Self {
        Self {
            context: Arc::new(Mutex::new(None)),
        }
    }
}

/// Turn interleaved capture samples into mono samples at the engine's sample
/// rate. Channels are averaged per frame, then the stream is resampled with
/// linear interpolation. Sample values are clamped to the expected range.
pub fn to_mono_target_rate(samples: &[f32], sample_rate: u32, channels: u16) -> Vec<f32> {
    let channels = usize::from(channels.max(1));
    let mono: Vec<f32> = samples
        .chunks_exact(channels)
        .map(|frame| {
            let sum: f32 = frame.iter().sum();
            (sum / channels as f32).clamp(-1.0, 1.0)
        })
        .collect();
    if sample_rate == 0 || sample_rate == TARGET_SAMPLE_RATE || mono.is_empty() {
        return mono;
    }
    let out_len = (mono.len() as u64 * u64::from(TARGET_SAMPLE_RATE) + u64::from(sample_rate) / 2)
        / u64::from(sample_rate);
    let ratio = f64::from(sample_rate) / f64::from(TARGET_SAMPLE_RATE);
    let mut out = Vec::with_capacity(out_len as usize);
    for i in 0..out_len as usize {
        let position = i as f64 * ratio;
        let index = position.floor() as usize;
        let fraction = (position - index as f64) as f32;
        let current = mono[index];
        let next = mono.get(index + 1).copied().unwrap_or(current);
        out.push(current + (next - current) * fraction);
    }
    out
}

/// Join recognized segment texts into one transcript line, collapsing runs of
/// whitespace. Returns an empty string when nothing was recognized. Segments
/// carrying only the engine's blank-audio marker are dropped: they mean
/// "no speech in this audio", never words to show the learner.
pub fn join_transcript(segments: &[String]) -> String {
    let joined = segments
        .iter()
        .map(|segment| segment.trim())
        .filter(|segment| !segment.is_empty() && *segment != "[BLANK_AUDIO]")
        .collect::<Vec<_>>()
        .join(" ");
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Build the result for a finished transcription run, distinguishing a usable
/// transcript from an empty recognition result.
pub fn transcript_or_empty(
    turn_id: u64,
    segments: &[String],
) -> Result<Transcript, TranscriptionFailure> {
    let text = join_transcript(segments);
    if text.is_empty() {
        return Err(TranscriptionFailure::new(
            TranscriptionFailureKind::EmptyTranscript,
            "no speech was recognized in the captured audio",
        ));
    }
    Ok(Transcript { turn_id, text })
}

/// The first candidate path that is an existing file, if any.
pub fn find_model_in(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|candidate| candidate.is_file())
        .cloned()
}

/// Search locations for the model file when no environment override is set:
/// a `models/` folder beside the working directory, beside the executable or
/// any of its ancestors, and in the app resource directory. The documented
/// development layout is `<repo>/models/ggml-small.en.bin`; the ancestor walk
/// also finds it from the usual `target/<profile>/` executable locations.
fn model_candidates(app: &AppHandle) -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(Path::to_path_buf);
        for _ in 0..4 {
            match dir {
                Some(parent) => {
                    bases.push(parent.clone());
                    dir = parent.parent().map(Path::to_path_buf);
                }
                None => break,
            }
        }
    }
    if let Ok(resource_dir) = app.path().resource_dir() {
        bases.push(resource_dir);
    }
    bases.push(PathBuf::new());
    bases
        .iter()
        .map(|base| base.join("models").join(MODEL_FILENAME))
        .collect()
}

/// Resolve the model file for this attempt. An environment override is
/// authoritative: when set, only that path is considered, so a wrong override
/// reports the exact path instead of silently using another model.
fn resolve_model_path(app: &AppHandle) -> Result<PathBuf, TranscriptionFailure> {
    if let Ok(override_path) = std::env::var(MODEL_ENV_VAR) {
        let override_path = override_path.trim();
        if !override_path.is_empty() {
            let path = PathBuf::from(override_path);
            if path.is_file() {
                return Ok(path);
            }
            return Err(TranscriptionFailure::new(
                TranscriptionFailureKind::ModelMissing,
                &format!("no model file at {}", path.display()),
            ));
        }
    }
    let candidates = model_candidates(app);
    find_model_in(&candidates).ok_or_else(|| {
        TranscriptionFailure::new(
            TranscriptionFailureKind::ModelMissing,
            &format!(
                "expected {} in the models folder next to the app",
                MODEL_FILENAME
            ),
        )
    })
}

/// Load the model from an exact path, keeping "file is not there" apart from
/// "file is there but cannot be loaded".
fn load_context(path: &Path) -> Result<WhisperContext, TranscriptionFailure> {
    if !path.is_file() {
        return Err(TranscriptionFailure::new(
            TranscriptionFailureKind::ModelMissing,
            &format!("no model file at {}", path.display()),
        ));
    }
    WhisperContext::new_with_params(path, WhisperContextParameters::default()).map_err(|error| {
        TranscriptionFailure::new(
            TranscriptionFailureKind::ModelUnloadable,
            &format!(
                "could not load the model file at {}: {}",
                path.display(),
                error
            ),
        )
    })
}

fn transcription_failed(detail: String) -> TranscriptionFailure {
    TranscriptionFailure::new(TranscriptionFailureKind::TranscriptionFailed, &detail)
}

/// Transcribe one delivered turn. Runs entirely on the calling (blocking)
/// thread; the loaded model is reused across turns.
fn transcribe_turn(
    slot: &Mutex<Option<WhisperContext>>,
    model_path: &Path,
    turn: &CapturedTurn,
) -> Result<Transcript, TranscriptionFailure> {
    let audio = to_mono_target_rate(&turn.samples, turn.sample_rate, turn.channels);
    if audio.is_empty() {
        return Err(TranscriptionFailure::new(
            TranscriptionFailureKind::EmptyTranscript,
            "captured audio contained no samples to recognize",
        ));
    }
    let mut guard = slot
        .lock()
        .map_err(|_| transcription_failed("recognition state was poisoned".to_string()))?;
    if guard.is_none() {
        *guard = Some(load_context(model_path)?);
    }
    let context = guard.as_ref().expect("context loaded above");
    let mut state = context
        .create_state()
        .map_err(|error| transcription_failed(format!("could not start recognition: {}", error)))?;

    let mut params = FullParams::new(SamplingStrategy::BeamSearch {
        beam_size: 5,
        patience: -1.0,
    });
    params.set_language(Some("en"));
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_print_special(false);

    state
        .full(params, &audio)
        .map_err(|error| transcription_failed(format!("recognition failed: {}", error)))?;

    let segments: Vec<String> = state.as_iter().map(|segment| segment.to_string()).collect();
    drop(guard);
    transcript_or_empty(turn.id, &segments)
}

/// Transcribe the most recently delivered captured turn. The turn is consumed
/// either way, so a failed attempt never replays stale audio on retry; the
/// learner simply holds the button again.
#[tauri::command]
pub async fn transcribe_last_turn(
    app: AppHandle,
    capture: State<'_, CaptureState>,
    state: State<'_, TranscriptionState>,
) -> Result<Transcript, TranscriptionFailure> {
    let Some(turn) = capture.take_last_turn() else {
        return Err(TranscriptionFailure::new(
            TranscriptionFailureKind::NoCapture,
            "no captured turn is waiting to be transcribed",
        ));
    };
    let model_path = resolve_model_path(&app)?;
    let slot = Arc::clone(&state.context);
    tauri::async_runtime::spawn_blocking(move || transcribe_turn(&slot, &model_path, &turn))
        .await
        .map_err(|error| transcription_failed(format!("recognition was interrupted: {}", error)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmix_averages_stereo_frames_at_target_rate() {
        // 16 kHz stereo: (L + R) / 2 per frame.
        let samples = vec![1.0, -1.0, 0.5, 0.25, -0.5, 0.5];
        assert_eq!(
            to_mono_target_rate(&samples, 16_000, 2),
            vec![0.0, 0.375, 0.0]
        );
    }

    #[test]
    fn resample_48k_to_16k_picks_every_third_sample() {
        let samples: Vec<f32> = (0..9).map(|i| i as f32 / 10.0).collect();
        let out = to_mono_target_rate(&samples, 48_000, 1);
        assert_eq!(out, vec![0.0, 0.3, 0.6]);
    }

    #[test]
    fn resample_8k_to_16k_interpolates_midpoints() {
        let samples = vec![0.0, 1.0, 0.0];
        let out = to_mono_target_rate(&samples, 8_000, 1);
        // 3 samples at 8 kHz round to 6 samples at 16 kHz; the trailing
        // sample holds the last value.
        assert_eq!(out, vec![0.0, 0.5, 1.0, 0.5, 0.0, 0.0]);
    }

    #[test]
    fn blank_audio_marker_is_not_a_transcript() {
        assert_eq!(join_transcript(&["[BLANK_AUDIO]".to_string()]), "");
        let failure =
            transcript_or_empty(1, &["[BLANK_AUDIO]".to_string()]).expect_err("blank audio");
        assert_eq!(failure.kind, TranscriptionFailureKind::EmptyTranscript);
    }

    #[test]
    fn join_transcript_trims_and_collapses_whitespace() {
        let segments = vec![
            "  Hello there. ".to_string(),
            String::new(),
            " General.  ".to_string(),
        ];
        assert_eq!(join_transcript(&segments), "Hello there. General.");
        assert_eq!(join_transcript(&["  ".to_string()]), "");
    }

    #[test]
    fn empty_recognition_is_distinguished_from_a_transcript() {
        let failure = transcript_or_empty(3, &["  ".to_string()]).expect_err("empty");
        assert_eq!(failure.kind, TranscriptionFailureKind::EmptyTranscript);

        let transcript =
            transcript_or_empty(3, &[" Good morning. ".to_string()]).expect("transcript");
        assert_eq!(transcript.turn_id, 3);
        assert_eq!(transcript.text, "Good morning.");
    }

    #[test]
    fn find_model_in_returns_first_existing_file() {
        let dir = std::env::temp_dir().join(format!(
            "perlingual-transcription-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let present = dir.join(MODEL_FILENAME);
        std::fs::write(&present, b"placeholder").expect("placeholder model");
        let missing = dir.join("absent.bin");

        assert_eq!(
            find_model_in(&[missing.clone(), present.clone()]),
            Some(present.clone())
        );
        assert_eq!(find_model_in(&[missing]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_model_file_is_reported_as_missing_not_unloadable() {
        let missing = std::env::temp_dir().join("perlingual-definitely-no-such-model.bin");
        let failure = load_context(&missing).err().expect("load fails");
        assert_eq!(failure.kind, TranscriptionFailureKind::ModelMissing);
    }

    #[test]
    fn corrupt_model_file_is_reported_as_unloadable() {
        let dir =
            std::env::temp_dir().join(format!("perlingual-corrupt-model-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let corrupt = dir.join(MODEL_FILENAME);
        std::fs::write(&corrupt, b"this is not a whisper model").expect("corrupt model");

        let failure = load_context(&corrupt).err().expect("load fails");
        assert_eq!(failure.kind, TranscriptionFailureKind::ModelUnloadable);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Minimal PCM16 WAV reader for the mock-speech check below.
    fn read_wav_pcm16(path: &str) -> (Vec<f32>, u32, u16) {
        let bytes = std::fs::read(path).expect("mock wav readable");
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        let (mut sample_rate, mut channels) = (0u32, 0u16);
        let mut data: &[u8] = &[];
        let mut offset = 12;
        while offset + 8 <= bytes.len() {
            let id = &bytes[offset..offset + 4];
            let size =
                u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
            let body = &bytes[offset + 8..offset + 8 + size];
            match id {
                b"fmt " => {
                    channels = u16::from_le_bytes(body[2..4].try_into().unwrap());
                    sample_rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
                }
                b"data" => data = body,
                _ => {}
            }
            offset += 8 + size + (size % 2);
        }
        assert!(sample_rate > 0 && channels > 0 && !data.is_empty());
        let samples = data
            .chunks_exact(2)
            .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0)
            .collect();
        (samples, sample_rate, channels)
    }

    /// Mock-speech check: feed a prepared WAV through the same transcribed-turn
    /// path as captured audio (downmix/resample, then the local engine) and
    /// compare against the expected words. Requires a real model file:
    ///   MOCK_WAV=<wav> MOCK_EXPECT=<comma-list> PERLINGUAL_WHISPER_MODEL=<model>
    /// For a silence mock set MOCK_EXPECT_EMPTY=1 instead of MOCK_EXPECT.
    #[test]
    #[ignore = "requires MOCK_WAV, PERLINGUAL_WHISPER_MODEL and --ignored"]
    fn mock_wav_transcribes_through_capture_path() {
        let wav_path = std::env::var("MOCK_WAV").expect("MOCK_WAV set");
        let model_path = PathBuf::from(std::env::var(MODEL_ENV_VAR).expect("model path set"));
        let (samples, sample_rate, channels) = read_wav_pcm16(&wav_path);
        let turn = CapturedTurn {
            id: 1,
            samples,
            sample_rate,
            channels,
        };
        let slot = Mutex::new(None);
        let result = transcribe_turn(&slot, &model_path, &turn);

        if std::env::var_os("MOCK_EXPECT_EMPTY").is_some() {
            let failure = result.expect_err("silence yields no transcript");
            assert_eq!(failure.kind, TranscriptionFailureKind::EmptyTranscript);
            println!("MOCK_RESULT empty_transcript as expected for {}", wav_path);
            return;
        }

        let transcript = result.expect("mock speech transcribes");
        println!("MOCK_TRANSCRIPT {}", transcript.text);
        let expect = std::env::var("MOCK_EXPECT").expect("MOCK_EXPECT set");
        let lowered = transcript.text.to_lowercase();
        for needle in expect.split(',') {
            let needle = needle.trim().to_lowercase();
            assert!(
                lowered.contains(&needle),
                "expected {:?} inside {:?}",
                needle,
                transcript.text
            );
        }
    }
}
