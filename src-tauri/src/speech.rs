//! Local speech for one generated English reply.
//!
//! The UI hands a finished reply text to this stage; it is turned into
//! audible speech with a locally installed Kokoro ONNX model (ONNX Runtime)
//! and one locally installed English voice, then handed to the existing
//! output playback path — there is no second playback path. No network
//! service is ever consulted: without usable local model files this stage
//! reports how to restore them instead of substituting speech from elsewhere.
//! Files are resolved on every attempt (never cached as a failure), so
//! placing or replacing them and trying again works without restarting; a
//! loaded model and voice are reused for later replies. Text is phonemized
//! with the Misaki English rules, tokenized against the model's phoneme
//! vocabulary, synthesized in context-sized chunks, and concatenated into
//! one 24 kHz mono waveform.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

use misaki_rs::{G2P, Language};
use ort::session::Session;
use ort::value::Tensor;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::playback::{PlaybackFailure, PlaybackState, StartedPlayback};
use crate::transcription::find_model_in;

/// File name of the locally installed Kokoro ONNX model.
pub const MODEL_FILENAME: &str = "model_q8f16.onnx";

/// File name of the locally installed English voice pack (one voice).
pub const VOICE_FILENAME: &str = "af_bella.bin";

/// Environment variable overriding the model file location (relative values
/// resolve against the current working directory).
pub const MODEL_ENV_VAR: &str = "PERLINGUAL_TTS_MODEL";

/// Environment variable overriding the voice file location.
pub const VOICE_ENV_VAR: &str = "PERLINGUAL_TTS_VOICE";

/// Sample rate of Kokoro's synthesized waveform.
pub const SAMPLE_RATE: u32 = 24_000;

/// Dimension of the style (voice) vector the model expects per chunk.
const STYLE_DIM: usize = 256;

/// Phoneme tokens per synthesis chunk. The model context holds 512 tokens;
/// the pad token at both ends leaves room for at most 510 real tokens.
const MAX_PHONEMES_PER_CHUNK: usize = 510;

/// Voice rows the voice file must provide: the style row is indexed by the
/// chunk's token count, so every length up to the chunk cap needs its row.
const MIN_VOICE_ROWS: usize = MAX_PHONEMES_PER_CHUNK + 1;

/// Characters of reply text forwarded to synthesis. A generated reply is one
/// or two short sentences; this only guards against pathological lengths.
const MAX_TEXT_CHARS: usize = 2_000;

/// Phoneme vocabulary of the model: symbol to token id. Unknown symbols are
/// dropped during tokenization, as the model's own tokenizer drops them.
const PHONEME_IDS: &[(char, i64)] = &[
    ('$', 0), (';', 1), (':', 2), (',', 3), ('.', 4), ('!', 5),
    ('?', 6), ('\u{a1}', 7), ('\u{bf}', 8), ('\u{2014}', 9), ('\u{2026}', 10), ('"', 11),
    ('\u{ab}', 12), ('\u{bb}', 13), ('\u{201c}', 14), ('\u{201d}', 15), (' ', 16), ('A', 17),
    ('B', 18), ('C', 19), ('D', 20), ('E', 21), ('F', 22), ('G', 23),
    ('H', 24), ('I', 25), ('J', 26), ('K', 27), ('L', 28), ('M', 29),
    ('N', 30), ('O', 31), ('P', 32), ('Q', 33), ('R', 34), ('S', 35),
    ('T', 36), ('U', 37), ('V', 38), ('W', 39), ('X', 40), ('Y', 41),
    ('Z', 42), ('a', 43), ('b', 44), ('c', 45), ('d', 46), ('e', 47),
    ('f', 48), ('g', 49), ('h', 50), ('i', 51), ('j', 52), ('k', 53),
    ('l', 54), ('m', 55), ('n', 56), ('o', 57), ('p', 58), ('q', 59),
    ('r', 60), ('s', 61), ('t', 62), ('u', 63), ('v', 64), ('w', 65),
    ('x', 66), ('y', 67), ('z', 68), ('\u{251}', 69), ('\u{250}', 70), ('\u{252}', 71),
    ('\u{e6}', 72), ('\u{253}', 73), ('\u{299}', 74), ('\u{3b2}', 75), ('\u{254}', 76), ('\u{255}', 77),
    ('\u{e7}', 78), ('\u{257}', 79), ('\u{256}', 80), ('\u{f0}', 81), ('\u{2a4}', 82), ('\u{259}', 83),
    ('\u{258}', 84), ('\u{25a}', 85), ('\u{25b}', 86), ('\u{25c}', 87), ('\u{25d}', 88), ('\u{25e}', 89),
    ('\u{25f}', 90), ('\u{284}', 91), ('\u{261}', 92), ('\u{260}', 93), ('\u{262}', 94), ('\u{29b}', 95),
    ('\u{266}', 96), ('\u{267}', 97), ('\u{127}', 98), ('\u{265}', 99), ('\u{29c}', 100), ('\u{268}', 101),
    ('\u{26a}', 102), ('\u{29d}', 103), ('\u{26d}', 104), ('\u{26c}', 105), ('\u{26b}', 106), ('\u{26e}', 107),
    ('\u{29f}', 108), ('\u{271}', 109), ('\u{26f}', 110), ('\u{270}', 111), ('\u{14b}', 112), ('\u{273}', 113),
    ('\u{272}', 114), ('\u{274}', 115), ('\u{f8}', 116), ('\u{275}', 117), ('\u{278}', 118), ('\u{3b8}', 119),
    ('\u{153}', 120), ('\u{276}', 121), ('\u{298}', 122), ('\u{279}', 123), ('\u{27a}', 124), ('\u{27e}', 125),
    ('\u{27b}', 126), ('\u{280}', 127), ('\u{281}', 128), ('\u{27d}', 129), ('\u{282}', 130), ('\u{283}', 131),
    ('\u{288}', 132), ('\u{2a7}', 133), ('\u{289}', 134), ('\u{28a}', 135), ('\u{28b}', 136), ('\u{2c71}', 137),
    ('\u{28c}', 138), ('\u{263}', 139), ('\u{264}', 140), ('\u{28d}', 141), ('\u{3c7}', 142), ('\u{28e}', 143),
    ('\u{28f}', 144), ('\u{291}', 145), ('\u{290}', 146), ('\u{292}', 147), ('\u{294}', 148), ('\u{2a1}', 149),
    ('\u{295}', 150), ('\u{2a2}', 151), ('\u{1c0}', 152), ('\u{1c1}', 153), ('\u{1c2}', 154), ('\u{1c3}', 155),
    ('\u{2c8}', 156), ('\u{2cc}', 157), ('\u{2d0}', 158), ('\u{2d1}', 159), ('\u{2bc}', 160), ('\u{2b4}', 161),
    ('\u{2b0}', 162), ('\u{2b1}', 163), ('\u{2b2}', 164), ('\u{2b7}', 165), ('\u{2e0}', 166), ('\u{2e4}', 167),
    ('\u{2de}', 168), ('\u{2193}', 169), ('\u{2191}', 170), ('\u{2192}', 171), ('\u{2197}', 172), ('\u{2198}', 173),
    ('\u{329}', 175), ('\'', 176), ('\u{1d7b}', 177),
];

/// Token id of one phoneme symbol, if the model knows it.
fn phoneme_id(symbol: char) -> Option<i64> {
    PHONEME_IDS
        .iter()
        .find(|(known, _)| *known == symbol)
        .map(|(_, id)| *id)
}

/// Why speech could not be produced. Every kind maps to a distinct
/// learner-facing recovery step in the UI; in particular a missing or
/// unloadable local model never masquerades as synthesized speech, and no
/// online service is ever consulted as a fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechFailureKind {
    ModelMissing,
    ModelUnloadable,
    EmptyText,
    SynthesisFailed,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpeechFailure {
    pub kind: SpeechFailureKind,
    pub detail: String,
}

impl SpeechFailure {
    fn new(kind: SpeechFailureKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

fn synthesis_failed(detail: String) -> SpeechFailure {
    SpeechFailure::new(SpeechFailureKind::SynthesisFailed, detail)
}

fn model_missing(detail: String) -> SpeechFailure {
    SpeechFailure::new(SpeechFailureKind::ModelMissing, detail)
}

fn model_unloadable(detail: String) -> SpeechFailure {
    SpeechFailure::new(SpeechFailureKind::ModelUnloadable, detail)
}

/// Why speaking a reply failed, at either stage: producing the speech here,
/// or sounding it through the output playback path. The two failure shapes
/// stay distinct so the UI can show the recovery step for the stage that
/// actually failed.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum SpeakError {
    Speech(SpeechFailure),
    Playback(PlaybackFailure),
}

impl From<SpeechFailure> for SpeakError {
    fn from(failure: SpeechFailure) -> Self {
        SpeakError::Speech(failure)
    }
}

impl From<PlaybackFailure> for SpeakError {
    fn from(failure: PlaybackFailure) -> Self {
        SpeakError::Playback(failure)
    }
}

/// One synthesis run, with timings for the mock-text check (and later
/// diagnostic logging); the IPC call carries only the playback facts.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SynthesizedSpeech {
    pub samples: Vec<f32>,
    pub phonemes: String,
    pub phoneme_tokens: usize,
    pub chunks: usize,
    pub first_chunk_ms: u64,
    pub synthesize_ms: u64,
}

/// Inference session, voice rows, and phonemizer kept together: a run needs
/// all three, and the session is driven mutably.
struct LoadedStage {
    session: Session,
    /// Voice style rows, row `n` holding the style vector for a chunk of
    /// `n` phoneme tokens.
    voice_rows: Vec<f32>,
    g2p: G2P,
}

/// Lazily loaded synthesis stage, shared across replies.
pub struct SpeechState {
    stage: Arc<Mutex<Option<LoadedStage>>>,
}

impl Default for SpeechState {
    fn default() -> Self {
        Self {
            stage: Arc::new(Mutex::new(None)),
        }
    }
}

/// Trim a reply and bound its length before it enters synthesis.
pub fn clamp_text(text: &str) -> String {
    text.trim().chars().take(MAX_TEXT_CHARS).collect()
}

/// Map a phoneme string to model token ids, dropping symbols the model
/// does not know.
pub fn tokenize_phonemes(phonemes: &str) -> Vec<i64> {
    phonemes.chars().filter_map(phoneme_id).collect()
}

/// Split token ids into chunks that fit the model context. A chunk ends at
/// a sentence boundary when one is in reach, else at a word boundary, else
/// hard at the cap; concatenating the chunks reproduces the input exactly.
pub fn chunk_token_ids(ids: &[i64]) -> Vec<Vec<i64>> {
    let mut chunks = Vec::new();
    let mut rest = ids;
    while rest.len() > MAX_PHONEMES_PER_CHUNK {
        let window = &rest[..MAX_PHONEMES_PER_CHUNK];
        // Sentence-ending punctuation: '.' (4), '!' (5), '?' (6). Word
        // boundary: the space token (16). Prefer the latest sentence end,
        // then the latest word boundary, then the hard cap.
        let sentence_end = window
            .iter()
            .rposition(|id| matches!(id, 4 | 5 | 6))
            .map(|index| index + 1);
        let word_end = window
            .iter()
            .rposition(|id| *id == 16)
            .map(|index| index + 1);
        let cut = sentence_end
            .filter(|cut| *cut > 1)
            .or_else(|| word_end.filter(|cut| *cut > 1))
            .unwrap_or(MAX_PHONEMES_PER_CHUNK);
        let (chunk, tail) = rest.split_at(cut);
        chunks.push(chunk.to_vec());
        rest = tail;
    }
    if !rest.is_empty() {
        chunks.push(rest.to_vec());
    }
    chunks
}

/// Search locations for a model file when no environment override is set:
/// `models/` beside the working directory, beside the executable or any of
/// its ancestors, and in the app resource directory. The ancestor walk also
/// finds `<repo>/models/<file>` from `target/<profile>/` executables.
fn model_candidates(app: &AppHandle, filename: &str) -> Vec<PathBuf> {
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
        .map(|base| base.join("models").join(filename))
        .collect()
}

/// Resolve one model file for this attempt. An environment override is
/// authoritative: when set, only that path is considered, so a wrong override
/// reports the exact path instead of silently using another file.
fn resolve_file(
    app: &AppHandle,
    filename: &str,
    env_var: &str,
) -> Result<PathBuf, SpeechFailure> {
    if let Ok(override_path) = std::env::var(env_var) {
        let override_path = override_path.trim();
        if !override_path.is_empty() {
            let path = PathBuf::from(override_path);
            if path.is_file() {
                return Ok(path);
            }
            return Err(model_missing(format!(
                "no file at {} (expected {} from {})",
                path.display(),
                filename,
                env_var
            )));
        }
    }
    let candidates = model_candidates(app, filename);
    find_model_in(&candidates).ok_or_else(|| {
        model_missing(format!(
            "expected {} in the models folder next to the app",
            filename
        ))
    })
}

/// File name of the ONNX Runtime shared library the speech stage loads at
/// runtime. It must sit beside the executable (the build places the copy
/// from the repo's `runtime/` folder there for development runs).
const RUNTIME_DLL_FILENAME: &str = "onnxruntime.dll";

/// Where the ONNX Runtime library may be found: beside the executable,
/// in its parent folder (test binaries live one level below the built
/// application), and in a `runtime/` folder at or above the working
/// directory during development.
fn runtime_dll_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(RUNTIME_DLL_FILENAME));
            if let Some(parent) = dir.parent() {
                candidates.push(parent.join(RUNTIME_DLL_FILENAME));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let mut dir: Option<&Path> = Some(&cwd);
        for _ in 0..3 {
            match dir {
                Some(base) => {
                    candidates.push(base.join("runtime").join(RUNTIME_DLL_FILENAME));
                    dir = base.parent();
                }
                None => break,
            }
        }
    }
    candidates
}

/// The process-wide ONNX Runtime environment, built once from the local
/// runtime library. An initialization failure is kept as a value so
/// session loading can report it as an unloadable local model instead of
/// panicking.
static ENVIRONMENT: LazyLock<Result<ort::environment::Environment, SpeechFailure>> =
    LazyLock::new(|| {
        let dll = runtime_dll_candidates()
            .into_iter()
            .find(|candidate| candidate.is_file())
            .ok_or_else(|| {
                model_unloadable(format!(
                    "the ONNX Runtime library {} was not found next to the application",
                    RUNTIME_DLL_FILENAME
                ))
            })?;
        let builder = ort::init_from(&dll).map_err(|error| {
            model_unloadable(format!(
                "could not load the ONNX Runtime library {}: {}",
                dll.display(),
                error
            ))
        })?;
        builder.build().map_err(|error| {
            model_unloadable(format!(
                "could not initialize the local speech engine from {}: {}",
                dll.display(),
                error
            ))
        })
    });

fn inference_environment() -> Result<&'static ort::environment::Environment, SpeechFailure> {
    match &*ENVIRONMENT {
        Ok(environment) => Ok(environment),
        Err(failure) => Err(failure.clone()),
    }
}

/// Load the inference session from an exact path, keeping "file is not
/// there" apart from "file is there but cannot be loaded".
fn load_session(path: &Path) -> Result<Session, SpeechFailure> {
    if !path.is_file() {
        return Err(model_missing(format!("no model file at {}", path.display())));
    }
    let environment = inference_environment()?;
    // Level 3 (layout) optimization, not ORT_ENABLE_ALL: session creation
    // with the full-optimization level access-violates inside ONNX
    // Runtime while loading this quantized model (reproduced locally on
    // ORT 1.31; Disable through Level 3 all load cleanly).
    Session::builder(environment)
        .map_err(|error| {
            model_unloadable(format!(
                "could not configure the local speech engine: {}",
                error
            ))
        })?
        .with_optimization_level(ort::session::builder::GraphOptimizationLevel::Level3)
        .map_err(|error| {
            model_unloadable(format!(
                "could not configure the local speech engine: {}",
                error
            ))
        })?
        .with_intra_threads(4)
        .map_err(|error| {
            model_unloadable(format!(
                "could not configure the local speech engine: {}",
                error
            ))
        })?
        .commit_from_file(path)
        .map_err(|error| {
            model_unloadable(format!(
                "could not load the model file at {}: {}",
                path.display(),
                error
            ))
        })
}

/// Load the voice pack from an exact path as little-endian float rows,
/// keeping "file is not there" apart from "file is there but unusable".
fn load_voice(path: &Path) -> Result<Vec<f32>, SpeechFailure> {
    if !path.is_file() {
        return Err(model_missing(format!(
            "no voice file at {}",
            path.display()
        )));
    }
    let bytes = std::fs::read(path).map_err(|error| {
        model_unloadable(format!(
            "could not read the voice file at {}: {}",
            path.display(),
            error
        ))
    })?;
    if bytes.len() % 4 != 0 {
        return Err(model_unloadable(format!(
            "the voice file at {} is not a whole number of samples",
            path.display()
        )));
    }
    let values: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();
    if values.len() % STYLE_DIM != 0 || values.len() / STYLE_DIM < MIN_VOICE_ROWS {
        return Err(model_unloadable(format!(
            "the voice file at {} does not hold a usable voice",
            path.display()
        )));
    }
    Ok(values)
}

/// Load everything one synthesis run needs from exact paths.
fn load_stage(model_path: &Path, voice_path: &Path) -> Result<LoadedStage, SpeechFailure> {
    Ok(LoadedStage {
        session: load_session(model_path)?,
        voice_rows: load_voice(voice_path)?,
        g2p: G2P::new(Language::EnglishUS),
    })
}

/// Synthesize one clamped, non-empty reply text into 24 kHz mono samples on
/// the calling (blocking) thread. `started` anchors the first-chunk timing.
fn synthesize(
    stage: &mut LoadedStage,
    text: &str,
    started: Instant,
) -> Result<SynthesizedSpeech, SpeechFailure> {
    let (phonemes, _) = stage
        .g2p
        .g2p(text)
        .map_err(|error| synthesis_failed(format!("could not phonemize the reply: {:?}", error)))?;
    let token_ids = tokenize_phonemes(&phonemes);
    if token_ids.is_empty() {
        return Err(synthesis_failed(
            "the reply produced no speakable phonemes".to_string(),
        ));
    }
    let chunks = chunk_token_ids(&token_ids);

    let mut samples: Vec<f32> = Vec::new();
    let mut first_chunk_ms = 0u64;
    for chunk in &chunks {
        let style_row = chunk.len();
        let style_start = style_row * STYLE_DIM;
        let style_end = style_start + STYLE_DIM;
        let Some(style) = stage.voice_rows.get(style_start..style_end) else {
            return Err(model_unloadable(
                "the voice file has no style rows for this reply length".to_string(),
            ));
        };
        let mut padded: Vec<i64> = Vec::with_capacity(chunk.len() + 2);
        padded.push(0);
        padded.extend_from_slice(chunk);
        padded.push(0);
        let chunk_len = padded.len();

        let input_ids = Tensor::from_array((vec![1usize, chunk_len], padded)).map_err(|error| {
            synthesis_failed(format!("could not prepare the model inputs: {}", error))
        })?;
        let style = Tensor::from_array((vec![1usize, STYLE_DIM], style.to_vec())).map_err(
            |error| synthesis_failed(format!("could not prepare the model inputs: {}", error)),
        )?;
        let speed =
            Tensor::from_array((vec![1usize], vec![1.0f32])).map_err(|error| {
                synthesis_failed(format!("could not prepare the model inputs: {}", error))
            })?;

        let outputs = stage
            .session
            .run(ort::inputs! {
                "input_ids" => input_ids,
                "style" => style,
                "speed" => speed,
            })
            .map_err(|error| {
                synthesis_failed(format!("speech synthesis failed: {}", error))
            })?;
        if first_chunk_ms == 0 {
            first_chunk_ms = started.elapsed().as_millis() as u64;
        }
        let waveform = outputs
            .get("waveform")
            .ok_or_else(|| synthesis_failed("the model returned no waveform".to_string()))?
            .try_extract_array::<f32>()
            .map_err(|error| {
                synthesis_failed(format!("could not read the synthesized audio: {}", error))
            })?;
        samples.extend_from_slice(waveform.as_slice().ok_or_else(|| {
            synthesis_failed("the synthesized audio was not contiguous".to_string())
        })?);
    }
    if samples.is_empty() {
        return Err(synthesis_failed(
            "the model produced no audio for this reply".to_string(),
        ));
    }
    Ok(SynthesizedSpeech {
        samples,
        phonemes,
        phoneme_tokens: token_ids.len(),
        chunks: chunks.len(),
        first_chunk_ms,
        synthesize_ms: started.elapsed().as_millis() as u64,
    })
}

/// Read one reply text aloud: synthesize locally, then hand the samples to
/// the existing playback path. Resolves once the device is sounding.
#[tauri::command]
pub async fn speak_reply(
    app: AppHandle,
    speech: State<'_, SpeechState>,
    playback: State<'_, PlaybackState>,
    text: String,
) -> Result<StartedPlayback, SpeakError> {
    let text = clamp_text(&text);
    if text.is_empty() {
        return Err(SpeechFailure::new(
            SpeechFailureKind::EmptyText,
            "no reply text was supplied to speak",
        )
        .into());
    }
    let model_path = resolve_file(&app, MODEL_FILENAME, MODEL_ENV_VAR)?;
    let voice_path = resolve_file(&app, VOICE_FILENAME, VOICE_ENV_VAR)?;
    let started = Instant::now();
    let slot = Arc::clone(&speech.stage);
    let samples = tauri::async_runtime::spawn_blocking(move || {
        let mut guard = slot
            .lock()
            .map_err(|_| synthesis_failed("speech state was poisoned".to_string()))?;
        if guard.is_none() {
            *guard = Some(load_stage(&model_path, &voice_path)?);
        }
        let stage = guard.as_mut().expect("stage loaded above");
        let synthesized = synthesize(stage, &text, started)?;
        Ok::<Vec<f32>, SpeechFailure>(synthesized.samples)
    })
    .await
    .map_err(|error| {
        synthesis_failed(format!("speech synthesis was interrupted: {}", error))
    })??;

    playback
        .play(Some(app), samples, SAMPLE_RATE, 1)
        .map_err(SpeakError::Playback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_trimmed_and_bounded_before_synthesis() {
        assert_eq!(clamp_text("  Hello.  "), "Hello.");
        assert_eq!(clamp_text("   "), "");

        let long = "word ".repeat(1000);
        let clamped = clamp_text(&long);
        assert_eq!(clamped.chars().count(), MAX_TEXT_CHARS);
    }

    #[test]
    fn phoneme_symbols_map_to_model_token_ids() {
        // 'a' is a letter token, 'ɑ' (U+0251) an IPA token, 'ˈ' (U+02C8)
        // the primary-stress token, '.' ends a sentence, and symbols the
        // model does not know ('9', '€') are dropped.
        let ids = tokenize_phonemes("ˈɑ a.9€");
        assert_eq!(ids, vec![156, 69, 16, 43, 4]);
    }

    #[test]
    fn chunking_never_exceeds_the_context_and_preserves_tokens() {
        // One long clauseless run: only word boundaries and the hard cap
        // can cut it.
        let words: Vec<i64> = (0..300).flat_map(|_| [43i64, 16]).collect();
        let chunks = chunk_token_ids(&words);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(chunk.len() <= MAX_PHONEMES_PER_CHUNK);
            assert!(!chunk.is_empty());
        }
        assert_eq!(chunks.concat(), words);

        // Sentence ends are preferred cut points.
        let sentences: Vec<i64> = (0..40).flat_map(|_| [43i64, 43, 4, 16]).collect();
        let chunks = chunk_token_ids(&sentences);
        for chunk in &chunks[..chunks.len() - 1] {
            assert!(chunk.len() <= MAX_PHONEMES_PER_CHUNK);
            let last = *chunk.last().expect("chunk is not empty");
            assert!(matches!(last, 4 | 16), "chunk ends at a boundary, got {}", last);
        }
        assert_eq!(chunks.concat(), sentences);
    }

    #[test]
    fn short_token_runs_stay_in_one_chunk() {
        let ids = tokenize_phonemes("həloʊ");
        let chunks = chunk_token_ids(&ids);
        assert_eq!(chunks, vec![ids]);
        assert!(chunk_token_ids(&[]).is_empty());
    }

    #[test]
    fn missing_voice_file_is_reported_as_missing_not_unloadable() {
        let missing = std::env::temp_dir().join("perlingual-definitely-no-such-voice.bin");
        let failure = load_voice(&missing).err().expect("load fails");
        assert_eq!(failure.kind, SpeechFailureKind::ModelMissing);
    }

    #[test]
    fn corrupt_voice_file_is_reported_as_unloadable() {
        let dir = std::env::temp_dir().join(format!(
            "perlingual-corrupt-voice-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let corrupt = dir.join(VOICE_FILENAME);
        std::fs::write(&corrupt, b"this is not a voice pack").expect("corrupt voice");

        let failure = load_voice(&corrupt).err().expect("load fails");
        assert_eq!(failure.kind, SpeechFailureKind::ModelUnloadable);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_model_file_is_reported_as_missing_not_unloadable() {
        let missing = std::env::temp_dir().join("perlingual-definitely-no-such-speech-model.onnx");
        let failure = load_session(&missing).err().expect("load fails");
        assert_eq!(failure.kind, SpeechFailureKind::ModelMissing);
    }

    #[test]
    fn corrupt_model_file_is_reported_as_unloadable() {
        let dir = std::env::temp_dir().join(format!(
            "perlingual-corrupt-speech-model-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let corrupt = dir.join(MODEL_FILENAME);
        std::fs::write(&corrupt, b"this is not an onnx model").expect("corrupt model");

        let failure = load_session(&corrupt).err().expect("load fails");
        assert_eq!(failure.kind, SpeechFailureKind::ModelUnloadable);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Mock-reply check: feed prepared English text through the same
    /// phonemize-and-synthesize path as a generated reply and print timings.
    ///   MOCK_TEXT="..." PERLINGUAL_TTS_MODEL=<model> PERLINGUAL_TTS_VOICE=<voice> [--ignored]
    /// Asserts non-silent level and a plausible spoken duration.
    #[test]
    #[ignore = "requires MOCK_TEXT, PERLINGUAL_TTS_MODEL, PERLINGUAL_TTS_VOICE and --ignored"]
    fn mock_text_synthesizes_non_silent_speech() {
        let text = std::env::var("MOCK_TEXT").expect("MOCK_TEXT set");
        let model_path = PathBuf::from(std::env::var(MODEL_ENV_VAR).expect("model path set"));
        let voice_path = PathBuf::from(std::env::var(VOICE_ENV_VAR).expect("voice path set"));
        let text = clamp_text(&text);
        assert!(!text.is_empty(), "mock text must not be blank");

        let mut stage = load_stage(&model_path, &voice_path).expect("local TTS stage loads");
        for run in 1..=2 {
            let started = Instant::now();
            let synthesized = synthesize(&mut stage, &text, started).expect("mock text synthesizes");
            let samples = &synthesized.samples;
            let rms = (samples.iter().map(|value| value * value).sum::<f32>()
                / samples.len() as f32)
                .sqrt();
            let peak = samples
                .iter()
                .fold(0.0f32, |peak, value| peak.max(value.abs()));
            let duration_s = samples.len() as f64 / SAMPLE_RATE as f64;
            println!(
                "MOCK_SPEECH run={} phoneme_tokens={} chunks={} first_chunk_ms={} synthesize_ms={} audio_s={:.2} rms={:.4} peak={:.3}",
                run,
                synthesized.phoneme_tokens,
                synthesized.chunks,
                synthesized.first_chunk_ms,
                synthesized.synthesize_ms,
                duration_s,
                rms,
                peak
            );
            println!("MOCK_PHONEMES {}", synthesized.phonemes);
            assert!(rms > 0.01, "synthesized audio is not silent (rms {})", rms);
            assert!(peak > 0.05, "synthesized audio has real level (peak {})", peak);
            // English speech runs at roughly 10–20 phoneme tokens per
            // second; the whole mock text must land in a plausible band.
            assert!(
                (0.02 * text.len() as f64) < duration_s && duration_s < (0.5 * text.len() as f64),
                "spoken duration {:.2}s implausible for {} characters",
                duration_s,
                text.len()
            );
        }
    }

    /// Live-device check: synthesize a mock reply and play it through the
    /// same playback path as generated speech to the end, on a machine with
    /// speakers or headphones:
    ///   MOCK_TEXT="..." PERLINGUAL_TTS_MODEL=<model> PERLINGUAL_TTS_VOICE=<voice> [--ignored]
    #[test]
    #[ignore = "requires MOCK_TEXT, PERLINGUAL_TTS_MODEL, PERLINGUAL_TTS_VOICE, a real output device and --ignored"]
    fn mock_text_speaks_through_output_device() {
        use crate::playback::PlaybackStatus;

        let text = std::env::var("MOCK_TEXT").expect("MOCK_TEXT set");
        let model_path = PathBuf::from(std::env::var(MODEL_ENV_VAR).expect("model path set"));
        let voice_path = PathBuf::from(std::env::var(VOICE_ENV_VAR).expect("voice path set"));
        let text = clamp_text(&text);
        assert!(!text.is_empty(), "mock text must not be blank");

        let mut stage = load_stage(&model_path, &voice_path).expect("local TTS stage loads");
        let reply_arrived = Instant::now();
        let synthesized = synthesize(&mut stage, &text, reply_arrived).expect("mock text synthesizes");
        let audio_ms = (synthesized.samples.len() as u64) * 1000 / SAMPLE_RATE as u64;

        let playback = PlaybackState::new();
        let started = playback
            .play(None, synthesized.samples, SAMPLE_RATE, 1)
            .expect("mock speech starts on the default output device");
        let first_audio_ms = reply_arrived.elapsed().as_millis() as u64;
        println!(
            "MOCK_PLAYBACK first_audio_ms={} audio_ms={} device={} device_rate={} duration_ms={}",
            first_audio_ms,
            audio_ms,
            started.device_name,
            started.sample_rate,
            started.duration_ms
        );
        assert_eq!(started.duration_ms, audio_ms);

        let deadline = Instant::now() + std::time::Duration::from_millis(audio_ms + 10_000);
        loop {
            let snapshot = playback.state();
            if snapshot.status == PlaybackStatus::Finished {
                assert_eq!(snapshot.playback_id, Some(started.playback_id));
                break;
            }
            assert_eq!(snapshot.status, PlaybackStatus::Playing);
            assert!(
                Instant::now() < deadline,
                "mock speech did not finish playing before the deadline"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        println!(
            "MOCK_PLAYBACK finished after_ms={}",
            reply_arrived.elapsed().as_millis()
        );
    }
}
