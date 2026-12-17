//! Deleting stored learning data on the learner's request.
//!
//! Two operations, both through the history surface while practice is
//! idle: remove one stored session, or remove every stored session.
//! Each runs as one transaction and relies on the foreign-key cascades
//! from the sessions table, so a session's transcript turns and the
//! observations drawn from them disappear in the same commit as the
//! session row itself — no observation can outlive its source, and no
//! other session's rows are touched. Deleting a session that is not
//! stored is a typed not-found failure, never a silent success;
//! wiping an already-empty store is a successful no-op that removes
//! zero sessions.
//!
//! After the commit, the write-ahead log is checkpointed with
//! truncation so a WAL sidecar file does not keep the deleted rows
//! readable in application data. The store normally runs in SQLite's
//! default rollback-journal mode and produces no WAL sidecar; the
//! checkpoint is then a no-op, and it truncates the sidecar whenever
//! the database is in WAL mode. Checkpointing runs after the commit
//! and is best-effort: it cannot undo a committed deletion, so its
//! failure is never reported as if nothing was deleted, and closing
//! the last connection checkpoints any WAL file as well. Deleted
//! pages still go to the database freelist and their old bytes may
//! remain in the file until reused, so this is removal from the
//! application's data, not a forensic erasure guarantee.

use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::AppHandle;

use crate::storage::{LearningStore, StorageError};

fn checkpoint_wal_truncate(connection: &Connection) {
    let _: Result<(i32, i32, i32), rusqlite::Error> = connection.query_row(
        "PRAGMA wal_checkpoint(TRUNCATE)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    );
}

impl LearningStore {
    /// Delete one session in a single transaction. Its transcript
    /// turns and observations are removed with it by the foreign-key
    /// cascades, so nothing sourced from the deleted session remains.
    /// Returns whether a session with that id was stored.
    pub fn delete_session(&mut self, session_id: &str) -> Result<bool, StorageError> {
        let tx = self.connection.transaction()?;
        let deleted = tx.execute(
            "DELETE FROM sessions WHERE session_id = ?1",
            params![session_id],
        )?;
        tx.commit()?;
        if deleted > 0 {
            checkpoint_wal_truncate(&self.connection);
        }
        Ok(deleted > 0)
    }

    /// Delete every stored session in a single transaction, cascading
    /// to all transcript turns and observations. Returns how many
    /// sessions were removed; an empty store removes zero and is a
    /// successful no-op.
    pub fn wipe_all_sessions(&mut self) -> Result<usize, StorageError> {
        let tx = self.connection.transaction()?;
        let removed = tx.execute("DELETE FROM sessions", [])?;
        tx.commit()?;
        checkpoint_wal_truncate(&self.connection);
        Ok(removed)
    }
}

/// Why deleting stored learning data did not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeleteFailureKind {
    /// The learning store could not be opened or written.
    StorageUnavailable,
    /// The stored data is corrupt, unreadable, or from a newer schema.
    CorruptOrUnsupported,
    /// No stored session has the requested id.
    NotFound,
}

/// A delete failure with its kind and a human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeleteFailure {
    pub kind: DeleteFailureKind,
    pub detail: String,
}

/// Maps a store failure to the delete command's typed failure,
/// mirroring the other store commands.
fn map_delete_error(error: &StorageError) -> DeleteFailure {
    let kind = match error {
        StorageError::UnsupportedVersion { .. }
        | StorageError::Corrupt(_)
        | StorageError::InvalidRecord(_) => DeleteFailureKind::CorruptOrUnsupported,
        StorageError::Failed(_) => DeleteFailureKind::StorageUnavailable,
    };
    DeleteFailure {
        kind,
        detail: error.to_string(),
    }
}

/// Deletes one stored session from an open store, or reports the
/// typed failure: not-found when no session has that id.
pub fn delete_stored_session(
    store: &mut LearningStore,
    session_id: &str,
) -> Result<(), DeleteFailure> {
    match store.delete_session(session_id) {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteFailure {
            kind: DeleteFailureKind::NotFound,
            detail: format!("session {session_id} is not stored"),
        }),
        Err(error) => Err(map_delete_error(&error)),
    }
}

/// Deletes every stored session from an open store and returns how
/// many sessions were removed.
pub fn wipe_stored_learning_data(
    store: &mut LearningStore,
) -> Result<usize, DeleteFailure> {
    store.wipe_all_sessions().map_err(|error| map_delete_error(&error))
}

fn open_store(app: &AppHandle) -> Result<LearningStore, DeleteFailure> {
    let path = crate::storage::app_db_path(app).map_err(|detail| DeleteFailure {
        kind: DeleteFailureKind::StorageUnavailable,
        detail,
    })?;
    LearningStore::open_at_path(&path).map_err(|error| map_delete_error(&error))
}

/// Deletes one stored session together with its transcript turns and
/// observations. A session id that is not stored is a typed
/// not-found failure so the UI can refresh instead of claiming a
/// deletion that did not happen.
#[tauri::command]
pub fn delete_session(
    app: AppHandle,
    session_id: String,
) -> Result<(), DeleteFailure> {
    let mut store = open_store(&app)?;
    delete_stored_session(&mut store, &session_id)
}

/// Deletes every stored session together with their transcript turns
/// and observations, and returns how many sessions were removed.
/// Wiping an empty store succeeds and removes zero sessions.
#[tauri::command]
pub fn wipe_all_learning_data(app: AppHandle) -> Result<usize, DeleteFailure> {
    let mut store = open_store(&app)?;
    wipe_stored_learning_data(&mut store)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observation_summaries::StoredObservationSummary;
    use crate::storage::{
        db_path_in, DroppedTurn, ElementConclusion, FeedbackItem, ProfileObservation,
        SessionAssessment, StoredSessionRecord, StoredTranscriptTurn,
    };

    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("perlingual-session-deletion-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn cleanup(dir: &std::path::Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn record(session_id: &str, recorded_at: &str, name: &str) -> StoredSessionRecord {
        let quote = format!("My name is {name}");
        StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at: recorded_at.to_string(),
            transcript: vec![
                StoredTranscriptTurn {
                    turn: 1,
                    prompt: "What is your name?".to_string(),
                    learner: format!("{quote}."),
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
                    quote: Some(quote.clone()),
                    why: Some("You said your name without a hint.".to_string()),
                    next_step: None,
                }],
                feedback: vec![FeedbackItem {
                    kind: "strength".to_string(),
                    element_id: Some("name".to_string()),
                    turn: 1,
                    quote: quote.clone(),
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
                quote,
            }],
        }
    }

    fn summary_for(stored: &StoredSessionRecord) -> StoredObservationSummary {
        let observation = &stored.observations[0];
        StoredObservationSummary {
            source_session_id: stored.session_id.clone(),
            lesson_id: observation.lesson_id.clone(),
            element_id: observation.element_id.clone(),
            element_label: observation.element_label.clone(),
            outcome: observation.outcome.clone(),
            source_situation: stored.assessment.situation.clone(),
            recorded_at: stored.recorded_at.clone(),
        }
    }

    fn row_count(store: &LearningStore, table: &str) -> i64 {
        store
            .connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0))
            .expect("count rows")
    }

    #[test]
    fn deleting_one_of_two_sessions_removes_only_its_rows_everywhere() {
        let dir = scratch_dir("one-of-two");
        let first = record("session-a", "2026-12-17T09:30:00Z", "Linh");
        let second = record("session-b", "2026-12-17T10:30:00Z", "An");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        store.insert_session(&first).expect("insert first");
        store.insert_session(&second).expect("insert second");
        assert_eq!(
            store.observations_for_selection().expect("selection before"),
            vec![summary_for(&second), summary_for(&first)],
            "both sessions feed selection before the delete"
        );

        delete_stored_session(&mut store, "session-a").expect("delete first");

        assert!(store.session("session-a").expect("read deleted").is_none());
        assert_eq!(
            store.session("session-b").expect("read survivor").expect("present"),
            second,
            "the other session reads back exactly as stored"
        );
        assert_eq!(
            store.observations_for_selection().expect("selection after"),
            vec![summary_for(&second)],
            "only the survivor's observation can still steer selection"
        );
        assert_eq!(row_count(&store, "sessions"), 1);
        assert_eq!(row_count(&store, "transcript_turns"), 2);
        assert_eq!(row_count(&store, "observations"), 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn deleting_a_missing_session_is_typed_not_found() {
        let dir = scratch_dir("not-found");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        let failure = delete_stored_session(&mut store, "session-missing")
            .expect_err("missing session must not report success");
        assert_eq!(failure.kind, DeleteFailureKind::NotFound);

        store
            .insert_session(&record("session-a", "2026-12-17T09:30:00Z", "Linh"))
            .expect("insert");
        delete_stored_session(&mut store, "session-a").expect("first delete");
        let failure = delete_stored_session(&mut store, "session-a")
            .expect_err("second delete must not report success");
        assert_eq!(failure.kind, DeleteFailureKind::NotFound);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn wipe_all_empties_every_surface_and_empty_wipe_is_a_noop_success() {
        let dir = scratch_dir("wipe");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        store
            .insert_session(&record("session-a", "2026-12-17T09:30:00Z", "Linh"))
            .expect("insert first");
        store
            .insert_session(&record("session-b", "2026-12-17T10:30:00Z", "An"))
            .expect("insert second");

        assert_eq!(wipe_stored_learning_data(&mut store).expect("wipe"), 2);

        assert!(store.session("session-a").expect("read").is_none());
        assert!(store.session("session-b").expect("read").is_none());
        assert!(
            store
                .observations_for_selection()
                .expect("selection after wipe")
                .is_empty(),
            "no observation survives a wipe to steer selection"
        );
        assert_eq!(row_count(&store, "sessions"), 0);
        assert_eq!(row_count(&store, "transcript_turns"), 0);
        assert_eq!(row_count(&store, "observations"), 0);

        assert_eq!(
            wipe_stored_learning_data(&mut store).expect("wipe of empty store"),
            0,
            "wiping an empty store succeeds and removes nothing"
        );
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn deletions_persist_across_reopen() {
        let dir = scratch_dir("reopen");
        let second = record("session-b", "2026-12-17T10:30:00Z", "An");
        {
            let mut store = LearningStore::open(&dir).expect("fresh open");
            store
                .insert_session(&record("session-a", "2026-12-17T09:30:00Z", "Linh"))
                .expect("insert first");
            store.insert_session(&second).expect("insert second");
            delete_stored_session(&mut store, "session-a").expect("delete first");
        }
        {
            let mut store = LearningStore::open(&dir).expect("reopen");
            assert!(store.session("session-a").expect("read deleted").is_none());
            assert_eq!(
                store.session("session-b").expect("read survivor").expect("present"),
                second
            );
            assert_eq!(
                store.observations_for_selection().expect("selection"),
                vec![summary_for(&second)]
            );
            assert_eq!(wipe_stored_learning_data(&mut store).expect("wipe"), 1);
        }
        let store = LearningStore::open(&dir).expect("reopen after wipe");
        assert!(store.session("session-b").expect("read wiped").is_none());
        assert!(
            store
                .observations_for_selection()
                .expect("selection after wipe")
                .is_empty()
        );
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn delete_checkpoints_a_wal_sidecar_with_content_down_to_empty() {
        let dir = scratch_dir("wal");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        let mode: String = store
            .connection
            .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
            .expect("switch scratch store to WAL");
        assert_eq!(mode.to_lowercase(), "wal");
        store
            .insert_session(&record("session-a", "2026-12-17T09:30:00Z", "Linh"))
            .expect("insert");

        let wal_path = {
            let mut path = db_path_in(&dir);
            path.set_extension("db-wal");
            path
        };
        let wal_before = std::fs::metadata(&wal_path)
            .expect("WAL sidecar exists while the store is open")
            .len();
        assert!(wal_before > 0, "committed rows sit in a non-empty WAL");

        delete_stored_session(&mut store, "session-a").expect("delete");

        let wal_after = std::fs::metadata(&wal_path)
            .expect("WAL sidecar still exists while the store is open")
            .len();
        assert_eq!(wal_after, 0, "delete checkpoint truncates the WAL");
        assert_eq!(row_count(&store, "sessions"), 0);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn corrupt_and_unavailable_failures_map_to_the_typed_kinds() {
        assert_eq!(
            map_delete_error(&StorageError::Corrupt("broken".to_string())).kind,
            DeleteFailureKind::CorruptOrUnsupported
        );
        assert_eq!(
            map_delete_error(&StorageError::UnsupportedVersion {
                found: 99,
                supported: 1,
            })
            .kind,
            DeleteFailureKind::CorruptOrUnsupported
        );
        assert_eq!(
            map_delete_error(&StorageError::Failed("io".to_string())).kind,
            DeleteFailureKind::StorageUnavailable
        );

        let dir = scratch_dir("corrupt");
        std::fs::write(db_path_in(&dir), b"this is not a sqlite database file")
            .expect("write garbage");
        let error = match LearningStore::open(&dir) {
            Err(error) => error,
            Ok(_) => panic!("expected corrupt file to be rejected"),
        };
        assert_eq!(
            map_delete_error(&error).kind,
            DeleteFailureKind::CorruptOrUnsupported
        );
        cleanup(&dir);
    }
}
