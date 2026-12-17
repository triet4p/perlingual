/**
 * Deleting stored learning data from the history surface: the typed
 * failures the delete commands can return, the learner-facing copy
 * for each outcome, and the two-step confirm state machines for
 * removing one session and for wiping everything. Pure functions and
 * types only — invoking the commands and holding the state live in
 * use-history-deletion.ts, and refreshing what the surface shows
 * after a deletion happens in the panel.
 *
 * Deleting a session removes that session's row together with its
 * transcript turns and the observations drawn from them; every other
 * session stays exactly as stored. Wiping removes every stored
 * session the same way. Neither operation touches a session in
 * progress, diagnostics, models, or preferences — the history
 * surface is only reachable while practice is idle.
 */

/** Why deleting stored learning data did not complete. */
export type DeleteFailureKind =
  | "storage_unavailable"
  | "corrupt_or_unsupported"
  | "not_found";

export interface DeleteFailure {
  kind: DeleteFailureKind;
  detail: string;
}

const FAILURE_KINDS: readonly DeleteFailureKind[] = [
  "storage_unavailable",
  "corrupt_or_unsupported",
  "not_found",
];

/** Normalizes any thrown value into a typed delete failure. */
export function parseDeleteFailure(error: unknown): DeleteFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const candidate = error as { kind?: unknown; detail?: unknown };
    if (
      typeof candidate.kind === "string" &&
      (FAILURE_KINDS as readonly string[]).includes(candidate.kind)
    ) {
      return {
        kind: candidate.kind as DeleteFailureKind,
        detail: typeof candidate.detail === "string" ? candidate.detail : "",
      };
    }
  }
  return {
    kind: "storage_unavailable",
    detail: error instanceof Error ? error.message : String(error ?? ""),
  };
}

/**
 * Learner-facing explanation for a failed deletion. A failure means
 * nothing was deleted, so the copy says the data is still there and
 * offers a retry instead of suggesting the surface is now empty.
 */
export function deleteFailureInstruction(
  failure: DeleteFailure,
  scope: "session" | "all",
): string {
  const what = scope === "session" ? "buổi này" : "toàn bộ dữ liệu học";
  switch (failure.kind) {
    case "corrupt_or_unsupported":
      return `Chưa xóa được ${what} vì dữ liệu đã lưu trên máy không đọc được ở bản này. ${what === "buổi này" ? "Buổi vẫn còn trong lịch sử" : "Dữ liệu vẫn còn trên máy"}; hãy thử lại sau.`;
    case "not_found":
      return scope === "session"
        ? "Buổi này không còn trong lịch sử đã lưu trên máy nên không có gì để xóa."
        : "Không có dữ liệu học nào trên máy này để xóa.";
    default:
      return scope === "session"
        ? "Chưa xóa được buổi này. Buổi vẫn còn trong lịch sử đã lưu trên máy; hãy thử xóa lại."
        : "Chưa xóa được toàn bộ dữ liệu học. Dữ liệu vẫn còn trên máy; hãy thử lại.";
  }
}

/**
 * What a delete removes, stated honestly at the moment of confirming:
 * the stored records on this machine go away, but the application
 * makes no promise of absolute erasure at the file level — freed
 * pages in the data file can keep old content until reused. This is
 * never worded as a secure erase.
 */
export const DELETION_SCOPE_NOTE =
  "Thao tác này xóa bản ghi khỏi ứng dụng trên máy này. Ứng dụng không cam kết xóa tuyệt đối ở cấp tệp: các trang trống còn lại trong tệp dữ liệu có thể giữ nội dung cũ, nên đây không phải là xóa an toàn tuyệt đối.";

/** Confirmation wording for removing everything stored. */
export const WIPE_ALL_CONFIRM_COPY =
  "Xóa toàn bộ dữ liệu học trên máy này? Thao tác này xóa mọi buổi đã lưu cùng transcript, kết quả đánh giá và các quan sát rút từ những buổi đó, và không khôi phục được. Bài đề xuất cho buổi tiếp theo sẽ được tính lại từ dữ liệu còn lại.";

/** Confirmation wording for removing one stored session. */
export const DELETE_SESSION_CONFIRM_COPY =
  "Xóa buổi này cùng transcript, kết quả đánh giá và các quan sát rút từ buổi này? Các buổi khác giữ nguyên. Thao tác này không khôi phục được.";

/** Success wording after a per-session delete. */
export const SESSION_DELETED_NOTICE =
  "Đã xóa buổi này cùng transcript, kết quả đánh giá và các quan sát rút từ buổi này trên máy này. Các buổi khác giữ nguyên; đề xuất bài sẽ được tính lại từ dữ liệu còn lại.";

/** Success wording when the deleted session was already gone. */
export const SESSION_ALREADY_GONE_NOTICE =
  "Buổi này không còn trong lịch sử đã lưu trên máy nên không có gì để xóa.";

/** Success wording after wiping stored sessions. */
export function wipeAllNotice(removed: number): string {
  if (removed <= 0) {
    return "Không có dữ liệu học nào trên máy này để xóa — chưa có buổi nào được lưu nên không có gì thay đổi.";
  }
  return `Đã xóa toàn bộ dữ liệu học trên máy này: ${removed} buổi cùng transcript, kết quả đánh giá và các quan sát của những buổi đó. Đề xuất bài sẽ được tính lại từ dữ liệu còn lại.`;
}

/**
 * Two-step confirm for deleting one session: idle, asking, running,
 * or failed. Asking again for another session replaces the previous
 * ask; nothing here starts a deletion on its own — confirming is a
 * separate explicit step, and a failure lands back in an error state
 * that names the session it failed on so the item visibly remains.
 */
export type SessionDeleteState =
  | { kind: "idle" }
  | { kind: "confirming"; sessionId: string }
  | { kind: "pending"; sessionId: string }
  | { kind: "error"; sessionId: string; failure: DeleteFailure };

export function askDeleteSession(
  state: SessionDeleteState,
  sessionId: string,
): SessionDeleteState {
  return state.kind === "pending"
    ? state
    : { kind: "confirming", sessionId };
}

export function cancelDeleteSession(
  state: SessionDeleteState,
): SessionDeleteState {
  return state.kind === "pending" ? state : { kind: "idle" };
}

export function beginDeleteSession(
  state: SessionDeleteState,
): SessionDeleteState {
  return state.kind === "confirming" || state.kind === "error"
    ? { kind: "pending", sessionId: state.sessionId }
    : state;
}

export function failDeleteSession(
  state: SessionDeleteState,
  failure: DeleteFailure,
): SessionDeleteState {
  return state.kind === "pending"
    ? { kind: "error", sessionId: state.sessionId, failure }
    : state;
}

/**
 * Two-step confirm for wiping everything stored: idle, armed (the
 * destructive button is pressed to confirm), running, or failed.
 * Arming is a separate step from executing, and cancelling returns
 * to idle without touching any data.
 */
export type WipeAllState =
  | { kind: "idle" }
  | { kind: "armed" }
  | { kind: "pending" }
  | { kind: "error"; failure: DeleteFailure };

export function armWipeAll(state: WipeAllState): WipeAllState {
  return state.kind === "pending" ? state : { kind: "armed" };
}

export function cancelWipeAll(state: WipeAllState): WipeAllState {
  return state.kind === "pending" ? state : { kind: "idle" };
}

export function beginWipeAll(state: WipeAllState): WipeAllState {
  return state.kind === "armed" || state.kind === "error"
    ? { kind: "pending" }
    : state;
}

export function failWipeAll(
  state: WipeAllState,
  failure: DeleteFailure,
): WipeAllState {
  return state.kind === "pending" ? { kind: "error", failure } : state;
}

/** What the surface tells the learner after a deletion completes. */
export type DeletionNotice =
  | { kind: "session-deleted" }
  | { kind: "session-already-gone" }
  | { kind: "wiped-all"; removed: number };
