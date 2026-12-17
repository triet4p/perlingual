/**
 * Reading back stored sessions: the list summaries, the typed
 * failures the store read can return, and the mapping from one
 * stored record to what the history detail shows. Pure functions
 * only — loading from the store lives in use-history.ts, and the
 * practice screen itself never changes state because history was
 * opened or closed.
 */
import type {
  DroppedReason,
  ElementStatus,
  FeedbackKind,
} from "./assessment.ts";
import type {
  ObservationOutcome,
  ProfileObservation,
  StoredSessionRecord,
  StoredTranscriptTurn,
} from "./profile-observations.ts";

/** Identifying fields of one stored session in the history list. */
export interface StoredSessionSummary {
  sessionId: string;
  recordedAt: string;
  lessonId: string;
  situation: string;
  goal: string;
  sufficient: boolean;
  turnCount: number;
  droppedTurnCount: number;
  observationCount: number;
}

/** Why reading the stored history did not complete. */
export type HistoryFailureKind =
  | "storage_unavailable"
  | "corrupt_or_unsupported"
  | "not_found";

export interface HistoryFailure {
  kind: HistoryFailureKind;
  detail: string;
}

const FAILURE_KINDS: readonly HistoryFailureKind[] = [
  "storage_unavailable",
  "corrupt_or_unsupported",
  "not_found",
];

/** Normalizes any thrown value into a typed history failure. */
export function parseHistoryFailure(error: unknown): HistoryFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const candidate = error as { kind?: unknown; detail?: unknown };
    if (
      typeof candidate.kind === "string" &&
      (FAILURE_KINDS as readonly string[]).includes(candidate.kind)
    ) {
      return {
        kind: candidate.kind as HistoryFailureKind,
        detail: typeof candidate.detail === "string" ? candidate.detail : "",
      };
    }
  }
  return {
    kind: "storage_unavailable",
    detail: error instanceof Error ? error.message : String(error ?? ""),
  };
}

/** Learner-facing explanation for a history read failure. */
export function historyFailureInstruction(failure: HistoryFailure): string {
  switch (failure.kind) {
    case "corrupt_or_unsupported":
      return "Chưa đọc được lịch sử đã lưu trên máy vì dữ liệu đã lưu không đọc được ở bản này. Bạn vẫn luyện nói như bình thường; hãy thử mở lại lịch sử sau.";
    case "not_found":
      return "Buổi này không còn trong lịch sử đã lưu trên máy.";
    default:
      return "Chưa đọc được lịch sử đã lưu trên máy. Bạn vẫn luyện nói như bình thường; hãy thử mở lại lịch sử.";
  }
}

/** What is kept for each finished session, stated in the history surface. */
export const HISTORY_STORAGE_NOTE =
  "Mỗi buổi đã lưu gồm bài, tình huống và mục tiêu, kết quả đánh giá, transcript từng lượt (kể cả lượt bị loại kèm lý do) và các quan sát rút từ lượt đáng tin. Ứng dụng không lưu âm thanh đã thu.";

/** The store read behind the history list, as a discriminated load. */
export type HistoryListLoad =
  | { kind: "loading" }
  | { kind: "loaded"; summaries: readonly StoredSessionSummary[] }
  | { kind: "error"; failure: HistoryFailure };

/** What the history list shows for a load: loading, empty, unreadable, or sessions. */
export type HistoryListView =
  | { kind: "loading" }
  | { kind: "empty" }
  | { kind: "error"; message: string }
  | { kind: "data"; summaries: readonly StoredSessionSummary[] };

/**
 * Maps a list load to its view. An empty store is its own state —
 * the learner has simply not finished a session yet — and is never
 * collapsed into the unreadable-store error state.
 */
export function historyListView(load: HistoryListLoad): HistoryListView {
  switch (load.kind) {
    case "loading":
      return { kind: "loading" };
    case "error":
      return { kind: "error", message: historyFailureInstruction(load.failure) };
    case "loaded":
      return load.summaries.length === 0
        ? { kind: "empty" }
        : { kind: "data", summaries: load.summaries };
  }
}

const ELEMENT_STATUS_LABELS: Record<ElementStatus, string> = {
  unaided: "Tự làm được không cần gợi ý",
  hinted: "Dùng được với gợi ý của ứng dụng",
  tried: "Đã có cơ hội và đã thử, phần này chưa có trong câu",
  "no-opportunity": "Chưa có cơ hội trong buổi này",
  "insufficient-evidence": "Chưa đủ bằng chứng để kết luận",
};

const FEEDBACK_KIND_LABELS: Record<FeedbackKind, string> = {
  strength: "Tự làm được không cần gợi ý",
  "hinted-progress": "Dùng được với gợi ý của ứng dụng",
  improve: "Đã có cơ hội và đã thử, phần này chưa có trong câu — điểm ưu tiên luyện thêm",
  naturalness: "Cách nói tự nhiên hơn trong tình huống này",
};

const OUTCOME_LABELS: Record<ObservationOutcome, string> = {
  unaided: "Tự làm được không cần gợi ý",
  hinted: "Dùng được với gợi ý của ứng dụng",
  tried: "Đã có cơ hội và đã thử, phần này chưa có trong câu",
};

const DROP_REASON_LABELS: Record<DroppedReason, string> = {
  "stt-mismatch": "transcript không khớp lời đã nói ở mẫu đối chiếu",
  "hallucination-marker": "transcript là dấu hiệu nhận diện đoạn không có lời nói rõ ràng",
  "app-text-echo": "transcript trùng lời của ứng dụng do mic thu lại tiếng phát",
  "empty-transcript": "không nhận diện được lời nói",
  "no-audible-signal": "không có tín hiệu âm thanh nghe được",
};

/** One transcript turn as the history detail shows it, with its evidence standing. */
export interface HistoryTurnView extends StoredTranscriptTurn {
  /** Dropped turns stay readable but are visibly not evidence. */
  isDropped: boolean;
  evidenceLabel: string;
}

/** One stored record mapped to the history detail view. */
export interface HistoryDetailView {
  sessionId: string;
  recordedAt: string;
  lessonId: string;
  situation: string;
  goal: string;
  sufficient: boolean;
  elements: Array<{
    id: string;
    label: string;
    status: ElementStatus;
    statusLabel: string;
    quote?: string;
    why?: string;
    nextStep?: string;
  }>;
  feedback: Array<{
    kind: FeedbackKind;
    kindLabel: string;
    elementId?: string;
    turn: number;
    quote: string;
    why: string;
    nextStep: string;
  }>;
  turns: HistoryTurnView[];
  observations: Array<ProfileObservation & { outcomeLabel: string }>;
  nextSteps: string[];
  limits: string[];
  droppedTurns: Array<{ turn: number; reason: DroppedReason }>;
}

/**
 * Maps one stored record to its detail view, cross-checkable as
 * stored: every element outcome, feedback quote with its turn
 * number, and observation sits beside the transcript turn it came
 * from, and dropped turns are marked as not evidence — never
 * presented as something the learner did or failed to do.
 */
export function historyDetailView(record: StoredSessionRecord): HistoryDetailView {
  const { assessment } = record;
  return {
    sessionId: record.sessionId,
    recordedAt: record.recordedAt,
    lessonId: assessment.lessonId,
    situation: assessment.situation,
    goal: assessment.goal,
    sufficient: assessment.sufficient,
    elements: assessment.elements.map((element) => ({
      ...element,
      statusLabel:
        ELEMENT_STATUS_LABELS[element.status] ?? element.status,
    })),
    feedback: assessment.feedback.map((item) => ({
      ...item,
      kindLabel: FEEDBACK_KIND_LABELS[item.kind] ?? item.kind,
    })),
    turns: record.transcript.map((turn) => {
      const isDropped = turn.disposition === "dropped";
      return {
        ...turn,
        isDropped,
        evidenceLabel: isDropped
          ? `Lượt bị loại — không dùng làm bằng chứng${
              turn.dropReason !== undefined
                ? `: ${DROP_REASON_LABELS[turn.dropReason] ?? turn.dropReason}`
                : ""
            }`
          : "Lượt đáng tin — có thể là căn cứ",
      };
    }),
    observations: record.observations.map((observation) => ({
      ...observation,
      outcomeLabel: OUTCOME_LABELS[observation.outcome] ?? observation.outcome,
    })),
    nextSteps: [...assessment.nextSteps],
    limits: [...assessment.limits],
    droppedTurns: assessment.droppedTurns.map((dropped) => ({ ...dropped })),
  };
}
