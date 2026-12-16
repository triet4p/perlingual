//! Local follow-up questions for one recognized English transcript.
//!
//! The UI hands this stage the selected lesson, the successful exchanges
//! so far in this session, and the learner's latest transcript; the next
//! question is generated on this machine with a locally installed
//! instruction model and only its text is returned. The question uses a
//! detail the learner just said and gives a chance to practice the
//! lesson goal. No network service is ever consulted: without a usable
//! local model this stage reports how to restore one instead of
//! substituting a question from elsewhere.
//!
//! The model is resolved on every attempt (never cached as a failure), so
//! placing or replacing the model file and trying again works without
//! restarting. A successfully loaded model is kept in memory and reused for
//! later turns. Each question gets a fresh context; the conversation
//! reaches the model only through the lesson and turns supplied here.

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
use serde::{Deserialize, Serialize};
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

/// Recent exchanges forwarded to the model, and characters per earlier
/// utterance (the latest turn gets the full transcript allowance).
const MAX_HISTORY_TURNS: usize = 4;
const MAX_HISTORY_CHARS: usize = 200;

/// Characters per lesson field forwarded to the model.
const MAX_LESSON_CHARS: usize = 300;

/// Instruction framing every follow-up: one short, speakable English
/// question tied to the learner's latest detail and the lesson goal.
const SYSTEM_PROMPT: &str = "You are a friendly English conversation partner guiding a learner who is practicing spoken English aloud for one specific lesson goal. Reply in English only, in one or two short, simple sentences (under 40 words in total). Ask exactly one follow-up question that uses a specific detail the learner just said and gives the learner a chance to practice the lesson goal. You may probe for more detail or offer a short hint, but never ask the learner to repeat a sentence word for word. Do not add explanations, lists, or translations, and do not repeat a question you already asked.";

/// Why a follow-up question could not be produced. Every kind maps to a
/// distinct learner-facing recovery step in the UI; in particular a
/// missing or unloadable model never masquerades as a generated question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyFailureKind {
    /// No model file exists at any searched location (or at the override).
    ModelMissing,
    /// A model file exists but the engine cannot load it.
    ModelUnloadable,
    /// No usable transcript was supplied, so the model was never called.
    EmptyTranscript,
    /// The engine itself failed, or produced no question text.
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

/// The lesson driving this practice session, as selected before speaking.
/// Every field belongs to the same lesson; switching lessons swaps them
/// together, so a prompt built from these fields can never mix lessons.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonContext {
    pub situation: String,
    pub opening_line: String,
    pub goal: String,
}

/// One completed exchange: what the learner said and the follow-up
/// question it drew. Only successful exchanges are recorded by the UI, so
/// an empty or failed turn never appears here as evidence.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationTurn {
    pub learner: String,
    pub question: String,
}

/// Follow-up question for the learner's latest turn, shown as-is.
#[derive(Debug, Clone, Serialize)]
pub struct FollowUp {
    pub text: String,
}

/// One generation run, with the timings a diagnostic stage needs to tell
/// prompt processing and token decoding apart. The timing fields are measured
/// here and consumed by the mock-model check (and later diagnostic logging);
/// the IPC result itself carries only the text for now.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GeneratedFollowUp {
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
    transcript.trim().chars().take(MAX_TRANSCRIPT_CHARS).collect()
}

/// Trim a lesson/history field and bound its length for the prompt.
fn clamp_text(text: &str, max_chars: usize) -> String {
    text.trim().chars().take(max_chars).collect()
}

/// Collapse generated text to one spoken line. Returns an empty string when
/// the model produced nothing but whitespace.
pub fn clean_question(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Build the question text for one generation run, distinguishing a usable
/// question from an empty one.
pub fn follow_up_or_empty(raw: &str) -> Result<String, ReplyFailure> {
    let text = clean_question(raw);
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
            &format!("could not initialize the local follow-up engine: {}", error),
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

/// Build the user prompt for the next follow-up: the selected lesson, the
/// recent successful exchanges, and the learner's latest words. An empty
/// latest transcript is refused here — the model is never called for a
/// turn with nothing to follow up on — and history entries with a blank
/// side are dropped, so a failed turn can never enter the prompt as
/// evidence. Only the most recent exchanges travel.
fn build_user_prompt(
    lesson: &LessonContext,
    history: &[ConversationTurn],
    transcript: &str,
) -> Result<String, ReplyFailure> {
    let latest = clamp_transcript(transcript);
    if latest.is_empty() {
        return Err(ReplyFailure::new(
            ReplyFailureKind::EmptyTranscript,
            "no transcript was supplied to follow up on",
        ));
    }
    let situation = clamp_text(&lesson.situation, MAX_LESSON_CHARS);
    let opening_line = clamp_text(&lesson.opening_line, MAX_LESSON_CHARS);
    let goal = clamp_text(&lesson.goal, MAX_LESSON_CHARS);
    if situation.is_empty() || opening_line.is_empty() || goal.is_empty() {
        return Err(generation_failed(
            "the lesson context is incomplete".to_string(),
        ));
    }
    let usable: Vec<(String, String)> = history
        .iter()
        .filter_map(|turn| {
            let learner = clamp_text(&turn.learner, MAX_HISTORY_CHARS);
            let question = clamp_text(&turn.question, MAX_HISTORY_CHARS);
            if learner.is_empty() || question.is_empty() {
                None
            } else {
                Some((learner, question))
            }
        })
        .collect();
    let recent = &usable[usable.len().saturating_sub(MAX_HISTORY_TURNS)..];

    let mut prompt = format!(
        "Practice lesson\nSituation: {}\nPractice goal: {}\nOpening question already asked to the learner: \"{}\"",
        situation, goal, opening_line
    );
    if recent.is_empty() {
        prompt.push_str("\n\nThe learner has not answered yet. This is their first answer.");
    } else {
        prompt.push_str("\n\nConversation so far (oldest first):");
        for (learner, question) in recent {
            prompt.push_str(&format!("\nLearner: {}\nYou asked: {}", learner, question));
        }
    }
    prompt.push_str(&format!(
        "\n\nThe learner just said: \"{}\"\nAsk your next follow-up question now.",
        latest
    ));
    Ok(prompt)
}

/// Render the short system+user prompt through the model's own chat
/// template, falling back to the generic ChatML template when the model file
/// carries none.
fn build_prompt(
    model: &LlamaModel,
    lesson: &LessonContext,
    history: &[ConversationTurn],
    transcript: &str,
) -> Result<String, ReplyFailure> {
    let user = build_user_prompt(lesson, history, transcript)?;
    let template = match model.chat_template(None) {
        Ok(template) => template,
        Err(_) => LlamaChatTemplate::new("chatml")
            .map_err(|error| generation_failed(format!("no usable chat template: {}", error)))?,
    };
    let messages: Vec<LlamaChatMessage> = [
        LlamaChatMessage::new("system".to_string(), SYSTEM_PROMPT.to_string()),
        LlamaChatMessage::new("user".to_string(), user),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .map_err(|error| generation_failed(format!("could not build the prompt: {}", error)))?;
    model
        .apply_chat_template(&template, &messages, true)
        .map_err(|error| generation_failed(format!("could not build the prompt: {}", error)))
}

/// Generate one follow-up question for a clamped, non-empty transcript.
/// Runs entirely on the calling (blocking) thread; the loaded model is
/// reused across turns.
fn generate_follow_up(
    loaded: &LoadedModel,
    lesson: &LessonContext,
    history: &[ConversationTurn],
    transcript: &str,
) -> Result<GeneratedFollowUp, ReplyFailure> {
    let model = &loaded.model;
    let prompt = build_prompt(model, lesson, history, transcript)?;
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

    let text = follow_up_or_empty(&String::from_utf8_lossy(&output))?;
    Ok(GeneratedFollowUp {
        text,
        prompt_tokens: prompt_tokens.len(),
        generated_tokens,
        first_token_ms: first_token_ms.unwrap_or(0),
        decode_ms: started.elapsed().as_millis() as u64,
    })
}

/// Ask for the next follow-up question on the learner's latest transcript,
/// guided by the selected lesson and the exchanges so far. The transcript
/// and history stay with the UI; this stage only returns the question text.
/// A blank latest transcript is refused before the model is touched.
#[tauri::command]
pub async fn ask_follow_up(
    app: AppHandle,
    state: State<'_, ReplyState>,
    lesson: LessonContext,
    history: Vec<ConversationTurn>,
    transcript: String,
) -> Result<FollowUp, ReplyFailure> {
    // Refuse an empty turn before resolving or loading any model: nothing
    // was said, so there is nothing to follow up on and no evidence to add.
    build_user_prompt(&lesson, &history, &transcript)?;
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
        let generated = generate_follow_up(loaded, &lesson, &history, &transcript)?;
        Ok(FollowUp {
            text: generated.text,
        })
    })
    .await
    .map_err(|error| {
        generation_failed(format!("follow-up generation was interrupted: {}", error))
    })?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_question_collapses_whitespace_to_one_spoken_line() {
        assert_eq!(
            clean_question("  Hello   there.\nWorld.  "),
            "Hello there. World."
        );
        assert_eq!(clean_question("   "), "");
    }

    #[test]
    fn empty_generation_is_distinguished_from_a_question() {
        let failure = follow_up_or_empty("  \n ").expect_err("empty generation");
        assert_eq!(failure.kind, ReplyFailureKind::GenerationFailed);

        let reply = follow_up_or_empty(" Sounds lovely. ").expect("reply text");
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

    fn lesson(situation: &str, opening_line: &str, goal: &str) -> LessonContext {
        LessonContext {
            situation: situation.to_string(),
            opening_line: opening_line.to_string(),
            goal: goal.to_string(),
        }
    }

    fn turn(learner: &str, question: &str) -> ConversationTurn {
        ConversationTurn {
            learner: learner.to_string(),
            question: question.to_string(),
        }
    }

    #[test]
    fn prompt_carries_the_selected_lesson_and_the_latest_detail() {
        let club = lesson(
            "You meet Alex at a weekend club.",
            "Hi, I'm Alex. What do you like to do in your free time?",
            "Introduce your name, one activity you like, and a short reason.",
        );
        let prompt = build_user_prompt(
            &club,
            &[],
            "My name is Mai and I love painting landscapes on Sundays.",
        )
        .expect("prompt builds");
        assert!(prompt.contains("weekend club"), "situation travels: {prompt}");
        assert!(
            prompt.contains("Introduce your name"),
            "goal travels: {prompt}"
        );
        assert!(
            prompt.contains("What do you like to do in your free time?"),
            "opening line travels: {prompt}"
        );
        assert!(
            prompt.contains("painting landscapes on Sundays"),
            "latest detail travels: {prompt}"
        );
        assert!(
            prompt.contains("first answer"),
            "no earlier exchange is claimed: {prompt}"
        );
    }

    #[test]
    fn a_switched_lesson_replaces_the_whole_prompt_context() {
        let cafe = lesson(
            "You order at a cafe counter.",
            "Hi! What can I get for you today?",
            "Order a specific drink or food and give a short reason.",
        );
        let prompt = build_user_prompt(&cafe, &[], "I would like a cappuccino, please.")
            .expect("prompt builds");
        assert!(prompt.contains("cappuccino"), "latest detail: {prompt}");
        assert!(prompt.contains("today?"), "cafe opening: {prompt}");
        assert!(
            !prompt.contains("free time") && !prompt.contains("Alex"),
            "no trace of another lesson's opening: {prompt}"
        );
    }

    #[test]
    fn different_latest_details_produce_different_prompts() {
        let club = lesson(
            "You meet Alex at a weekend club.",
            "Hi, I'm Alex. What do you like to do in your free time?",
            "Introduce your name, one activity you like, and a short reason.",
        );
        let painting =
            build_user_prompt(&club, &[], "I love painting landscapes on Sundays.")
                .expect("prompt builds");
        let football = build_user_prompt(&club, &[], "I play football every Saturday.")
            .expect("prompt builds");
        assert_ne!(painting, football);
        assert!(painting.contains("painting landscapes"));
        assert!(!painting.contains("football every Saturday"));
        assert!(football.contains("football every Saturday"));
        assert!(!football.contains("painting landscapes"));
    }

    #[test]
    fn prompt_keeps_recent_successful_exchanges_and_drops_blank_ones() {
        let club = lesson(
            "You meet Alex at a weekend club.",
            "Hi, I'm Alex. What do you like to do in your free time?",
            "Introduce your name, one activity you like, and a short reason.",
        );
        let history = vec![
            turn("I love painting landscapes.", "Why do you love painting?"),
            turn("", "A question with no learner words."),
            turn("I paint on Sundays.", ""),
            turn("   ", "   "),
        ];
        let prompt = build_user_prompt(&club, &history, "Sundays are quiet in my village.")
            .expect("prompt builds");
        assert!(
            prompt.contains("I love painting landscapes."),
            "valid exchange travels: {prompt}"
        );
        assert!(
            prompt.contains("Why do you love painting?"),
            "valid question travels: {prompt}"
        );
        assert!(
            !prompt.contains("A question with no learner words"),
            "blank learner side drops the exchange: {prompt}"
        );
        assert!(
            !prompt.contains("I paint on Sundays."),
            "blank question side drops the exchange: {prompt}"
        );
    }

    #[test]
    fn prompt_keeps_only_the_most_recent_exchanges() {
        let club = lesson(
            "You meet Alex at a weekend club.",
            "Hi, I'm Alex. What do you like to do in your free time?",
            "Introduce your name, one activity you like, and a short reason.",
        );
        let history: Vec<ConversationTurn> = (0..6)
            .map(|index| {
                turn(
                    &format!("Detail number {}.", index),
                    &format!("Question number {}?", index),
                )
            })
            .collect();
        let prompt =
            build_user_prompt(&club, &history, "My latest detail.").expect("prompt builds");
        assert!(
            !prompt.contains("Detail number 0."),
            "oldest exchange is left behind: {prompt}"
        );
        assert!(
            prompt.contains("Detail number 5."),
            "newest exchange travels: {prompt}"
        );
    }

    #[test]
    fn an_empty_latest_transcript_is_refused_before_generation() {
        let club = lesson(
            "You meet Alex at a weekend club.",
            "Hi, I'm Alex. What do you like to do in your free time?",
            "Introduce your name, one activity you like, and a short reason.",
        );
        for blank in ["", "   ", "\n\t"] {
            let failure = build_user_prompt(&club, &[], blank).expect_err("blank turn refused");
            assert_eq!(failure.kind, ReplyFailureKind::EmptyTranscript);
        }
    }

    #[test]
    fn an_incomplete_lesson_is_refused_before_generation() {
        let blank_goal = lesson("A situation.", "An opening?", "  ");
        let failure = build_user_prompt(&blank_goal, &[], "I love painting.")
            .expect_err("blank goal refused");
        assert_eq!(failure.kind, ReplyFailureKind::GenerationFailed);
    }

    /// Mock follow-up check: feed a prepared lesson and learner detail
    /// through the same prompt-and-generate path as a recognized turn and
    /// print the question with its timings. Requires a real model file:
    ///   MOCK_SITUATION=... MOCK_OPENING=... MOCK_GOAL=... \
    ///   MOCK_TRANSCRIPT="..." PERLINGUAL_LLM_MODEL=<model> [--ignored]
    /// Set MOCK_EXPECT=<comma-list> to require question substrings
    /// (case-insensitive). Set MOCK_TRANSCRIPT2 plus MOCK_EXPECT2 to run a
    /// second detail on the same lesson and require a different question.
    #[test]
    #[ignore = "requires mock lesson/transcript env vars, PERLINGUAL_LLM_MODEL and --ignored"]
    fn mock_follow_up_uses_lesson_and_latest_detail() {
        let lesson = lesson(
            &std::env::var("MOCK_SITUATION").expect("MOCK_SITUATION set"),
            &std::env::var("MOCK_OPENING").expect("MOCK_OPENING set"),
            &std::env::var("MOCK_GOAL").expect("MOCK_GOAL set"),
        );
        let transcript = std::env::var("MOCK_TRANSCRIPT").expect("MOCK_TRANSCRIPT set");
        let model_path = PathBuf::from(std::env::var(MODEL_ENV_VAR).expect("model path set"));
        let loaded = load_model(&model_path).expect("local model loads");
        assert!(
            !clamp_transcript(&transcript).is_empty(),
            "mock transcript must not be blank"
        );

        // Generate twice: the first run includes cold context setup, the
        // second shows the steady-state cost once the model is warm.
        let mut first_question = String::new();
        for run in 1..=2 {
            let generated = generate_follow_up(&loaded, &lesson, &[], &transcript)
                .expect("mock follow-up generates");
            println!(
                "MOCK_FOLLOWUP run={} prompt_tokens={} generated_tokens={} first_token_ms={} decode_ms={}",
                run,
                generated.prompt_tokens,
                generated.generated_tokens,
                generated.first_token_ms,
                generated.decode_ms
            );
            println!("MOCK_FOLLOWUP_TEXT {}", generated.text);
            assert!(
                generated.generated_tokens >= 3,
                "follow-up should be more than a fragment: {:?}",
                generated.text
            );
            assert!(
                generated.generated_tokens <= MAX_NEW_TOKENS,
                "reply length clamp holds"
            );
            if run == 1 {
                first_question = generated.text.clone();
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

        if let Ok(second) = std::env::var("MOCK_TRANSCRIPT2") {
            let generated = generate_follow_up(&loaded, &lesson, &[], &second)
                .expect("second mock follow-up generates");
            println!("MOCK_FOLLOWUP2_TEXT {}", generated.text);
            assert_ne!(
                generated.text.to_lowercase(),
                first_question.to_lowercase(),
                "a different learner detail must not repeat the same canned question"
            );
            if let Ok(expect) = std::env::var("MOCK_EXPECT2") {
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
