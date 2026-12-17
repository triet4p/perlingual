/**
 * Deletion actions for the history surface: the two-step confirms
 * for one session and for wiping everything, the pending and error
 * states around each command, and the notice shown after a deletion
 * completes. Only reachable while the history surface is open in an
 * idle practice state — the panel closes itself when practice turns
 * busy, so no deletion can start mid-turn.
 *
 * A successful deletion hands control back to the panel through
 * `onSessionDeleted` / `onWipedAll`, which refresh the list, drop
 * any detail of the deleted session, and recompute the lesson
 * suggestion from what remains. A failed deletion leaves its error
 * state on the item it failed on: nothing was deleted, the item
 * remains in the list, and retrying runs the same confirmed action.
 */
import { useCallback, useRef, useState } from "react";
import {
  askDeleteSession,
  armWipeAll,
  beginDeleteSession,
  beginWipeAll,
  cancelDeleteSession,
  cancelWipeAll,
  failDeleteSession,
  failWipeAll,
  parseDeleteFailure,
  type DeletionNotice,
  type SessionDeleteState,
  type WipeAllState,
} from "./history-deletion.ts";
import { deleteStoredSession, wipeAllStoredData } from "./use-history.ts";

export interface HistoryDeletion {
  sessionDelete: SessionDeleteState;
  wipeAll: WipeAllState;
  notice: DeletionNotice | null;
  /** A deletion command is running; other delete controls lock. */
  deleting: boolean;
  askDelete: (sessionId: string) => void;
  cancelDelete: () => void;
  confirmDelete: () => void;
  armWipe: () => void;
  cancelWipe: () => void;
  confirmWipe: () => void;
  clearNotice: () => void;
  /** Returns both confirms to idle and drops any notice. */
  reset: () => void;
}

export function useHistoryDeletion(callbacks: {
  onSessionDeleted: (sessionId: string) => void;
  onWipedAll: () => void;
}): HistoryDeletion {
  const [sessionDelete, setSessionDelete] = useState<SessionDeleteState>({
    kind: "idle",
  });
  const [wipeAll, setWipeAll] = useState<WipeAllState>({ kind: "idle" });
  const [notice, setNotice] = useState<DeletionNotice | null>(null);
  const sessionStateRef = useRef(sessionDelete);
  sessionStateRef.current = sessionDelete;
  const wipeStateRef = useRef(wipeAll);
  wipeStateRef.current = wipeAll;
  const callbacksRef = useRef(callbacks);
  callbacksRef.current = callbacks;

  const askDelete = useCallback((sessionId: string) => {
    setNotice(null);
    setSessionDelete((state) => askDeleteSession(state, sessionId));
  }, []);

  const cancelDelete = useCallback(() => {
    setSessionDelete((state) => cancelDeleteSession(state));
  }, []);

  const confirmDelete = useCallback(() => {
    if (wipeStateRef.current.kind === "pending") {
      return;
    }
    const begun = beginDeleteSession(sessionStateRef.current);
    if (begun.kind !== "pending") {
      return;
    }
    const { sessionId } = begun;
    setNotice(null);
    setSessionDelete(begun);
    void deleteStoredSession(sessionId)
      .then(() => {
        setSessionDelete({ kind: "idle" });
        setNotice({ kind: "session-deleted" });
        callbacksRef.current.onSessionDeleted(sessionId);
      })
      .catch((error: unknown) => {
        const failure = parseDeleteFailure(error);
        if (failure.kind === "not_found") {
          // Already gone: refresh like a deletion and say so plainly
          // instead of reporting a failure on an item that is not there.
          setSessionDelete({ kind: "idle" });
          setNotice({ kind: "session-already-gone" });
          callbacksRef.current.onSessionDeleted(sessionId);
          return;
        }
        setSessionDelete((state) => failDeleteSession(state, failure));
      });
  }, []);

  const armWipe = useCallback(() => {
    setNotice(null);
    setWipeAll((state) => armWipeAll(state));
  }, []);

  const cancelWipe = useCallback(() => {
    setWipeAll((state) => cancelWipeAll(state));
  }, []);

  const confirmWipe = useCallback(() => {
    if (sessionStateRef.current.kind === "pending") {
      return;
    }
    const begun = beginWipeAll(wipeStateRef.current);
    if (begun.kind !== "pending") {
      return;
    }
    setNotice(null);
    setWipeAll(begun);
    void wipeAllStoredData()
      .then((removed) => {
        setWipeAll({ kind: "idle" });
        setNotice({
          kind: "wiped-all",
          removed: typeof removed === "number" ? removed : 0,
        });
        callbacksRef.current.onWipedAll();
      })
      .catch((error: unknown) => {
        const failure = parseDeleteFailure(error);
        setWipeAll((state) => failWipeAll(state, failure));
      });
  }, []);

  const clearNotice = useCallback(() => {
    setNotice(null);
  }, []);

  const reset = useCallback(() => {
    setSessionDelete((state) => cancelDeleteSession(state));
    setWipeAll((state) => cancelWipeAll(state));
    setNotice(null);
  }, []);

  return {
    sessionDelete,
    wipeAll,
    notice,
    deleting: sessionDelete.kind === "pending" || wipeAll.kind === "pending",
    askDelete,
    cancelDelete,
    confirmDelete,
    armWipe,
    cancelWipe,
    confirmWipe,
    clearNotice,
    reset,
  };
}
