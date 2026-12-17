/**
 * What a finished session contributes to the learner profile: the
 * storable form of its assessment conclusions, kept apart from the
 * session itself so a learner can remove one session and every
 * observation drawn from it.
 *
 * An observation is one goal element's conclusion in one session,
 * linked to the learner turn it rests on. Only conclusions backed by
 * a trustworthy turn become observations: "unaided" (the learner
 * produced the element without supplied wording), "hinted" (with
 * wording a hint or the prompt supplied), and "tried" (the learner
 * had an opportunity and spoke, but the element is not there yet).
 * "no-opportunity" and "insufficient-evidence" are never observation
 * outcomes: the first says the session offered no chance to show the
 * element, the second says too little trustworthy evidence remained.
 * Both stay in the stored assessment as conclusions and limits, so a
 * report can state them without turning them into a judgement about
 * the learner. A dropped turn (recognizer hallucination, app-text
 * echo, no audible signal, empty transcript, or a transcript that
 * disagrees with a controlled speech sample) never sources an
 * observation either.
 *
 * An observation carries no score, rate, or trend: it records what
 * was seen once, in one session. Presenting a single observation as
 * a lasting strength or weakness would claim more than its one
 * source turn can support. Every observation names its source
 * session, so deleting that session invalidates exactly the
 * observations it produced and no others.
 *
 * The stored session also keeps the transcript as assessed: every
 * turn the learner was shown, verbatim, with its assessed
 * disposition. Dropped turns stay visible in that transcript,
 * marked dropped with their reason, so the record matches what was
 * shown during the session while dropped wording can never silently
 * turn into evidence later. Nothing else about a turn is kept: no
 * audio, no capture diagnostics, and no controlled-sample wording.
 */
import type {
  DroppedReason,
  ElementStatus,
  FeedbackKind,
  SessionAssessment,
  SessionTurnInput,
} from "./assessment.ts";

/**
 * Assessment conclusions that rest on a trustworthy learner turn and
 * may therefore be stored as observations. The remaining
 * `ElementStatus` values ("no-opportunity", "insufficient-evidence")
 * are conclusions about the session's coverage and evidence, not
 * observations of the learner, and are excluded here on purpose.
 */
export type ObservationOutcome = Extract<
  ElementStatus,
  "unaided" | "hinted" | "tried"
>;

/**
 * One goal element observed once in one finished session. `quote` is
 * an exact substring of the learner transcript of `sourceTurn` in
 * the source session, so the observation can always be traced back
 * to the turn it rests on. There is deliberately no score, count,
 * or trend field: one observation is one occurrence, not a measure
 * of the learner.
 */
export interface ProfileObservation {
  /** Identity of the finished session this observation came from. */
  sourceSessionId: string;
  /** Lesson of the source session; element ids are only unique within a lesson. */
  lessonId: string;
  /** Goal element of the source session's lesson. */
  elementId: string;
  /** Element label as assessed in the source session. */
  elementLabel: string;
  outcome: ObservationOutcome;
  /** 1-based position of the source turn within the source session. */
  sourceTurn: number;
  /** Exact substring of the source turn's learner transcript. */
  quote: string;
}

/**
 * One turn of a finished session's transcript, kept as it was shown
 * and assessed. `prompt` is what the app said immediately before the
 * turn and `hint`, when present, is the wording supplied as a hint
 * before it; both are part of what the assessment judged against.
 * Capture diagnostics and controlled-sample wording are not kept.
 */
export interface StoredTranscriptTurn {
  /** 1-based position of the turn within the session. */
  turn: number;
  prompt: string;
  /** Recognized learner transcript, verbatim as shown. */
  learner: string;
  /** Wording supplied as a hint before this turn, when any was offered. */
  hint?: string;
  /**
   * Whether the assessment trusted this turn as evidence. Trusted
   * turns may source observations; dropped turns are retained only
   * so the stored transcript stays complete and distinguishable,
   * never as evidence of anything about the learner.
   */
  disposition: "trusted" | "dropped";
  /** Why the turn was dropped; present exactly when dropped. */
  dropReason?: DroppedReason;
}

/**
 * A finished session in storable form: who it was and when it
 * finished (supplied by the caller), the lesson context and report
 * content of its assessment, the transcript as assessed, and the
 * observations drawn from it. The assessment copy is the report's
 * source, including the conclusions and limits that are not
 * observations.
 */
export interface StoredSessionRecord {
  /** Caller-supplied identity of the finished session. */
  sessionId: string;
  /** Caller-supplied finish time, recorded verbatim. */
  recordedAt: string;
  transcript: StoredTranscriptTurn[];
  assessment: SessionAssessment;
  observations: ProfileObservation[];
}

/**
 * Input to the mapping: one finished session's identity and finish
 * time, the turns exactly as they were assessed, and the assessment
 * produced from those same turns. The mapping copies the identity
 * and time verbatim and generates neither, so mapping the same
 * input always yields the same record.
 */
export interface FinishedSessionInput {
  sessionId: string;
  recordedAt: string;
  turns: readonly SessionTurnInput[];
  assessment: SessionAssessment;
}

/**
 * The feedback kind that carries an outcome's source turn. The
 * assessment's feedback items are the only part of its output that
 * names the turn a conclusion rests on, so the mapping takes the
 * turn reference from there rather than searching the transcript
 * for the quote — the same quoted sentence can occur in several
 * turns, only one of which the assessment credited. "naturalness"
 * items are excluded: they remark on phrasing, not on whether a
 * goal element was produced, and have no outcome of their own.
 */
const FEEDBACK_KIND_FOR_OUTCOME: Record<ObservationOutcome, FeedbackKind> = {
  unaided: "strength",
  hinted: "hinted-progress",
  tried: "improve",
};

function isObservationOutcome(
  status: ElementStatus,
): status is ObservationOutcome {
  return status === "unaided" || status === "hinted" || status === "tried";
}

function copyAssessment(assessment: SessionAssessment): SessionAssessment {
  return {
    lessonId: assessment.lessonId,
    situation: assessment.situation,
    goal: assessment.goal,
    sufficient: assessment.sufficient,
    elements: assessment.elements.map((element) => ({
      id: element.id,
      label: element.label,
      status: element.status,
      ...(element.quote !== undefined ? { quote: element.quote } : {}),
      ...(element.why !== undefined ? { why: element.why } : {}),
      ...(element.nextStep !== undefined
        ? { nextStep: element.nextStep }
        : {}),
    })),
    feedback: assessment.feedback.map((item) => ({
      kind: item.kind,
      ...(item.elementId !== undefined ? { elementId: item.elementId } : {}),
      turn: item.turn,
      quote: item.quote,
      why: item.why,
      nextStep: item.nextStep,
    })),
    nextSteps: [...assessment.nextSteps],
    limits: [...assessment.limits],
    droppedTurns: assessment.droppedTurns.map((dropped) => ({
      turn: dropped.turn,
      reason: dropped.reason,
    })),
  };
}

/**
 * Maps one finished session's assessed turns and assessment to its
 * storable record. Pure and deterministic: no persistence, no clock,
 * no randomness. A session the assessment found insufficient yields
 * the transcript and the assessment's limits, and no observations.
 * Otherwise each evidence-backed element conclusion becomes one
 * observation whose source turn is verified against the trusted
 * transcript; if the assessment and the turns disagree about that
 * turn, the mapping refuses the record instead of storing an
 * observation on a turn that cannot support it.
 */
export function toStoredSession(
  input: FinishedSessionInput,
): StoredSessionRecord {
  const { assessment } = input;
  const droppedByTurn = new Map(
    assessment.droppedTurns.map((dropped) => [dropped.turn, dropped.reason]),
  );

  const transcript: StoredTranscriptTurn[] = input.turns.map(
    (turn, index) => {
      const turnNumber = index + 1;
      const dropReason = droppedByTurn.get(turnNumber);
      return {
        turn: turnNumber,
        prompt: turn.prompt,
        learner: turn.learner,
        ...(turn.hint !== undefined ? { hint: turn.hint } : {}),
        disposition: dropReason === undefined ? "trusted" : "dropped",
        ...(dropReason !== undefined ? { dropReason } : {}),
      };
    },
  );

  const observations: ProfileObservation[] = [];
  if (assessment.sufficient) {
    for (const element of assessment.elements) {
      if (!isObservationOutcome(element.status)) {
        continue;
      }
      const outcome = element.status;
      const item = assessment.feedback.find(
        (feedbackItem) =>
          feedbackItem.elementId === element.id &&
          feedbackItem.kind === FEEDBACK_KIND_FOR_OUTCOME[outcome],
      );
      const sourceTurn =
        item === undefined ? undefined : transcript[item.turn - 1];
      if (
        item === undefined ||
        element.quote === undefined ||
        item.quote !== element.quote ||
        sourceTurn === undefined ||
        sourceTurn.disposition !== "trusted" ||
        !sourceTurn.learner.includes(item.quote)
      ) {
        throw new Error(
          `Session "${input.sessionId}" cannot be stored: element "${element.id}" has no trustworthy source turn in the assessed transcript.`,
        );
      }
      observations.push({
        sourceSessionId: input.sessionId,
        lessonId: assessment.lessonId,
        elementId: element.id,
        elementLabel: element.label,
        outcome,
        sourceTurn: item.turn,
        quote: item.quote,
      });
    }
  }

  return {
    sessionId: input.sessionId,
    recordedAt: input.recordedAt,
    transcript,
    assessment: copyAssessment(assessment),
    observations,
  };
}
