/**
 * Proposing the next lesson from the learning store, at the two moments
 * a session starts: when the app opens and when the learner begins a
 * new session after ending (and saving) the previous one. Each moment
 * reloads the stored observations, so a suggestion made right after a
 * just-saved session reflects stored data rather than a launch-time
 * snapshot.
 *
 * The selection itself is pure (see lesson-selection.ts). This module
 * owns only the store read and its failure handling: a failed read —
 * store unavailable, corrupt, or from a newer schema — surfaces here as
 * a load error, and the proposal falls back to the starter lesson with
 * a reason that says the stored data could not be read. It never
 * invents history to explain the fallback, and it never blocks the
 * learner from practicing.
 */
import { useCallback, useEffect, useRef, useState, type Dispatch, type SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import { defaultLesson, type ProposedLesson } from "./lesson.ts";
import {
  shouldApplyLoadedSuggestion,
  suggestedLessonForLoad,
  type StoredObservationSummary,
} from "./lesson-selection.ts";

/** Loads the stored observation summaries usable for lesson selection. */
async function loadSuggestedLesson(): Promise<ProposedLesson> {
  try {
    const observations = await invoke<StoredObservationSummary[]>(
      "list_observations_for_selection",
    );
    return suggestedLessonForLoad({
      kind: "loaded",
      observations: Array.isArray(observations) ? observations : [],
    });
  } catch {
    return suggestedLessonForLoad({ kind: "load-error" });
  }
}

/**
 * The lesson proposed for the session about to start. Reloads from the
 * store once on mount and whenever `refreshSuggestion` is called (the
 * new-session flow), then hands the proposal back through
 * `setSelectedLessonId` so the picker shows it selected. Until the
 * first load lands the starter lesson is proposed.
 *
 * A resolving load is applied only while it is still the latest load,
 * the learner has not manually chosen a lesson since it started
 * (`noteManualSelect`, wired to the picker), and practice has not
 * started since (`notePracticeStarted`, wired to the first capture).
 * Each refresh resets both flags and starts a new generation, so a
 * late load can never override a manual swap or change the lesson of
 * a session already under way.
 */
export function useLessonSuggestion(
  setSelectedLessonId: Dispatch<SetStateAction<string>>,
) {
  const [suggestedLesson, setSuggestedLesson] =
    useState<ProposedLesson>(defaultLesson);
  const generationRef = useRef(0);
  const manualChoiceRef = useRef(false);
  const practiceStartedRef = useRef(false);

  const noteManualSelect = useCallback(
    (id: string) => {
      manualChoiceRef.current = true;
      setSelectedLessonId(id);
    },
    [setSelectedLessonId],
  );

  const notePracticeStarted = useCallback(() => {
    practiceStartedRef.current = true;
  }, []);

  const refreshSuggestion = useCallback(async () => {
    generationRef.current += 1;
    const loadGeneration = generationRef.current;
    manualChoiceRef.current = false;
    practiceStartedRef.current = false;
    const proposed = await loadSuggestedLesson();
    if (
      !shouldApplyLoadedSuggestion({
        loadGeneration,
        currentGeneration: generationRef.current,
        manualChoice: manualChoiceRef.current,
        practiceStarted: practiceStartedRef.current,
      })
    ) {
      return;
    }
    setSuggestedLesson(proposed);
    setSelectedLessonId(proposed.id);
  }, [setSelectedLessonId]);

  /**
   * Reloads the proposal after stored learning data was deleted,
   * without the reset `refreshSuggestion` performs for a new
   * session. The generation still advances, so a load already in
   * flight cannot land afterwards; but a manual lesson choice and
   * the practice lock are kept, so the fresh proposal is selected
   * only before the first turn and only when the learner has not
   * chosen a lesson since — exactly the window in which a stale
   * suggestion could otherwise keep citing deleted data. A started
   * session's lesson never changes, and a manual choice stands.
   */
  const refreshSuggestionAfterDeletion = useCallback(async () => {
    generationRef.current += 1;
    const loadGeneration = generationRef.current;
    const proposed = await loadSuggestedLesson();
    if (loadGeneration !== generationRef.current) {
      return;
    }
    setSuggestedLesson(proposed);
    if (
      shouldApplyLoadedSuggestion({
        loadGeneration,
        currentGeneration: generationRef.current,
        manualChoice: manualChoiceRef.current,
        practiceStarted: practiceStartedRef.current,
      })
    ) {
      setSelectedLessonId(proposed.id);
    }
  }, [setSelectedLessonId]);

  useEffect(() => {
    void refreshSuggestion();
  }, [refreshSuggestion]);

  return {
    suggestedLesson,
    refreshSuggestion,
    refreshSuggestionAfterDeletion,
    noteManualSelect,
    notePracticeStarted,
  };
}
