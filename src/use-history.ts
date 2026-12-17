/**
 * Loading stored sessions for the history surface. The list loads
 * when the surface opens and on retry; one session's detail loads
 * when the learner picks it from the list. Reads only: nothing here
 * writes to the store, and opening or closing history never touches
 * the lesson or session in progress on the practice screen. A
 * failed read surfaces as a typed failure so the surface can show
 * its unreadable state distinctly from an empty history.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { StoredSessionRecord } from "./profile-observations.ts";
import {
  parseHistoryFailure,
  type HistoryFailure,
  type HistoryListLoad,
  type StoredSessionSummary,
} from "./history.ts";

/** Loads the stored session summaries, newest first as stored. */
export function loadSessionSummaries(): Promise<StoredSessionSummary[]> {
  return invoke<StoredSessionSummary[]>("list_sessions");
}

/** Loads one stored session's full record as stored. */
export function loadSessionDetail(sessionId: string): Promise<StoredSessionRecord> {
  return invoke<StoredSessionRecord>("get_session", { sessionId });
}

/** Deletes one stored session with its turns and observations. */
export function deleteStoredSession(sessionId: string): Promise<void> {
  return invoke<void>("delete_session", { sessionId });
}

/** Deletes every stored session; resolves with how many were removed. */
export function wipeAllStoredData(): Promise<number> {
  return invoke<number>("wipe_all_learning_data");
}

export type HistoryDetailLoad =
  | { kind: "loading" }
  | { kind: "loaded"; record: StoredSessionRecord }
  | { kind: "error"; failure: HistoryFailure };

export interface SessionHistory {
  listLoad: HistoryListLoad;
  detailLoad: HistoryDetailLoad | null;
  /** (Re)loads the history list; used on open and on retry. */
  reloadList: () => void;
  /** Loads one stored session's detail for the detail view. */
  openSession: (sessionId: string) => void;
  /** Leaves the detail view; the loaded list is kept. */
  closeSession: () => void;
}

/**
 * History reads for the surface. `active` is whether the surface is
 * open: loads start when it opens and late results landing after a
 * close (or after a newer pick) are ignored, so a closed surface
 * holds no stale selection and nothing reads the store while the
 * learner is mid-turn.
 */
export function useSessionHistory(active: boolean): SessionHistory {
  const [listLoad, setListLoad] = useState<HistoryListLoad>({ kind: "loading" });
  const [detailLoad, setDetailLoad] = useState<HistoryDetailLoad | null>(null);
  const listGenerationRef = useRef(0);
  const detailGenerationRef = useRef(0);

  const reloadList = useCallback(() => {
    listGenerationRef.current += 1;
    const generation = listGenerationRef.current;
    setListLoad({ kind: "loading" });
    void loadSessionSummaries()
      .then((summaries) => {
        if (generation === listGenerationRef.current) {
          setListLoad({
            kind: "loaded",
            summaries: Array.isArray(summaries) ? summaries : [],
          });
        }
      })
      .catch((error: unknown) => {
        if (generation === listGenerationRef.current) {
          setListLoad({ kind: "error", failure: parseHistoryFailure(error) });
        }
      });
  }, []);

  useEffect(() => {
    if (active) {
      reloadList();
    }
  }, [active, reloadList]);

  const openSession = useCallback((sessionId: string) => {
    detailGenerationRef.current += 1;
    const generation = detailGenerationRef.current;
    setDetailLoad({ kind: "loading" });
    void loadSessionDetail(sessionId)
      .then((record) => {
        if (generation === detailGenerationRef.current) {
          setDetailLoad({ kind: "loaded", record });
        }
      })
      .catch((error: unknown) => {
        if (generation === detailGenerationRef.current) {
          setDetailLoad({ kind: "error", failure: parseHistoryFailure(error) });
        }
      });
  }, []);

  const closeSession = useCallback(() => {
    detailGenerationRef.current += 1;
    setDetailLoad(null);
  }, []);

  return { listLoad, detailLoad, reloadList, openSession, closeSession };
}
