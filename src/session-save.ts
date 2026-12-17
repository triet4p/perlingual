import { useCallback, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { SessionAssessment, SessionTurnInput } from "./assessment.ts";
import { toStoredSession, type StoredSessionRecord } from "./profile-observations.ts";

/**
 * Saving one finished session on this machine, at the moment the
 * learner ends it. The record — report assessment, transcript as
 * assessed, and profile observations — is built app-side with an
 * identity generated here (a random session id and the finish time),
 * never derived from transcript content. That identity is created
 * once, at the first end attempt, and the same record is reused for
 * every retry, so a retry after an unclear failure cannot create a
 * duplicate: the store answers already-exists for the same id, which
 * means the record is on this machine and the save state is saved.
 *
 * Nothing is saved per turn and nothing is saved for a session the
 * learner abandons (closes the app or starts over without ending):
 * the only call site is the end-of-session flow. The save state shown
 * with the feedback stays honest: saving until the store confirms,
 * saved only after that confirmation, and failed with a retry action
 * when the store reports a problem.
 */
export type SessionSaveFailureKind =
  | "already_exists"
  | "storage_unavailable"
  | "corrupt_or_unsupported"
  | "invalid_record";

export interface SessionSaveFailure {
  kind: SessionSaveFailureKind;
  detail: string;
}

/** Where saving the just-ended session currently stands. */
export type SessionSaveState =
  | { kind: "saving" }
  | { kind: "saved" }
  | { kind: "failed"; failure: SessionSaveFailure };

export type SessionSaveEvent =
  | { type: "attempt_started" }
  | { type: "attempt_succeeded" }
  | { type: "attempt_failed"; failure: SessionSaveFailure };

const FAILURE_INSTRUCTIONS: Record<SessionSaveFailureKind, string> = {
  already_exists:
    "Buổi này đã có trong dữ liệu lưu trên máy từ lần lưu trước nên không cần lưu lại.",
  storage_unavailable:
    "Chưa lưu được buổi này trên máy vì chưa mở được nơi lưu. Hãy thử lưu lại; " +
    "báo cáo vẫn hiện ở đây cho tới khi bạn bắt đầu buổi mới.",
  corrupt_or_unsupported:
    "Chưa lưu được buổi này vì dữ liệu học đã lưu trên máy không đọc được hoặc " +
    "thuộc phiên bản mới hơn của ứng dụng. Hãy đóng ứng dụng rồi mở lại và thử " +
    "lưu lại; báo cáo vẫn hiện ở đây cho tới khi bạn bắt đầu buổi mới.",
  invalid_record:
    "Chưa lưu được buổi này vì báo cáo của buổi không khớp với dữ liệu cần lưu. " +
    "Bạn vẫn xem được phản hồi của buổi ở đây; hãy bắt đầu buổi mới khi đã xem xong.",
};

/** Learner-facing explanation for a save failure. */
export function sessionSaveInstruction(failure: SessionSaveFailure): string {
  const instruction =
    FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.storage_unavailable;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isFailureKind(value: unknown): value is SessionSaveFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

export function parseSessionSaveFailure(error: unknown): SessionSaveFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    if (isFailureKind(kind)) {
      return { kind, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return {
    kind: "storage_unavailable",
    detail: error instanceof Error ? error.message : String(error),
  };
}

/**
 * Pure save-state transitions. An attempt can start only from idle
 * (null) or after a failure — never while one is already saving and
 * never once saved — so a double click or a second end cannot start
 * a parallel save. An already-exists answer completes the save as
 * saved: the record with this session's identity is already stored.
 */
export function reduceSessionSaveState(
  state: SessionSaveState | null,
  event: SessionSaveEvent,
): SessionSaveState | null {
  switch (event.type) {
    case "attempt_started":
      return state === null || state.kind === "failed" ? { kind: "saving" } : state;
    case "attempt_succeeded":
      return state?.kind === "saving" ? { kind: "saved" } : state;
    case "attempt_failed":
      if (state?.kind !== "saving") return state;
      return event.failure.kind === "already_exists"
        ? { kind: "saved" }
        : { kind: "failed", failure: event.failure };
  }
}

export interface SessionSaveIdentity {
  sessionId: string;
  recordedAt: string;
}

/**
 * Identity for the finished session's stored record, generated
 * app-side at the first end attempt. Injectable for tests; the app
 * uses a random id and the current time.
 */
export function createSessionSaveIdentity(
  randomId: () => string = () => crypto.randomUUID(),
  now: () => string = () => new Date().toISOString(),
): SessionSaveIdentity {
  return { sessionId: randomId(), recordedAt: now() };
}

/** Hands one finished record to the local store; resolves only once stored. */
export function storeSession(record: StoredSessionRecord): Promise<void> {
  return invoke<void>("store_session", { record });
}

/**
 * Owns the pending record and save state for the session that just
 * ended. `beginSave` builds the record once (generating its identity)
 * and starts saving; `retrySave` re-attempts the exact same record.
 * Starting a new session calls `clearSave`, which drops the pending
 * record and the save state together with the session itself.
 */
export function useSessionSave() {
  const [saveState, setSaveState] = useState<SessionSaveState | null>(null);
  const [canRetrySave, setCanRetrySave] = useState(false);
  const pendingRef = useRef<StoredSessionRecord | null>(null);
  const inFlightRef = useRef(false);

  const runSave = useCallback(async (record: StoredSessionRecord) => {
    if (inFlightRef.current) return;
    inFlightRef.current = true;
    setSaveState((previous) =>
      reduceSessionSaveState(previous, { type: "attempt_started" }),
    );
    try {
      await storeSession(record);
      if (pendingRef.current !== record) return;
      setSaveState((previous) =>
        reduceSessionSaveState(previous, { type: "attempt_succeeded" }),
      );
      setCanRetrySave(false);
    } catch (error) {
      if (pendingRef.current !== record) return;
      const failure = parseSessionSaveFailure(error);
      setSaveState((previous) =>
        reduceSessionSaveState(previous, { type: "attempt_failed", failure }),
      );
      setCanRetrySave(failure.kind !== "already_exists");
    } finally {
      inFlightRef.current = false;
    }
  }, []);

  const beginSave = useCallback(
    (input: {
      turns: readonly SessionTurnInput[];
      assessment: SessionAssessment;
    }) => {
      if (pendingRef.current !== null || inFlightRef.current) return;
      let record: StoredSessionRecord;
      try {
        record = toStoredSession({
          ...createSessionSaveIdentity(),
          turns: input.turns,
          assessment: input.assessment,
        });
      } catch (error) {
        setSaveState({
          kind: "failed",
          failure: {
            kind: "invalid_record",
            detail: error instanceof Error ? error.message : String(error),
          },
        });
        return;
      }
      pendingRef.current = record;
      void runSave(record);
    },
    [runSave],
  );

  const retrySave = useCallback(() => {
    const record = pendingRef.current;
    if (record !== null) void runSave(record);
  }, [runSave]);

  const clearSave = useCallback(() => {
    pendingRef.current = null;
    setCanRetrySave(false);
    setSaveState(null);
  }, []);

  return { saveState, canRetrySave, beginSave, retrySave, clearSave };
}
