//! Reopening stored sessions for the learner to read back.
//!
//! The practice screen offers a read-only history surface: a list of
//! finished sessions, newest first, and the full stored record of one
//! chosen session — its assessment, transcript turns with their
//! dispositions, observations, and next steps exactly as stored. This
//! module owns only those reads: it opens the local store, lists
//! identifying summaries, and returns one record whole. An empty
//! store lists as an empty result, never as an error; a session id
//! that is not stored is reported as not-found, and a store that
//! cannot be opened or read as a typed failure the UI can retry.

use serde::Serialize;
use tauri::AppHandle;

use crate::storage::{LearningStore, StorageError, StoredSessionRecord};

/// Identifying fields of one stored session, enough to recognize it
/// in the history list without reading its transcript.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredSessionSummary {
    pub session_id: String,
    pub recorded_at: String,
    pub lesson_id: String,
    pub situation: String,
    pub goal: String,
    pub sufficient: bool,
    pub turn_count: i64,
    pub dropped_turn_count: i64,
    pub observation_count: i64,
}

impl LearningStore {
    /// Summaries of every stored session, most recently recorded
    /// first. The order is total (recorded time, then session id), so
    /// repeated reads of unchanged data return the same sequence. An
    /// empty store yields an empty list.
    pub fn session_summaries(&self) -> Result<Vec<StoredSessionSummary>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT s.session_id, s.recorded_at, s.lesson_id, s.situation, s.goal, \
             s.sufficient, \
             (SELECT COUNT(*) FROM transcript_turns t WHERE t.session_id = s.session_id), \
             (SELECT COUNT(*) FROM transcript_turns t \
              WHERE t.session_id = s.session_id AND t.disposition = 'dropped'), \
             (SELECT COUNT(*) FROM observations o WHERE o.source_session_id = s.session_id) \
             FROM sessions s ORDER BY s.recorded_at DESC, s.session_id DESC",
        )?;
        let summaries = stmt
            .query_map([], |row| {
                Ok(StoredSessionSummary {
                    session_id: row.get(0)?,
                    recorded_at: row.get(1)?,
                    lesson_id: row.get(2)?,
                    situation: row.get(3)?,
                    goal: row.get(4)?,
                    sufficient: row.get::<_, i32>(5)? != 0,
                    turn_count: row.get(6)?,
                    dropped_turn_count: row.get(7)?,
                    observation_count: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(summaries)
    }
}

/// Why reading the stored history did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryFailureKind {
    /// The learning store could not be opened or read.
    StorageUnavailable,
    /// The stored data is corrupt, unreadable, or from a newer schema.
    CorruptOrUnsupported,
    /// No stored session has the requested id.
    NotFound,
}

/// A history-read failure with its kind and a human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryFailure {
    pub kind: HistoryFailureKind,
    pub detail: String,
}

/// Maps a store failure to the history command's typed failure. A
/// stored assessment that no longer parses is unreadable stored
/// data, so it shares the corrupt kind rather than unavailable.
fn map_history_error(error: &StorageError) -> HistoryFailure {
    let kind = match error {
        StorageError::UnsupportedVersion { .. }
        | StorageError::Corrupt(_)
        | StorageError::InvalidRecord(_) => HistoryFailureKind::CorruptOrUnsupported,
        StorageError::Failed(_) => HistoryFailureKind::StorageUnavailable,
    };
    HistoryFailure {
        kind,
        detail: error.to_string(),
    }
}

/// Session summaries for the history list from an open store.
pub fn load_session_summaries(
    store: &LearningStore,
) -> Result<Vec<StoredSessionSummary>, HistoryFailure> {
    store
        .session_summaries()
        .map_err(|error| map_history_error(&error))
}

/// The full stored record of one session, or a not-found failure when
/// no session with that id is stored.
pub fn load_session_detail(
    store: &LearningStore,
    session_id: &str,
) -> Result<StoredSessionRecord, HistoryFailure> {
    match store.session(session_id) {
        Ok(Some(record)) => Ok(record),
        Ok(None) => Err(HistoryFailure {
            kind: HistoryFailureKind::NotFound,
            detail: format!("session {session_id} is not stored"),
        }),
        Err(error) => Err(map_history_error(&error)),
    }
}

fn open_store(app: &AppHandle) -> Result<LearningStore, HistoryFailure> {
    let path = crate::storage::app_db_path(app).map_err(|detail| HistoryFailure {
        kind: HistoryFailureKind::StorageUnavailable,
        detail,
    })?;
    LearningStore::open_at_path(&path).map_err(|error| map_history_error(&error))
}

/// Lists stored sessions for the history surface, newest first. An
/// empty store returns an empty list so the UI can show its
/// no-history-yet state distinctly from an unreadable store.
#[tauri::command]
pub fn list_sessions(app: AppHandle) -> Result<Vec<StoredSessionSummary>, HistoryFailure> {
    let store = open_store(&app)?;
    load_session_summaries(&store)
}

/// Returns one stored session's full record as stored, for the
/// history detail view.
#[tauri::command]
pub fn get_session(
    app: AppHandle,
    session_id: String,
) -> Result<StoredSessionRecord, HistoryFailure> {
    let store = open_store(&app)?;
    load_session_detail(&store, &session_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{
        db_path_in, DroppedTurn, ElementConclusion, FeedbackItem, ProfileObservation,
        SessionAssessment, StoredTranscriptTurn,
    };

    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("perlingual-session-history-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn cleanup(dir: &std::path::Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn sufficient_record(session_id: &str) -> StoredSessionRecord {
        StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at: "2026-12-17T09:30:00Z".to_string(),
            transcript: vec![
                StoredTranscriptTurn {
                    turn: 1,
                    prompt: "What is your name?".to_string(),
                    learner: "My name is Linh.".to_string(),
                    hint: None,
                    disposition: "trusted".to_string(),
                    drop_reason: None,
                },
                StoredTranscriptTurn {
                    turn: 2,
                    prompt: "Where are you from?".to_string(),
                    learner: "[inaudible]".to_string(),
                    hint: Some("I am from ...".to_string()),
                    disposition: "dropped".to_string(),
                    drop_reason: Some("hallucination-marker".to_string()),
                },
            ],
            assessment: SessionAssessment {
                lesson_id: "introductions".to_string(),
                situation: "Meeting a new classmate".to_string(),
                goal: "Introduce yourself".to_string(),
                sufficient: true,
                elements: vec![ElementConclusion {
                    id: "name".to_string(),
                    label: "Say your name".to_string(),
                    status: "unaided".to_string(),
                    quote: Some("My name is Linh".to_string()),
                    why: Some("You said your name without a hint.".to_string()),
                    next_step: None,
                }],
                feedback: vec![FeedbackItem {
                    kind: "strength".to_string(),
                    element_id: Some("name".to_string()),
                    turn: 1,
                    quote: "My name is Linh".to_string(),
                    why: "You said your name without a hint.".to_string(),
                    next_step: "Try adding where you are from.".to_string(),
                }],
                next_steps: vec!["Try adding where you are from.".to_string()],
                limits: vec!["Turn 2 was dropped as evidence.".to_string()],
                dropped_turns: vec![DroppedTurn {
                    turn: 2,
                    reason: "hallucination-marker".to_string(),
                }],
            },
            observations: vec![ProfileObservation {
                source_session_id: session_id.to_string(),
                lesson_id: "introductions".to_string(),
                element_id: "name".to_string(),
                element_label: "Say your name".to_string(),
                outcome: "unaided".to_string(),
                source_turn: 1,
                quote: "My name is Linh".to_string(),
            }],
        }
    }

    fn insufficient_record(session_id: &str) -> StoredSessionRecord {
        let mut record = sufficient_record(session_id);
        record.transcript = vec![StoredTranscriptTurn {
            turn: 1,
            prompt: "What is your name?".to_string(),
            learner: "[inaudible]".to_string(),
            hint: None,
            disposition: "dropped".to_string(),
            drop_reason: Some("hallucination-marker".to_string()),
        }];
        record.assessment.sufficient = false;
        record.assessment.elements = vec![ElementConclusion {
            id: "name".to_string(),
            label: "Say your name".to_string(),
            status: "insufficient-evidence".to_string(),
            quote: None,
            why: None,
            next_step: None,
        }];
        record.assessment.feedback = vec![];
        record.assessment.next_steps = vec![];
        record.assessment.dropped_turns = vec![DroppedTurn {
            turn: 1,
            reason: "hallucination-marker".to_string(),
        }];
        record.observations = vec![];
        record
    }

    #[test]
    fn empty_store_lists_no_sessions_and_detail_is_not_found() {
        let dir = scratch_dir("empty");
        let store = LearningStore::open(&dir).expect("open");
        assert!(load_session_summaries(&store)
            .expect("empty list is not an error")
            .is_empty());
        let failure = load_session_detail(&store, "session-missing").expect_err("missing id");
        assert_eq!(failure.kind, HistoryFailureKind::NotFound);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn list_is_newest_first_and_detail_round_trips_the_stored_record() {
        let dir = scratch_dir("round-trip");
        let mut store = LearningStore::open(&dir).expect("open");
        let mut older = insufficient_record("session-old");
        older.recorded_at = "2026-12-17T09:30:00Z".to_string();
        let mut newer = sufficient_record("session-new");
        newer.recorded_at = "2026-12-18T09:30:00Z".to_string();
        newer.assessment.situation = "Ordering at a cafe counter".to_string();
        store.insert_session(&older).expect("store older");
        store.insert_session(&newer).expect("store newer");

        let summaries = load_session_summaries(&store).expect("list");
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].session_id, "session-new");
        assert_eq!(summaries[0].recorded_at, "2026-12-18T09:30:00Z");
        assert_eq!(summaries[0].lesson_id, "introductions");
        assert_eq!(summaries[0].situation, "Ordering at a cafe counter");
        assert_eq!(summaries[0].goal, "Introduce yourself");
        assert!(summaries[0].sufficient);
        assert_eq!(summaries[0].turn_count, 2);
        assert_eq!(summaries[0].dropped_turn_count, 1);
        assert_eq!(summaries[0].observation_count, 1);
        assert_eq!(summaries[1].session_id, "session-old");
        assert!(!summaries[1].sufficient);
        assert_eq!(summaries[1].turn_count, 1);
        assert_eq!(summaries[1].dropped_turn_count, 1);
        assert_eq!(summaries[1].observation_count, 0);

        let detail = load_session_detail(&store, "session-new").expect("detail");
        assert_eq!(detail, newer);
        assert_eq!(detail.transcript[0].disposition, "trusted");
        assert_eq!(detail.transcript[1].disposition, "dropped");
        assert_eq!(
            detail.transcript[1].drop_reason.as_deref(),
            Some("hallucination-marker")
        );
        assert_eq!(detail.observations.len(), 1);
        assert_eq!(detail.observations[0].source_turn, 1);
        assert_eq!(detail.observations[0].outcome, "unaided");

        let older_detail = load_session_detail(&store, "session-old").expect("older detail");
        assert_eq!(older_detail, older);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn corrupt_and_newer_schema_failures_map_to_the_typed_kind() {
        assert_eq!(
            map_history_error(&StorageError::Corrupt("broken".to_string())).kind,
            HistoryFailureKind::CorruptOrUnsupported
        );
        assert_eq!(
            map_history_error(&StorageError::UnsupportedVersion {
                found: 99,
                supported: 1,
            })
            .kind,
            HistoryFailureKind::CorruptOrUnsupported
        );
        assert_eq!(
            map_history_error(&StorageError::Failed("io".to_string())).kind,
            HistoryFailureKind::StorageUnavailable
        );

        // The same kinds come out of a real store open on a newer
        // schema file and on a corrupt file.
        let dir = scratch_dir("newer");
        {
            let store = LearningStore::open(&dir).expect("fresh open");
            drop(store);
            let conn = rusqlite::Connection::open(db_path_in(&dir)).expect("raw open");
            conn.pragma_update(None, "user_version", 99)
                .expect("stamp newer version");
        }
        let error = match LearningStore::open(&dir) {
            Err(error) => error,
            Ok(_) => panic!("expected newer schema to be rejected"),
        };
        assert_eq!(
            map_history_error(&error).kind,
            HistoryFailureKind::CorruptOrUnsupported
        );
        cleanup(&dir);

        let dir = scratch_dir("corrupt");
        std::fs::write(db_path_in(&dir), b"this is not a sqlite database file")
            .expect("write garbage");
        let error = match LearningStore::open(&dir) {
            Err(error) => error,
            Ok(_) => panic!("expected corrupt file to be rejected"),
        };
        assert_eq!(
            map_history_error(&error).kind,
            HistoryFailureKind::CorruptOrUnsupported
        );
        cleanup(&dir);
    }
}
