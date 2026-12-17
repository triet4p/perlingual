/**
 * Choosing the next lesson proposal from stored profile observations.
 *
 * Pure and deterministic: the caller supplies the observations (loaded
 * from the local store) and this module decides which catalog lesson is
 * proposed and why. No clock, no randomness, no storage access here, so
 * the same observations always yield the same proposal.
 *
 * Rule, in order:
 * 1. Only observations with a recognized outcome ("unaided", "hinted",
 *    "tried") can steer the choice; any other outcome is skipped.
 * 2. Observations are considered most-needed first: "tried" (the learner
 *    had an opportunity and spoke, but the element is not there yet),
 *    then "hinted" (produced with supplied wording), then "unaided"
 *    (produced without supplied wording). Within one outcome, the most
 *    recent observation wins (`recordedAt` descending, then source
 *    session id descending); remaining ties break by element id
 *    ascending, so the order is total.
 * 3. An observation steers the choice only when a catalog lesson other
 *    than the source lesson assesses the same goal element and its
 *    situation differs from the source situation. The first such lesson
 *    in catalog order is proposed, with all of its catalog fields
 *    (situation, opening line, goal) unchanged and only the reason
 *    replaced by text built from the actual observation: its source
 *    situation, element label, and outcome.
 * 4. When no observation can steer (none stored, none recognized, or no
 *    other catalog lesson practices the observed element in a different
 *    situation), the starter lesson is proposed with a reason that
 *    claims no history. A storage load error is distinguished from an
 *    empty store in that starter reason: it says the stored data could
 *    not be read, so the proposal is not based on past practice.
 *
 * One observation is one occurrence, never a trend or a level: the
 * generated reason says what was seen in the source session and why the
 * proposed lesson practices that element in a new situation. It never
 * calls the element a lasting strength or weakness.
 */
import { goalElementIdsForLesson } from "./assessment.ts";
import { defaultLesson, lessonOptions, type ProposedLesson } from "./lesson.ts";

/**
 * The selection-relevant fields of one stored observation: what element
 * was observed, how it went, and the source lesson's situation and
 * finish time. Anything beyond this (quotes, turns) is report material,
 * not selection input.
 */
export interface StoredObservationSummary {
  sourceSessionId: string;
  lessonId: string;
  elementId: string;
  elementLabel: string;
  /** Outcome as stored; unrecognized values cannot steer selection. */
  outcome: string;
  /** Situation of the source lesson, as stored with the source session. */
  sourceSituation: string;
  recordedAt: string;
}

/** What loading the stored observations yielded, before selection. */
export type ObservationLoad =
  | { kind: "loaded"; observations: readonly StoredObservationSummary[] }
  | { kind: "load-error" };

const STARTER_REASON =
  "Bài khởi đầu: chưa có quan sát đã lưu nào dùng được để chọn một bài khác trong tình huống mới, nên bài này không gán trình độ hay viện dẫn lịch sử luyện tập của bạn.";

const LOAD_ERROR_REASON =
  "Bài khởi đầu: hiện chưa đọc được dữ liệu đã lưu trên máy nên đề xuất này không dựa trên lịch sử luyện tập của bạn; bài này không gán trình độ hay viện dẫn lỗi trước đây.";

/**
 * Practice need by outcome: tried first, then hinted, then unaided. A
 * Map, not a plain object, so prototype-key names ("toString",
 * "constructor", "__proto__", "valueOf") read as unrecognized outcomes
 * instead of matching inherited properties.
 */
const OUTCOME_PRIORITY = new Map<string, number>([
  ["tried", 0],
  ["hinted", 1],
  ["unaided", 2],
]);

function reasonFromObservation(
  observation: StoredObservationSummary,
  target: ProposedLesson,
): string {
  const situation = observation.sourceSituation.trim();
  const sourcePhrase =
    situation === "" ? "trong buổi trước" : `trong tình huống “${situation}”`;
  const label = observation.elementLabel.trim() || observation.elementId;
  const firstSentence =
    observation.outcome === "tried"
      ? `Từ buổi trước: bạn đã có cơ hội và đã thử nói về “${label}” nhưng phần này chưa đạt ${sourcePhrase}.`
      : observation.outcome === "hinted"
        ? `Từ buổi trước: bạn đã nói được “${label}” với sự hỗ trợ của gợi ý ${sourcePhrase}.`
        : `Từ buổi trước: bạn đã tự nói được “${label}” mà không cần gợi ý ${sourcePhrase}.`;
  return (
    `${firstSentence} Bài này luyện cùng kỹ năng “${label}” trong tình huống khác: ` +
    `${target.situation}`
  );
}

/**
 * Comparison from the documented priority: outcome need first, then
 * most recent recording, then source session id descending, then
 * element id ascending. String comparisons keep the order total and
 * reproducible for equal timestamps.
 */
function byPriority(
  a: StoredObservationSummary,
  b: StoredObservationSummary,
): number {
  const byOutcome =
    (OUTCOME_PRIORITY.get(a.outcome) ?? Number.MAX_SAFE_INTEGER) -
    (OUTCOME_PRIORITY.get(b.outcome) ?? Number.MAX_SAFE_INTEGER);
  if (byOutcome !== 0) return byOutcome;
  if (a.recordedAt !== b.recordedAt) return a.recordedAt < b.recordedAt ? 1 : -1;
  if (a.sourceSessionId !== b.sourceSessionId) {
    return a.sourceSessionId < b.sourceSessionId ? 1 : -1;
  }
  if (a.elementId !== b.elementId) return a.elementId < b.elementId ? -1 : 1;
  return 0;
}

/**
 * Selects the proposed lesson from loaded observations, or the starter
 * lesson when none can steer. The input array is not mutated.
 */
export function selectSuggestedLesson(
  observations: readonly StoredObservationSummary[],
): ProposedLesson {
  const ordered = [...observations].sort(byPriority);
  for (const observation of ordered) {
    if (!OUTCOME_PRIORITY.has(observation.outcome)) continue;
    const target = lessonOptions.find(
      (lesson) =>
        lesson.id !== observation.lessonId &&
        lesson.situation !== observation.sourceSituation &&
        goalElementIdsForLesson(lesson.id).includes(observation.elementId),
    );
    if (target !== undefined) {
      return { ...target, reason: reasonFromObservation(observation, target) };
    }
  }
  return { ...defaultLesson, reason: STARTER_REASON };
}

/**
 * Selects the proposed lesson from a load result. A load error yields
 * the starter lesson with a reason that discloses the stored data
 * could not be read, instead of pretending there is no history.
 */
export function suggestedLessonForLoad(load: ObservationLoad): ProposedLesson {
  if (load.kind === "load-error") {
    return { ...defaultLesson, reason: LOAD_ERROR_REASON };
  }
  return selectSuggestedLesson(load.observations);
}

/**
 * Whether a suggestion load that has just resolved may still be
 * applied. All three guards must pass: it is still the latest load
 * started, the learner has not manually chosen a lesson since it
 * started, and practice has not started since. A manual choice or a
 * started session always wins over a late load, so a pending read can
 * never change the learner's lesson or the lesson of a session already
 * under way.
 */
export function shouldApplyLoadedSuggestion(args: {
  loadGeneration: number;
  currentGeneration: number;
  manualChoice: boolean;
  practiceStarted: boolean;
}): boolean {
  return (
    args.loadGeneration === args.currentGeneration &&
    !args.manualChoice &&
    !args.practiceStarted
  );
}
