//! Storing one finished session through the learning store.
//!
//! The practice screen hands over a finished session's record — its
//! transcript, assessment, and observations — only when the learner
//! ends the session. This command opens the local store and stores
//! the record as one unit: the store's transaction either keeps the
//! session row, every transcript turn, and every observation, or
//! none of them. A record whose session id is already stored is
//! reported as already-exists instead of being written again, so
//! retrying a save whose outcome was unclear cannot duplicate the
//! session or its observations.
//!
//! Failures are returned as structured kinds the UI can act on:
//! already-exists (the record is already on this machine),
//! storage-unavailable (the store could not be opened or written),
//! corrupt-or-unsupported (the existing data cannot be read by this
//! build), and invalid-record (the record does not satisfy the
//! store's shape checks).

use serde::Serialize;
use tauri::AppHandle;

use crate::observation_summaries::StoredObservationSummary;
use crate::storage::{LearningStore, StorageError, StoredSessionRecord};

/// Why storing a finished session did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreSessionFailureKind {
    /// A session with this id is already stored; nothing was rewritten.
    AlreadyExists,
    /// The learning store could not be opened or written.
    StorageUnavailable,
    /// The stored data is corrupt, unreadable, or from a newer schema.
    CorruptOrUnsupported,
    /// The record does not satisfy the shape the store requires.
    InvalidRecord,
}

/// A store-session failure with its kind and a human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreSessionFailure {
    pub kind: StoreSessionFailureKind,
    pub detail: String,
}

impl StoreSessionFailure {
    fn new(kind: StoreSessionFailureKind, detail: String) -> Self {
        Self { kind, detail }
    }

    fn already_exists(session_id: &str) -> Self {
        Self::new(
            StoreSessionFailureKind::AlreadyExists,
            format!("session {session_id} is already stored"),
        )
    }
}

/// Maps a store failure to the command's typed failure. A uniqueness
/// rejection on the sessions table means the id was stored by a
/// concurrent or earlier attempt, so it is already-exists rather
/// than an unavailable store.
fn map_storage_error(error: &StorageError, session_id: &str) -> StoreSessionFailure {
    match error {
        StorageError::UnsupportedVersion { .. } | StorageError::Corrupt(_) => {
            StoreSessionFailure::new(
                StoreSessionFailureKind::CorruptOrUnsupported,
                error.to_string(),
            )
        }
        StorageError::InvalidRecord(_) => StoreSessionFailure::new(
            StoreSessionFailureKind::InvalidRecord,
            error.to_string(),
        ),
        StorageError::Failed(detail)
            if detail.contains("UNIQUE constraint failed: sessions.session_id") =>
        {
            StoreSessionFailure::already_exists(session_id)
        }
        StorageError::Failed(_) => StoreSessionFailure::new(
            StoreSessionFailureKind::StorageUnavailable,
            error.to_string(),
        ),
    }
}

/// Stores one finished session record, or reports why it was not
/// stored. An id that is already present is left exactly as stored:
/// the existing rows are neither overwritten nor duplicated.
pub fn store_record(
    store: &mut LearningStore,
    record: &StoredSessionRecord,
) -> Result<(), StoreSessionFailure> {
    match store.session(&record.session_id) {
        Ok(Some(_)) => {
            return Err(StoreSessionFailure::already_exists(&record.session_id));
        }
        Ok(None) => {}
        Err(error) => return Err(map_storage_error(&error, &record.session_id)),
    }
    store
        .insert_session(record)
        .map_err(|error| map_storage_error(&error, &record.session_id))
}

/// Stores a finished session handed over when the learner ends the
/// session. Nothing is written for a session that never ends: this
/// command is the only entry point and the UI calls it solely from
/// the end-of-session flow.
#[tauri::command]
pub fn store_session(
    app: AppHandle,
    record: StoredSessionRecord,
) -> Result<(), StoreSessionFailure> {
    let path = crate::storage::app_db_path(&app).map_err(|detail| {
        StoreSessionFailure::new(StoreSessionFailureKind::StorageUnavailable, detail)
    })?;
    let mut store = LearningStore::open_at_path(&path)
        .map_err(|error| map_storage_error(&error, &record.session_id))?;
    store_record(&mut store, &record)
}

/// Why listing observations for lesson selection did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ListObservationsFailureKind {
    /// The learning store could not be opened or read.
    StorageUnavailable,
    /// The stored data is corrupt, unreadable, or from a newer schema.
    CorruptOrUnsupported,
}

/// A list-observations failure with its kind and a human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListObservationsFailure {
    pub kind: ListObservationsFailureKind,
    pub detail: String,
}

/// Maps a store failure to the list command's typed failure.
fn map_list_error(error: &StorageError) -> ListObservationsFailure {
    let kind = match error {
        StorageError::UnsupportedVersion { .. } | StorageError::Corrupt(_) => {
            ListObservationsFailureKind::CorruptOrUnsupported
        }
        _ => ListObservationsFailureKind::StorageUnavailable,
    };
    ListObservationsFailure {
        kind,
        detail: error.to_string(),
    }
}

/// Observation summaries usable for lesson selection from an open store.
pub fn load_selection_observations(
    store: &LearningStore,
) -> Result<Vec<StoredObservationSummary>, ListObservationsFailure> {
    store
        .observations_for_selection()
        .map_err(|error| map_list_error(&error))
}

/// Lists the stored observations lesson selection may use. The UI calls
/// this at app start and at each new session; a failure is returned as
/// a typed kind so the UI can propose the starter lesson without
/// claiming anything about the learner's history.
#[tauri::command]
pub fn list_observations_for_selection(
    app: AppHandle,
) -> Result<Vec<StoredObservationSummary>, ListObservationsFailure> {
    let path = crate::storage::app_db_path(&app).map_err(|detail| ListObservationsFailure {
        kind: ListObservationsFailureKind::StorageUnavailable,
        detail,
    })?;
    let store = LearningStore::open_at_path(&path).map_err(|error| map_list_error(&error))?;
    load_selection_observations(&store)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{
        DroppedTurn, ElementConclusion, FeedbackItem, ProfileObservation, SessionAssessment,
        StoredTranscriptTurn,
    };

    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("perlingual-session-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn cleanup(dir: &std::path::Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn trusted_turn(turn: i64) -> StoredTranscriptTurn {
        StoredTranscriptTurn {
            turn,
            prompt: "What is your name?".to_string(),
            learner: "My name is Linh.".to_string(),
            hint: None,
            disposition: "trusted".to_string(),
            drop_reason: None,
        }
    }

    fn observation(session_id: &str) -> ProfileObservation {
        ProfileObservation {
            source_session_id: session_id.to_string(),
            lesson_id: "introductions".to_string(),
            element_id: "name".to_string(),
            element_label: "Say your name".to_string(),
            outcome: "unaided".to_string(),
            source_turn: 1,
            quote: "My name is Linh".to_string(),
        }
    }

    fn sufficient_record(session_id: &str) -> StoredSessionRecord {
        StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at: "2026-12-17T09:30:00Z".to_string(),
            transcript: vec![trusted_turn(1)],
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
                    why: None,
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
                limits: vec![],
                dropped_turns: vec![],
            },
            observations: vec![observation(session_id)],
        }
    }

    #[test]
    fn duplicate_session_id_is_already_exists_and_leaves_original_intact() {
        let dir = scratch_dir("duplicate");
        let mut store = LearningStore::open(&dir).expect("open");
        let record = sufficient_record("session-a");
        store_record(&mut store, &record).expect("first store");

        let failure = store_record(&mut store, &record).expect_err("duplicate rejected");
        assert_eq!(failure.kind, StoreSessionFailureKind::AlreadyExists);

        // A different record under the same id is not overwritten either.
        let mut rival = sufficient_record("session-a");
        rival.transcript[0].learner = "I am someone else.".to_string();
        rival.observations[0].quote = "I am someone else".to_string();
        let failure = store_record(&mut store, &rival).expect_err("rival rejected");
        assert_eq!(failure.kind, StoreSessionFailureKind::AlreadyExists);

        let stored = store.session("session-a").expect("read").expect("present");
        assert_eq!(stored, record);
        assert_eq!(stored.observations.len(), 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn mid_write_failure_rolls_back_the_whole_record() {
        let dir = scratch_dir("rollback");
        let mut store = LearningStore::open(&dir).expect("open");
        // Two observations for one element violate the observations
        // primary key on the second insert — after the session row
        // and its turn were already written inside the transaction.
        let mut broken = sufficient_record("session-a");
        broken.observations.push(observation("session-a"));

        let failure = store_record(&mut store, &broken).expect_err("broken record rejected");
        assert_eq!(failure.kind, StoreSessionFailureKind::StorageUnavailable);
        assert!(
            store.session("session-a").expect("read").is_none(),
            "no partial session, turn, or observation survives a failed store"
        );

        // The same session id can still be stored cleanly afterwards.
        let good = sufficient_record("session-a");
        store_record(&mut store, &good).expect("retry after rollback stores");
        let stored = store.session("session-a").expect("read").expect("present");
        assert_eq!(stored, good);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn insufficient_evidence_session_stores_with_zero_observations() {
        let dir = scratch_dir("insufficient");
        let mut store = LearningStore::open(&dir).expect("open");
        let record = StoredSessionRecord {
            session_id: "session-a".to_string(),
            recorded_at: "2026-12-17T09:30:00Z".to_string(),
            transcript: vec![StoredTranscriptTurn {
                turn: 1,
                prompt: "What is your name?".to_string(),
                learner: "[inaudible]".to_string(),
                hint: None,
                disposition: "dropped".to_string(),
                drop_reason: Some("hallucination-marker".to_string()),
            }],
            assessment: SessionAssessment {
                lesson_id: "introductions".to_string(),
                situation: "Meeting a new classmate".to_string(),
                goal: "Introduce yourself".to_string(),
                sufficient: false,
                elements: vec![ElementConclusion {
                    id: "name".to_string(),
                    label: "Say your name".to_string(),
                    status: "insufficient-evidence".to_string(),
                    quote: None,
                    why: None,
                    next_step: None,
                }],
                feedback: vec![],
                next_steps: vec![],
                limits: vec!["No trustworthy turn remained.".to_string()],
                dropped_turns: vec![DroppedTurn {
                    turn: 1,
                    reason: "hallucination-marker".to_string(),
                }],
            },
            observations: vec![],
        };
        store_record(&mut store, &record).expect("store insufficient session");
        let stored = store.session("session-a").expect("read").expect("present");
        assert_eq!(stored, record);
        assert!(stored.observations.is_empty());
        assert!(!stored.assessment.sufficient);
        assert_eq!(stored.transcript.len(), 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn selection_observations_come_from_stored_sufficient_sessions() {
        let dir = scratch_dir("selection-load");
        let mut store = LearningStore::open(&dir).expect("open");
        assert!(load_selection_observations(&store)
            .expect("empty load")
            .is_empty());

        let mut older = sufficient_record("session-old");
        older.recorded_at = "2026-12-17T09:30:00Z".to_string();
        let mut newer = sufficient_record("session-new");
        newer.recorded_at = "2026-12-18T09:30:00Z".to_string();
        newer.assessment.situation = "Ordering at a cafe counter".to_string();
        store_record(&mut store, &older).expect("store older");
        store_record(&mut store, &newer).expect("store newer");

        let summaries = load_selection_observations(&store).expect("load");
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].source_session_id, "session-new");
        assert_eq!(summaries[0].source_situation, "Ordering at a cafe counter");
        assert_eq!(summaries[0].element_id, "name");
        assert_eq!(summaries[0].outcome, "unaided");
        assert_eq!(summaries[1].source_session_id, "session-old");

        assert_eq!(
            map_list_error(&StorageError::Corrupt("broken".to_string())).kind,
            ListObservationsFailureKind::CorruptOrUnsupported
        );
        assert_eq!(
            map_list_error(&StorageError::Failed("io".to_string())).kind,
            ListObservationsFailureKind::StorageUnavailable
        );
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn stored_observation_links_back_to_its_source_turn() {
        let dir = scratch_dir("linkage");
        let mut store = LearningStore::open(&dir).expect("open");
        let record = sufficient_record("session-a");
        store_record(&mut store, &record).expect("store");
        let stored = store.session("session-a").expect("read").expect("present");
        let observation = &stored.observations[0];
        assert_eq!(observation.source_session_id, stored.session_id);
        assert_eq!(observation.lesson_id, stored.assessment.lesson_id);
        let source = &stored.transcript[(observation.source_turn - 1) as usize];
        assert_eq!(source.disposition, "trusted");
        assert!(
            source.learner.contains(&observation.quote),
            "quote is present in the source turn transcript"
        );
        drop(store);
        cleanup(&dir);
    }
}
