//! Local text reply for one recognized English transcript.
//!
//! The UI hands a finished transcript to this stage; the reply is generated
//! on this machine with a locally installed instruction model and only the
//! reply text is returned. No network service is ever consulted: without a
//! usable local model this stage reports how to restore one instead of
//! substituting a reply from elsewhere.
//!
//! The model is resolved on every attempt (never cached as a failure), so
//! placing or replacing the model file and trying again works without
//! restarting. A successfully loaded model is kept in memory and reused for
//! later turns. Each reply gets a fresh context, so no conversation state is
//! carried between turns.

use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::{LlamaChatMessage, LlamaChatTemplate, LlamaModel};
use llama_cpp_2::sampling::LlamaSampler;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::transcription::find_model_in;

/// File name of the locally installed English instruction model.
pub const MODEL_FILENAME: &str = "qwen2.5-1.5b-instruct-q4_k_m.gguf";

/// Environment variable that overrides the model file location. A relative
/// value is resolved against the current working directory.
pub const MODEL_ENV_VAR: &str = "PERLINGUAL_LLM_MODEL";

/// Context window for one reply. The prompt is deliberately short (system
/// instruction plus one clamped transcript) and the output is clamped, so a
/// small window keeps per-turn setup cheap.
const CONTEXT_TOKENS: u32 = 2048;

/// Hard cap on generated tokens per reply. Bounds both the time to a reply
/// and the length of speech a later voice stage would have to synthesize.
const MAX_NEW_TOKENS: usize = 80;

/// Characters of transcript forwarded to the model. Recognition already
/// returns one spoken turn; this only guards against pathological lengths.
const MAX_TRANSCRIPT_CHARS: usize = 500;

/// Instruction framing every reply: a short, speakable English answer to a
/// spoken turn, nothing more.
const SYSTEM_PROMPT: &str = "You are a friendly English conversation partner for a learner practicing spoken English aloud. Reply in English only, in one or two short, simple sentences (under 40 words in total), directly answering or reacting to what the learner said. Do not add explanations, lists, or translations.";

/// Why a reply could not be produced. Every kind maps to a distinct
/// learner-facing recovery step in the UI; in particular a missing or
/// unloadable model never masquerades as a generated reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyFailureKind {
    /// No model file exists at any searched location (or at the override).
    ModelMissing,
    /// A model file exists but the engine cannot load it.
    ModelUnloadable,
    /// No usable transcript was supplied, so the model was never called.
    EmptyTranscript,
    /// The engine itself failed, or produced no reply text.
    GenerationFailed,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReplyFailure {
    pub kind: ReplyFailureKind,
    pub detail: String,
}

impl ReplyFailure {
    fn new(kind: ReplyFailureKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.to_string(),
        }
    }
}

fn generation_failed(detail: String) -> ReplyFailure {
    ReplyFailure::new(ReplyFailureKind::GenerationFailed, &detail)
}

/// Text reply for one spoken turn, shown to the learner as-is.
#[derive(Debug, Clone, Serialize)]
pub struct Reply {
    pub text: String,
}

/// One generation run, with the timings a diagnostic stage needs to tell
/// prompt processing and token decoding apart. The timing fields are measured
/// here and consumed by the mock-model check (and later diagnostic logging);
/// the IPC reply itself carries only the text for now.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GeneratedReply {
    pub text: String,
    pub prompt_tokens: usize,
    pub generated_tokens: usize,
    pub first_token_ms: u64,
    pub decode_ms: u64,
}

/// Backend and model kept together: a context borrows both.
struct LoadedModel {
    backend: LlamaBackend,
    model: LlamaModel,
}

/// Lazily loaded instruction model, shared across turns.
pub struct ReplyState {
    model: Arc<Mutex<Option<LoadedModel>>>,
}

impl Default for ReplyState {
    fn default() -> Self {
        Self {
            model: Arc::new(Mutex::new(None)),
        }
    }
}

/// Trim a transcript and bound its length before it enters the prompt.
pub fn clamp_transcript(transcript: &str) -> String {
    transcript
        .trim()
        .chars()
        .take(MAX_TRANSCRIPT_CHARS)
        .collect()
}

/// Collapse generated text to one spoken line. Returns an empty string when
/// the model produced nothing but whitespace.
pub fn clean_reply(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Build the reply text for one generation run, distinguishing a usable
/// reply from an empty one.
pub fn reply_or_empty(raw: &str) -> Result<String, ReplyFailure> {
    let text = clean_reply(raw);
    if text.is_empty() {
        return Err(generation_failed(
            "the local model produced no reply text".to_string(),
        ));
    }
    Ok(text)
}

/// Search locations for the model file when no environment override is set:
/// a `models/` folder beside the working directory, beside the executable or
/// any of its ancestors, and in the app resource directory. The documented
/// development layout is `<repo>/models/qwen2.5-1.5b-instruct-q4_k_m.gguf`;
/// the ancestor walk also finds it from the usual `target/<profile>/`
/// executable locations.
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
fn resolve_model_path(app: &AppHandle) -> Result<PathBuf, ReplyFailure> {
    if let Ok(override_path) = std::env::var(MODEL_ENV_VAR) {
        let override_path = override_path.trim();
        if !override_path.is_empty() {
            let path = PathBuf::from(override_path);
            if path.is_file() {
                return Ok(path);
            }
            return Err(ReplyFailure::new(
                ReplyFailureKind::ModelMissing,
                &format!("no model file at {}", path.display()),
            ));
        }
    }
    let candidates = model_candidates(app);
    find_model_in(&candidates).ok_or_else(|| {
        ReplyFailure::new(
            ReplyFailureKind::ModelMissing,
            &format!(
                "expected {} in the models folder next to the app",
                MODEL_FILENAME
            ),
        )
    })
}

/// Load the model from an exact path, keeping "file is not there" apart from
/// "file is there but cannot be loaded".
fn load_model(path: &Path) -> Result<LoadedModel, ReplyFailure> {
    if !path.is_file() {
        return Err(ReplyFailure::new(
            ReplyFailureKind::ModelMissing,
            &format!("no model file at {}", path.display()),
        ));
    }
    let backend = LlamaBackend::init().map_err(|error| {
        ReplyFailure::new(
            ReplyFailureKind::ModelUnloadable,
            &format!("could not initialize the local reply engine: {}", error),
        )
    })?;
    let model = LlamaModel::load_from_file(&backend, path, &LlamaModelParams::default()).map_err(
        |error| {
            ReplyFailure::new(
                ReplyFailureKind::ModelUnloadable,
                &format!(
                    "could not load the model file at {}: {}",
                    path.display(),
                    error
                ),
            )
        },
    )?;
    Ok(LoadedModel { backend, model })
}

/// Render the short system+user prompt through the model's own chat
/// template, falling back to the generic ChatML template when the model file
/// carries none.
fn build_prompt(model: &LlamaModel, transcript: &str) -> Result<String, ReplyFailure> {
    let template = match model.chat_template(None) {
        Ok(template) => template,
        Err(_) => LlamaChatTemplate::new("chatml")
            .map_err(|error| generation_failed(format!("no usable chat template: {}", error)))?,
    };
    let messages: Vec<LlamaChatMessage> = [
        LlamaChatMessage::new("system".to_string(), SYSTEM_PROMPT.to_string()),
        LlamaChatMessage::new("user".to_string(), transcript.to_string()),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .map_err(|error| generation_failed(format!("could not build the prompt: {}", error)))?;
    model
        .apply_chat_template(&template, &messages, true)
        .map_err(|error| generation_failed(format!("could not build the prompt: {}", error)))
}

/// Generate one reply for a clamped, non-empty transcript. Runs entirely on
/// the calling (blocking) thread; the loaded model is reused across turns.
fn generate_reply(loaded: &LoadedModel, transcript: &str) -> Result<GeneratedReply, ReplyFailure> {
    let model = &loaded.model;
    let prompt = build_prompt(model, transcript)?;
    let vocab = model.vocab();
    // Special tokens must parse: the chat template speaks in markers such as
    // the assistant header, which are single special tokens, not text.
    let prompt_tokens = vocab.tokenize(prompt.as_bytes(), false, true);
    if prompt_tokens.is_empty() {
        return Err(generation_failed(
            "the prompt produced no tokens".to_string(),
        ));
    }
    if prompt_tokens.len() + MAX_NEW_TOKENS > CONTEXT_TOKENS as usize {
        return Err(generation_failed(
            "the prompt does not fit the reply context".to_string(),
        ));
    }

    let params = LlamaContextParams::default().with_n_ctx(Some(
        NonZeroU32::new(CONTEXT_TOKENS).expect("context token count is a nonzero constant"),
    ));
    let mut ctx = model
        .new_context(&loaded.backend, params)
        .map_err(|error| {
            generation_failed(format!("could not start reply generation: {}", error))
        })?;

    let started = Instant::now();
    let last = prompt_tokens.len() - 1;
    let mut batch = LlamaBatch::new(prompt_tokens.len(), 1);
    for (index, token) in prompt_tokens.iter().enumerate() {
        batch
            .add(*token, index as i32, &[0], index == last)
            .map_err(|error| {
                generation_failed(format!("could not process the prompt: {}", error))
            })?;
    }
    ctx.decode(&mut batch)
        .map_err(|error| generation_failed(format!("reply generation failed: {}", error)))?;

    let mut sampler = LlamaSampler::chain_simple([
        LlamaSampler::top_k(40),
        LlamaSampler::temp(0.7),
        LlamaSampler::dist(42),
    ]);

    let mut output: Vec<u8> = Vec::new();
    let mut generated_tokens = 0usize;
    let mut first_token_ms: Option<u64> = None;
    let mut position = prompt_tokens.len() as i32;
    for _ in 0..MAX_NEW_TOKENS {
        let token = sampler.sample(&ctx, batch.n_tokens() - 1);
        if first_token_ms.is_none() {
            first_token_ms = Some(started.elapsed().as_millis() as u64);
        }
        if vocab.is_eog(token) {
            break;
        }
        sampler.accept(token);
        output.extend_from_slice(&vocab.token_to_piece(token, false, None));
        generated_tokens += 1;
        batch.clear();
        batch
            .add(token, position, &[0], true)
            .map_err(|error| generation_failed(format!("reply generation failed: {}", error)))?;
        ctx.decode(&mut batch)
            .map_err(|error| generation_failed(format!("reply generation failed: {}", error)))?;
        position += 1;
    }

    let text = reply_or_empty(&String::from_utf8_lossy(&output))?;
    Ok(GeneratedReply {
        text,
        prompt_tokens: prompt_tokens.len(),
        generated_tokens,
        first_token_ms: first_token_ms.unwrap_or(0),
        decode_ms: started.elapsed().as_millis() as u64,
    })
}

/// Reply to one recognized transcript. The transcript stays with the UI; this
/// stage only returns the generated text.
#[tauri::command]
pub async fn reply_to_transcript(
    app: AppHandle,
    state: State<'_, ReplyState>,
    transcript: String,
) -> Result<Reply, ReplyFailure> {
    let transcript = clamp_transcript(&transcript);
    if transcript.is_empty() {
        return Err(ReplyFailure::new(
            ReplyFailureKind::EmptyTranscript,
            "no transcript was supplied to reply to",
        ));
    }
    let model_path = resolve_model_path(&app)?;
    let slot = Arc::clone(&state.model);
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = slot
            .lock()
            .map_err(|_| generation_failed("reply state was poisoned".to_string()))?;
        if guard.is_none() {
            *guard = Some(load_model(&model_path)?);
        }
        let loaded = guard.as_ref().expect("model loaded above");
        let generated = generate_reply(loaded, &transcript)?;
        Ok(Reply {
            text: generated.text,
        })
    })
    .await
    .map_err(|error| generation_failed(format!("reply generation was interrupted: {}", error)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_reply_collapses_whitespace_to_one_spoken_line() {
        assert_eq!(
            clean_reply("  Hello   there.\nWorld.  "),
            "Hello there. World."
        );
        assert_eq!(clean_reply("   "), "");
    }

    #[test]
    fn empty_generation_is_distinguished_from_a_reply() {
        let failure = reply_or_empty("  \n ").expect_err("empty generation");
        assert_eq!(failure.kind, ReplyFailureKind::GenerationFailed);

        let reply = reply_or_empty(" Sounds lovely. ").expect("reply text");
        assert_eq!(reply, "Sounds lovely.");
    }

    #[test]
    fn transcript_is_trimmed_and_bounded_before_prompting() {
        assert_eq!(clamp_transcript("  Hello.  "), "Hello.");
        assert_eq!(clamp_transcript("   "), "");

        let long = "word ".repeat(400);
        let clamped = clamp_transcript(&long);
        assert_eq!(clamped.chars().count(), MAX_TRANSCRIPT_CHARS);
        assert!(clamped.starts_with("word"));
    }

    #[test]
    fn missing_model_file_is_reported_as_missing_not_unloadable() {
        let missing = std::env::temp_dir().join("perlingual-definitely-no-such-reply-model.gguf");
        let failure = load_model(&missing).err().expect("load fails");
        assert_eq!(failure.kind, ReplyFailureKind::ModelMissing);
    }

    #[test]
    fn corrupt_model_file_is_reported_as_unloadable() {
        let dir = std::env::temp_dir().join(format!(
            "perlingual-corrupt-reply-model-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let corrupt = dir.join(MODEL_FILENAME);
        std::fs::write(&corrupt, b"this is not a gguf model").expect("corrupt model");

        let failure = load_model(&corrupt).err().expect("load fails");
        assert_eq!(failure.kind, ReplyFailureKind::ModelUnloadable);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Mock-transcript check: feed a prepared English transcript through the
    /// same prompt-and-generate path as a recognized turn and print the reply
    /// with its timings. Requires a real model file:
    ///   MOCK_TRANSCRIPT="..." PERLINGUAL_LLM_MODEL=<model> [--ignored]
    /// Set MOCK_EXPECT=<comma-list> to require reply substrings (case-insensitive).
    #[test]
    #[ignore = "requires MOCK_TRANSCRIPT, PERLINGUAL_LLM_MODEL and --ignored"]
    fn mock_transcript_replies_through_local_model() {
        let transcript = std::env::var("MOCK_TRANSCRIPT").expect("MOCK_TRANSCRIPT set");
        let model_path = PathBuf::from(std::env::var(MODEL_ENV_VAR).expect("model path set"));
        let loaded = load_model(&model_path).expect("local model loads");
        let transcript = clamp_transcript(&transcript);
        assert!(!transcript.is_empty(), "mock transcript must not be blank");

        // Generate twice: the first run includes cold context setup, the
        // second shows the steady-state cost once the model is warm.
        for run in 1..=2 {
            let generated = generate_reply(&loaded, &transcript).expect("mock reply generates");
            println!(
                "MOCK_REPLY run={} prompt_tokens={} generated_tokens={} first_token_ms={} decode_ms={}",
                run,
                generated.prompt_tokens,
                generated.generated_tokens,
                generated.first_token_ms,
                generated.decode_ms
            );
            println!("MOCK_REPLY_TEXT {}", generated.text);
            assert!(
                generated.generated_tokens >= 3,
                "reply should be more than a fragment: {:?}",
                generated.text
            );
            assert!(
                generated.generated_tokens <= MAX_NEW_TOKENS,
                "reply length clamp holds"
            );
            if run == 1 {
                if let Ok(expect) = std::env::var("MOCK_EXPECT") {
                    let lowered = generated.text.to_lowercase();
                    for needle in expect.split(',') {
                        let needle = needle.trim().to_lowercase();
                        assert!(
                            lowered.contains(&needle),
                            "expected {:?} inside {:?}",
                            needle,
                            generated.text
                        );
                    }
                }
            }
        }
    }
}
