//! Stored observations summarized for lesson selection.
//!
//! Selecting the next lesson needs less than a whole session record:
//! which goal element was observed, how it went, and the source
//! session's lesson, situation, and finish time. This module reads
//! exactly those fields for every observation whose source session
//! exists and was sufficient, in a deterministic order: most recently
//! recorded first, then source session id descending, then element id
//! ascending. Observations from insufficient sessions never appear, so
//! a session that offered too little trustworthy evidence cannot steer
//! a suggestion.

use serde::Serialize;

use crate::storage::{LearningStore, StorageError};

/// One stored observation's fields that lesson selection needs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredObservationSummary {
    pub source_session_id: String,
    pub lesson_id: String,
    pub element_id: String,
    pub element_label: String,
    pub outcome: String,
    pub source_situation: String,
    pub recorded_at: String,
}

impl LearningStore {
    /// Summaries of every stored observation usable for lesson
    /// selection: observations whose source session exists and was
    /// sufficient, with a recognized outcome. Most recently recorded
    /// source sessions first; the order is total, so repeated reads of
    /// unchanged data return the same sequence.
    pub fn observations_for_selection(
        &self,
    ) -> Result<Vec<StoredObservationSummary>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT o.source_session_id, o.lesson_id, o.element_id, o.element_label, \
             o.outcome, s.situation, s.recorded_at \
             FROM observations o \
             JOIN sessions s ON s.session_id = o.source_session_id \
             WHERE s.sufficient = 1 AND o.outcome IN ('unaided', 'hinted', 'tried') \
             ORDER BY s.recorded_at DESC, o.source_session_id DESC, o.element_id ASC",
        )?;
        let summaries = stmt
            .query_map([], |row| {
                Ok(StoredObservationSummary {
                    source_session_id: row.get(0)?,
                    lesson_id: row.get(1)?,
                    element_id: row.get(2)?,
                    element_label: row.get(3)?,
                    outcome: row.get(4)?,
                    source_situation: row.get(5)?,
                    recorded_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(summaries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{
        ElementConclusion, FeedbackItem, ProfileObservation, SessionAssessment,
        StoredSessionRecord, StoredTranscriptTurn,
    };
    use std::path::PathBuf;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "perlingual-observation-summaries-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn cleanup(dir: &std::path::Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn summary_record(
        session_id: &str,
        recorded_at: &str,
        situation: &str,
        sufficient: bool,
    ) -> StoredSessionRecord {
        StoredSessionRecord {
            session_id: session_id.to_string(),
            recorded_at: recorded_at.to_string(),
            transcript: vec![StoredTranscriptTurn {
                turn: 1,
                prompt: "What is your name?".to_string(),
                learner: "My name is Linh.".to_string(),
                hint: None,
                disposition: "trusted".to_string(),
                drop_reason: None,
            }],
            assessment: SessionAssessment {
                lesson_id: "introductions".to_string(),
                situation: situation.to_string(),
                goal: "Introduce yourself".to_string(),
                sufficient,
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
                next_steps: vec![],
                limits: vec![],
                dropped_turns: vec![],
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

    #[test]
    fn selection_query_orders_by_recency_and_skips_insufficient_sources() {
        let dir = scratch_dir("selection-query");
        let mut store = LearningStore::open(&dir).expect("open");
        assert!(
            store
                .observations_for_selection()
                .expect("empty query")
                .is_empty(),
            "no stored observations means no summaries"
        );

        let older = summary_record("session-a", "2026-12-17T09:30:00Z", "Older situation", true);
        let tie_m = summary_record("session-m", "2026-12-18T09:30:00Z", "Tie situation M", true);
        let mut tie_z =
            summary_record("session-z", "2026-12-18T09:30:00Z", "Tie situation Z", true);
        tie_z.observations.push(ProfileObservation {
            source_session_id: "session-z".to_string(),
            lesson_id: "introductions".to_string(),
            element_id: "reason".to_string(),
            element_label: "Give a reason".to_string(),
            outcome: "tried".to_string(),
            source_turn: 1,
            quote: "My name is Linh".to_string(),
        });
        // The newest session, but insufficient: its observation must not
        // be offered for selection.
        let insufficient = summary_record(
            "session-x",
            "2026-12-19T09:30:00Z",
            "Newest situation",
            false,
        );

        for record in [&older, &tie_m, &tie_z, &insufficient] {
            store.insert_session(record).expect("insert");
        }

        let summaries = store.observations_for_selection().expect("selection query");
        let order: Vec<(&str, &str)> = summaries
            .iter()
            .map(|summary| {
                (
                    summary.source_session_id.as_str(),
                    summary.element_id.as_str(),
                )
            })
            .collect();
        assert_eq!(
            order,
            vec![
                ("session-z", "name"),
                ("session-z", "reason"),
                ("session-m", "name"),
                ("session-a", "name"),
            ],
            "recorded_at descending, source session descending, element ascending"
        );
        assert_eq!(summaries[0].source_situation, "Tie situation Z");
        assert_eq!(summaries[0].lesson_id, "introductions");
        assert_eq!(summaries[0].recorded_at, "2026-12-18T09:30:00Z");
        assert_eq!(summaries[1].outcome, "tried");
        assert_eq!(summaries[1].element_label, "Give a reason");
        assert_eq!(
            store.observations_for_selection().expect("repeat query"),
            summaries,
            "repeated reads of unchanged data return the same sequence"
        );
        drop(store);
        cleanup(&dir);
    }
}
