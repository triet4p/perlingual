//! Local learning-store lifecycle on SQLite.
//!
//! Finished sessions, their assessed transcript turns, and the profile
//! observations drawn from them live in one database file under the
//! application's local data directory. This module owns finding that
//! file, creating it when absent, and bringing its schema up to the
//! version this build understands. It knows nothing about when a
//! session ends or which lesson comes next: callers hand over a
//! finished record and read records back.
//!
//! Opening is conservative about existing files: a database from a
//! newer schema is rejected with its bytes untouched, and an unreadable
//! file is reported as corrupt instead of being replaced by a fresh
//! empty store. Schema steps run one transaction at a time under
//! `PRAGMA user_version`. Deleting a session cascades to its turns and
//! observations, so no observation outlives its source session.

use std::fmt;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// Schema version this build reads and writes.
pub const SCHEMA_VERSION: i32 = 1;

const DB_FILENAME: &str = "learning.db";
const DB_DIR_NAME: &str = "data";

/// One goal element's conclusion inside a finished session's assessment.
// The record types below are the store's caller-facing contract, built by
// storing callers and deserialization rather than by today's one command.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ElementConclusion {
    pub id: String,
    pub label: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_step: Option<String>,
}

/// One feedback item of a finished session's assessment.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FeedbackItem {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub turn: i64,
    pub quote: String,
    pub why: String,
    pub next_step: String,
}

/// One dropped turn named by a session assessment.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DroppedTurn {
    pub turn: i64,
    pub reason: String,
}

/// The full assessment payload of a finished session, stored verbatim as
/// JSON so every conclusion, feedback item, and limit round-trips exactly.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionAssessment {
    pub lesson_id: String,
    pub situation: String,
    pub goal: String,
    pub sufficient: bool,
    pub elements: Vec<ElementConclusion>,
    pub feedback: Vec<FeedbackItem>,
    pub next_steps: Vec<String>,
    pub limits: Vec<String>,
    pub dropped_turns: Vec<DroppedTurn>,
}

/// One transcript turn as assessed. `hint` exists only when wording was
/// supplied before the turn; `drop_reason` exactly when it was dropped.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StoredTranscriptTurn {
    pub turn: i64,
    pub prompt: String,
    pub learner: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    pub disposition: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_reason: Option<String>,
}

/// One goal element observed once in one session, linked to its source turn.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProfileObservation {
    pub source_session_id: String,
    pub lesson_id: String,
    pub element_id: String,
    pub element_label: String,
    pub outcome: String,
    pub source_turn: i64,
    pub quote: String,
}

/// A finished session in storable form: identity, transcript, assessment,
/// and the observations drawn from it.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StoredSessionRecord {
    pub session_id: String,
    pub recorded_at: String,
    pub transcript: Vec<StoredTranscriptTurn>,
    pub assessment: SessionAssessment,
    pub observations: Vec<ProfileObservation>,
}

/// Ways opening or using the learning store can fail. Existing files are
/// never modified on the unsupported-version or corrupt paths.
#[derive(Debug)]
pub enum StorageError {
    /// The database file is from a newer schema than this build supports.
    UnsupportedVersion { found: i32, supported: i32 },
    /// The file is not a readable database at the expected schema version.
    Corrupt(String),
    /// A record does not satisfy the shape the schema and relations need.
    InvalidRecord(String),
    /// An underlying filesystem or SQLite failure.
    Failed(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::UnsupportedVersion { found, supported } => {
                write!(f, "learning database schema version {found} is newer than the supported version {supported}")
            }
            StorageError::Corrupt(detail) => write!(f, "learning database is corrupt or unreadable: {detail}"),
            StorageError::InvalidRecord(detail) => write!(f, "record cannot be stored: {detail}"),
            StorageError::Failed(detail) => write!(f, "learning store failure: {detail}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        StorageError::Failed(error.to_string())
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        StorageError::InvalidRecord(error.to_string())
    }
}

const MIGRATION_V1_SQL: &str = "
CREATE TABLE IF NOT EXISTS sessions (
    session_id TEXT PRIMARY KEY,
    lesson_id TEXT NOT NULL,
    recorded_at TEXT NOT NULL,
    situation TEXT NOT NULL,
    goal TEXT NOT NULL,
    sufficient INTEGER NOT NULL CHECK (sufficient IN (0, 1)),
    assessment_json TEXT NOT NULL,
    storage_version INTEGER NOT NULL CHECK (storage_version >= 1)
);
CREATE TABLE IF NOT EXISTS transcript_turns (
    session_id TEXT NOT NULL
        REFERENCES sessions(session_id) ON DELETE CASCADE,
    turn INTEGER NOT NULL CHECK (turn >= 1),
    prompt TEXT NOT NULL,
    learner TEXT NOT NULL,
    hint TEXT,
    disposition TEXT NOT NULL CHECK (disposition IN ('trusted', 'dropped')),
    drop_reason TEXT,
    PRIMARY KEY (session_id, turn),
    CONSTRAINT transcript_turns_drop_reason_shape CHECK (
        (disposition = 'dropped' AND drop_reason IS NOT NULL)
        OR (disposition = 'trusted' AND drop_reason IS NULL)
    )
);
CREATE TABLE IF NOT EXISTS observations (
    source_session_id TEXT NOT NULL,
    lesson_id TEXT NOT NULL,
    element_id TEXT NOT NULL,
    element_label TEXT NOT NULL,
    outcome TEXT NOT NULL
        CHECK (outcome IN ('unaided', 'hinted', 'tried')),
    source_turn INTEGER NOT NULL CHECK (source_turn >= 1),
    quote TEXT NOT NULL,
    PRIMARY KEY (source_session_id, element_id),
    CONSTRAINT observations_source_session_fk
        FOREIGN KEY (source_session_id)
        REFERENCES sessions(session_id) ON DELETE CASCADE,
    CONSTRAINT observations_source_turn_fk
        FOREIGN KEY (source_session_id, source_turn)
        REFERENCES transcript_turns(session_id, turn) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_sessions_recorded_at
    ON sessions(recorded_at);
CREATE INDEX IF NOT EXISTS idx_sessions_lesson_id
    ON sessions(lesson_id);
CREATE INDEX IF NOT EXISTS idx_observations_source_turn
    ON observations(source_session_id, source_turn);
CREATE INDEX IF NOT EXISTS idx_observations_lesson_outcome
    ON observations(lesson_id, outcome);
CREATE INDEX IF NOT EXISTS idx_observations_element_outcome
    ON observations(element_id, outcome);
";

/// Schema steps keyed by the version they bring the database to. Future
/// versions append a step here; the runner applies them in order, one
/// transaction each.
const MIGRATIONS: &[(i32, &str)] = &[(1, MIGRATION_V1_SQL)];

const SCHEMA_TABLES: [&str; 3] = ["sessions", "transcript_turns", "observations"];

/// The learning database inside the given base directory.
pub fn db_path_in(base_dir: &Path) -> PathBuf {
    base_dir.join(DB_FILENAME)
}

/// The learning database path under the application's local data
/// directory, separate from the diagnostic log folder.
pub(crate) fn app_db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "could not resolve the application data folder".to_string())?;
    Ok(dir.join(DB_DIR_NAME).join(DB_FILENAME))
}

/// An open learning store with foreign keys enforced.
#[allow(dead_code)]
pub struct LearningStore {
    pub(crate) connection: Connection,
    path: PathBuf,
}

#[allow(dead_code)]
impl LearningStore {
    /// Open (initializing when absent) the store inside `base_dir`.
    /// The directory is created when missing; an existing file is never
    /// recreated to work around an error.
    pub fn open(base_dir: &Path) -> Result<Self, StorageError> {
        Self::open_at_path(&db_path_in(base_dir))
    }

    /// Open (initializing when absent) the store at an exact file path.
    pub fn open_at_path(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| StorageError::Failed(format!("create data folder: {e}")))?;
            }
        }
        let mut flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE;
        if !path.exists() {
            flags |= rusqlite::OpenFlags::SQLITE_OPEN_CREATE;
        }
        let mut connection = Connection::open_with_flags(path, flags)
            .map_err(|e| StorageError::Failed(format!("open database: {e}")))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        check_integrity(&connection)?;
        let version: i32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| StorageError::Corrupt(format!("read schema version: {e}")))?;
        if version < 0 {
            return Err(StorageError::Corrupt(format!(
                "invalid schema version {version}"
            )));
        }
        if version > SCHEMA_VERSION {
            return Err(StorageError::UnsupportedVersion {
                found: version,
                supported: SCHEMA_VERSION,
            });
        }
        if version < SCHEMA_VERSION {
            run_migrations(&mut connection, version)?;
        } else {
            validate_schema(&connection)?;
        }
        Ok(LearningStore {
            connection,
            path: path.to_path_buf(),
        })
    }

    /// Path of the database file backing this store.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Schema version of the open database.
    pub fn schema_version(&self) -> Result<i32, StorageError> {
        Ok(self
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    /// Store one finished session, turns, and observations atomically:
    /// either the whole record is present afterwards or none of it is.
    pub fn insert_session(&mut self, record: &StoredSessionRecord) -> Result<(), StorageError> {
        validate_record(record)?;
        let assessment = &record.assessment;
        let assessment_json = serde_json::to_string(assessment)?;
        let tx = self.connection.transaction()?;
        tx.execute(
            "INSERT INTO sessions \
             (session_id, lesson_id, recorded_at, situation, goal, sufficient, \
              assessment_json, storage_version) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.session_id,
                assessment.lesson_id,
                record.recorded_at,
                assessment.situation,
                assessment.goal,
                i32::from(assessment.sufficient),
                assessment_json,
                SCHEMA_VERSION,
            ],
        )?;
        for turn in &record.transcript {
            tx.execute(
                "INSERT INTO transcript_turns \
                 (session_id, turn, prompt, learner, hint, disposition, drop_reason) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    record.session_id,
                    turn.turn,
                    turn.prompt,
                    turn.learner,
                    turn.hint,
                    turn.disposition,
                    turn.drop_reason,
                ],
            )?;
        }
        for observation in &record.observations {
            tx.execute(
                "INSERT INTO observations \
                 (source_session_id, lesson_id, element_id, element_label, outcome, \
                  source_turn, quote) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    observation.source_session_id,
                    observation.lesson_id,
                    observation.element_id,
                    observation.element_label,
                    observation.outcome,
                    observation.source_turn,
                    observation.quote,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Read back one stored session with its transcript and observations,
    /// or `None` when no such session is stored.
    pub fn session(&self, session_id: &str) -> Result<Option<StoredSessionRecord>, StorageError> {
        let header = self
            .connection
            .query_row(
                "SELECT recorded_at, assessment_json FROM sessions WHERE session_id = ?1",
                params![session_id],
                |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                },
            )
            .optional()?;
        let Some((recorded_at, assessment_json)) = header else {
            return Ok(None);
        };
        let assessment: SessionAssessment = serde_json::from_str(&assessment_json)?;
        let mut stmt = self.connection.prepare(
            "SELECT turn, prompt, learner, hint, disposition, drop_reason \
             FROM transcript_turns WHERE session_id = ?1 ORDER BY turn",
        )?;
        let transcript = stmt
            .query_map(params![session_id], |row| {
                Ok(StoredTranscriptTurn {
                    turn: row.get(0)?,
                    prompt: row.get(1)?,
                    learner: row.get(2)?,
                    hint: row.get(3)?,
                    disposition: row.get(4)?,
                    drop_reason: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);
        let mut stmt = self.connection.prepare(
            "SELECT source_session_id, lesson_id, element_id, element_label, outcome, \
             source_turn, quote FROM observations \
             WHERE source_session_id = ?1 ORDER BY source_turn, element_id",
        )?;
        let observations = stmt
            .query_map(params![session_id], |row| {
                Ok(ProfileObservation {
                    source_session_id: row.get(0)?,
                    lesson_id: row.get(1)?,
                    element_id: row.get(2)?,
                    element_label: row.get(3)?,
                    outcome: row.get(4)?,
                    source_turn: row.get(5)?,
                    quote: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at,
            transcript,
            assessment,
            observations,
        }))
    }

    /// Delete one session. Its transcript turns and observations are
    /// removed with it by the foreign-key cascades, so nothing sourced
    /// from the deleted session remains. Returns whether a session with
    /// that id was stored.
    pub fn delete_session(&mut self, session_id: &str) -> Result<bool, StorageError> {
        let deleted = self.connection.execute(
            "DELETE FROM sessions WHERE session_id = ?1",
            params![session_id],
        )?;
        Ok(deleted > 0)
    }
}

fn check_integrity(connection: &Connection) -> Result<(), StorageError> {
    let mut stmt = connection
        .prepare("PRAGMA integrity_check")
        .map_err(|e| StorageError::Corrupt(format!("integrity check: {e}")))?;
    let mut rows = stmt
        .query([])
        .map_err(|e| StorageError::Corrupt(format!("integrity check: {e}")))?;
    let mut checked = false;
    while let Some(row) = rows
        .next()
        .map_err(|e| StorageError::Corrupt(format!("integrity check: {e}")))?
    {
        checked = true;
        let verdict: String = row
            .get(0)
            .map_err(|e| StorageError::Corrupt(format!("integrity check: {e}")))?;
        if verdict != "ok" {
            return Err(StorageError::Corrupt(format!("integrity check: {verdict}")));
        }
    }
    if !checked {
        return Err(StorageError::Corrupt(
            "integrity check returned no verdict".to_string(),
        ));
    }
    Ok(())
}

fn validate_schema(connection: &Connection) -> Result<(), StorageError> {
    let mut stmt = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name IN (?1, ?2, ?3)")
        .map_err(|e| StorageError::Corrupt(format!("read schema tables: {e}")))?;
    let found = stmt
        .query_map(params![SCHEMA_TABLES[0], SCHEMA_TABLES[1], SCHEMA_TABLES[2]], |row| {
            row.get::<_, String>(0)
        })
        .map_err(|e| StorageError::Corrupt(format!("read schema tables: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| StorageError::Corrupt(format!("read schema tables: {e}")))?;
    if found.len() != SCHEMA_TABLES.len() {
        return Err(StorageError::Corrupt(format!(
            "schema version {SCHEMA_VERSION} database is missing tables: found {found:?}"
        )));
    }
    Ok(())
}

/// Apply every migration step between `from` and the supported version,
/// one transaction per step. Returns the resulting version.
fn run_migrations(connection: &mut Connection, from: i32) -> Result<i32, StorageError> {
    let mut version = from;
    while version < SCHEMA_VERSION {
        let target = version + 1;
        let sql = MIGRATIONS
            .iter()
            .find(|(step, _)| *step == target)
            .map(|(_, sql)| *sql)
            .ok_or_else(|| {
                StorageError::Corrupt(format!("no migration step to version {target}"))
            })?;
        let tx = connection
            .transaction()
            .map_err(|e| StorageError::Failed(format!("begin migration to version {target}: {e}")))?;
        tx.execute_batch(sql)
            .map_err(|e| StorageError::Failed(format!("migrate to version {target}: {e}")))?;
        tx.pragma_update(None, "user_version", target)
            .map_err(|e| StorageError::Failed(format!("stamp version {target}: {e}")))?;
        tx.commit()
            .map_err(|e| StorageError::Failed(format!("commit migration to version {target}: {e}")))?;
        version = target;
    }
    validate_schema(connection)?;
    Ok(version)
}

/// Shape checks the relational schema relies on: contiguous turn
/// numbering, a drop reason exactly when a turn was dropped, and every
/// observation pointing at a trusted turn of its own session whose
/// learner transcript contains the quote. Violations refuse the record
/// before anything is written.
#[allow(dead_code)]
fn validate_record(record: &StoredSessionRecord) -> Result<(), StorageError> {
    let invalid = |detail: String| StorageError::InvalidRecord(detail);
    if record.session_id.is_empty() {
        return Err(invalid("session id is empty".to_string()));
    }
    if record.recorded_at.is_empty() {
        return Err(invalid("recorded_at is empty".to_string()));
    }
    for (index, turn) in record.transcript.iter().enumerate() {
        let expected = index as i64 + 1;
        if turn.turn != expected {
            return Err(invalid(format!("transcript turn {} breaks contiguous numbering at position {expected}", turn.turn)));
        }
        match turn.disposition.as_str() {
            "trusted" if turn.drop_reason.is_none() => {}
            "dropped" if turn.drop_reason.is_some() => {}
            other => {
                return Err(invalid(format!("turn {} has disposition {other:?} with drop_reason {:?}", turn.turn, turn.drop_reason)))
            }
        }
    }
    for observation in &record.observations {
        if observation.source_session_id != record.session_id {
            return Err(invalid(format!("observation for element {:?} names source session {:?}, not {:?}", observation.element_id, observation.source_session_id, record.session_id)));
        }
        if observation.lesson_id != record.assessment.lesson_id {
            return Err(invalid(format!("observation for element {:?} names lesson {:?}, not {:?}", observation.element_id, observation.lesson_id, record.assessment.lesson_id)));
        }
        let source = record
            .transcript
            .iter()
            .find(|turn| turn.turn == observation.source_turn);
        let Some(source) = source else {
            return Err(invalid(format!("observation for element {:?} rests on missing turn {}", observation.element_id, observation.source_turn)));
        };
        if source.disposition != "trusted" {
            return Err(invalid(format!("observation for element {:?} rests on dropped turn {}", observation.element_id, observation.source_turn)));
        }
        if !source.learner.contains(&observation.quote) {
            return Err(invalid(format!("observation for element {:?} quote is not in turn {} transcript", observation.element_id, observation.source_turn)));
        }
    }
    Ok(())
}

/// Schema version of the learning store, initializing it when absent.
/// Proves the storage wiring is part of the running application without
/// exposing any learning data itself.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStatus {
    pub schema_version: i32,
}

#[tauri::command]
pub fn storage_status(app: AppHandle) -> Result<StorageStatus, String> {
    let path = app_db_path(&app)?;
    let store = LearningStore::open_at_path(&path).map_err(|e| e.to_string())?;
    let schema_version = store
        .schema_version()
        .map_err(|e| e.to_string())?;
    Ok(StorageStatus { schema_version })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("perlingual-storage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn cleanup(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn row_count(store: &LearningStore, table: &str) -> i64 {
        store
            .connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0))
            .expect("count rows")
    }

    fn control_record(session_id: &str) -> StoredSessionRecord {
        StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at: "2026-12-17T09:30:00Z".to_string(),
            transcript: vec![
                StoredTranscriptTurn { turn: 1, prompt: "What is your name?".to_string(),
                    learner: "My name is Linh.".to_string(), hint: None,
                    disposition: "trusted".to_string(), drop_reason: None },
                StoredTranscriptTurn { turn: 2, prompt: "How old are you?".to_string(),
                    learner: "[inaudible]".to_string(), hint: Some("I am ... years old.".to_string()),
                    disposition: "dropped".to_string(), drop_reason: Some("hallucination-marker".to_string()) },
            ],
            assessment: SessionAssessment {
                lesson_id: "introductions".to_string(),
                situation: "Meeting a new classmate".to_string(),
                goal: "Introduce yourself".to_string(),
                sufficient: true,
                elements: vec![ElementConclusion { id: "name".to_string(), label: "Say your name".to_string(),
                    status: "unaided".to_string(), quote: Some("My name is Linh".to_string()),
                    why: Some("You said your name without a hint.".to_string()), next_step: None }],
                feedback: vec![FeedbackItem { kind: "strength".to_string(), element_id: Some("name".to_string()),
                    turn: 1, quote: "My name is Linh".to_string(),
                    why: "You said your name without a hint.".to_string(),
                    next_step: "Try adding where you are from.".to_string() }],
                next_steps: vec!["Try adding where you are from.".to_string()],
                limits: vec!["Turn 2 was dropped.".to_string()],
                dropped_turns: vec![DroppedTurn { turn: 2, reason: "hallucination-marker".to_string() }],
            },
            observations: vec![ProfileObservation { source_session_id: session_id.to_string(),
                lesson_id: "introductions".to_string(), element_id: "name".to_string(),
                element_label: "Say your name".to_string(), outcome: "unaided".to_string(),
                source_turn: 1, quote: "My name is Linh".to_string() }],
        }
    }

    #[test]
    fn fresh_init_creates_schema_at_version_one() {
        let dir = scratch_dir("fresh");
        let store = LearningStore::open(&dir).expect("fresh open");
        assert_eq!(store.schema_version().expect("version"), 1);
        assert!(store.path().is_file());
        for table in SCHEMA_TABLES {
            let present: i64 = store
                .connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    params![table],
                    |row| row.get(0),
                )
                .expect("table lookup");
            assert_eq!(present, 1, "table {table} exists");
        }
        let foreign_keys: i32 = store
            .connection
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("foreign_keys pragma");
        assert_eq!(foreign_keys, 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn reopen_reads_back_session_with_relations_intact() {
        let dir = scratch_dir("readback");
        let record = control_record("session-a");
        {
            let mut store = LearningStore::open(&dir).expect("fresh open");
            store.insert_session(&record).expect("insert");
        }
        let store = LearningStore::open(&dir).expect("reopen");
        let read_back = store.session("session-a").expect("read").expect("present");
        assert_eq!(read_back, record);
        assert_eq!(row_count(&store, "transcript_turns"), 2);
        assert_eq!(row_count(&store, "observations"), 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn reopen_is_idempotent_and_preserves_rows() {
        let dir = scratch_dir("idempotent");
        let record = control_record("session-a");
        {
            let mut store = LearningStore::open(&dir).expect("fresh open");
            store.insert_session(&record).expect("insert");
        }
        for _ in 0..2 {
            let store = LearningStore::open(&dir).expect("reopen");
            assert_eq!(store.schema_version().expect("version"), SCHEMA_VERSION);
            assert_eq!(row_count(&store, "sessions"), 1);
            assert_eq!(row_count(&store, "transcript_turns"), 2);
            assert_eq!(row_count(&store, "observations"), 1);
            assert_eq!(
                store.session("session-a").expect("read").expect("present"),
                record
            );
        }
        cleanup(&dir);
    }

    #[test]
    fn duplicate_insert_is_rejected_without_partial_writes() {
        let dir = scratch_dir("duplicate");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        let record = control_record("session-a");
        store.insert_session(&record).expect("first insert");
        assert!(store.insert_session(&record).is_err());
        assert_eq!(row_count(&store, "sessions"), 1);
        assert_eq!(row_count(&store, "transcript_turns"), 2);
        assert_eq!(row_count(&store, "observations"), 1);
        drop(store);
        cleanup(&dir);
    }

    #[test]
    fn newer_schema_version_is_rejected_and_file_preserved() {
        let dir = scratch_dir("newer");
        let path = db_path_in(&dir);
        {
            let store = LearningStore::open(&dir).expect("fresh open");
            drop(store);
        }
        {
            let conn = Connection::open(&path).expect("raw open");
            conn.pragma_update(None, "user_version", 99)
                .expect("stamp newer version");
        }
        let before = std::fs::read(&path).expect("read bytes");
        match LearningStore::open(&dir) {
            Err(StorageError::UnsupportedVersion { found, supported }) => {
                assert_eq!(found, 99);
                assert_eq!(supported, SCHEMA_VERSION);
            }
            Err(other) => panic!("expected unsupported version, got {other:?}"),
            Ok(_) => panic!("expected unsupported version, got Ok"),
        }
        let after = std::fs::read(&path).expect("read bytes after");
        assert_eq!(before, after);
        cleanup(&dir);
    }

    #[test]
    fn corrupt_file_is_rejected_and_preserved() {
        let dir = scratch_dir("corrupt");
        let path = db_path_in(&dir);
        let garbage = b"this is not a sqlite database file";
        std::fs::write(&path, garbage).expect("write garbage");
        match LearningStore::open(&dir) {
            Err(StorageError::Corrupt(_)) => {}
            Err(other) => panic!("expected corrupt error, got {other:?}"),
            Ok(_) => panic!("expected corrupt error, got Ok"),
        }
        assert_eq!(std::fs::read(&path).expect("read back"), garbage);
        cleanup(&dir);
    }

    #[test]
    fn deleting_session_cascades_to_turns_and_observations() {
        let dir = scratch_dir("delete");
        let mut store = LearningStore::open(&dir).expect("fresh open");
        let first = control_record("session-a");
        let second = control_record("session-b");
        store.insert_session(&first).expect("insert first");
        store.insert_session(&second).expect("insert second");

        assert!(store.delete_session("session-a").expect("delete"));
        assert!(!store.delete_session("session-a").expect("delete again"));

        assert!(store.session("session-a").expect("read").is_none());
        let survivor = store.session("session-b").expect("read").expect("present");
        assert_eq!(survivor, second);
        assert_eq!(row_count(&store, "sessions"), 1);
        assert_eq!(row_count(&store, "transcript_turns"), 2);
        assert_eq!(row_count(&store, "observations"), 1);
        drop(store);
        cleanup(&dir);
    }
}
