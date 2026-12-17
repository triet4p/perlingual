import { useEffect, useState } from "react";
import {
  DELETE_SESSION_CONFIRM_COPY,
  DELETION_SCOPE_NOTE,
  SESSION_ALREADY_GONE_NOTICE,
  SESSION_DELETED_NOTICE,
  WIPE_ALL_CONFIRM_COPY,
  deleteFailureInstruction,
  wipeAllNotice,
  type DeletionNotice,
  type SessionDeleteState,
  type WipeAllState,
} from "./history-deletion.ts";
import {
  HISTORY_STORAGE_NOTE,
  historyDetailView,
  historyFailureInstruction,
  historyListView,
} from "./history.ts";
import { useSessionHistory } from "./use-history.ts";
import { useHistoryDeletion } from "./use-history-deletion.ts";

interface HistoryPanelProps {
  /**
   * Practice is mid-turn (listening, processing, or playing) or the
   * feedback panel is showing the just-ended session. History is
   * unavailable then, and an open surface closes itself rather than
   * sit over a running turn.
   */
  busy: boolean;
  /**
   * Stored learning data changed (a session was deleted, or all of
   * it was wiped). The practice screen recomputes its lesson
   * suggestion from what remains, under its existing guards.
   */
  onDataDeleted?: () => void;
}

/**
 * History inside the practice screen: the saved sessions, newest
 * first, and one saved report that can be cross-checked against
 * its stored transcript turn by turn. The surface also deletes
 * stored data — one session at a time, or all of it — behind
 * two-step confirms; reading history changes nothing about the
 * lesson selected or the session in progress. Dropped transcript
 * turns stay visible, marked as not evidence.
 */
export function HistoryPanel({ busy, onDataDeleted }: HistoryPanelProps) {
  const [open, setOpen] = useState(false);
  const [selectedSessionId, setSelectedSessionId] = useState<string | null>(null);
  const { listLoad, detailLoad, reloadList, openSession, closeSession } =
    useSessionHistory(open);
  const listView = historyListView(listLoad);

  // A deleted session's detail is dropped, never left cached, and
  // the list reloads so the surface shows exactly what remains.
  const handleSessionDeleted = (sessionId: string) => {
    if (selectedSessionId === sessionId) {
      setSelectedSessionId(null);
      closeSession();
    }
    reloadList();
    onDataDeleted?.();
  };

  const handleWipedAll = () => {
    setSelectedSessionId(null);
    closeSession();
    reloadList();
    onDataDeleted?.();
  };

  const deletion = useHistoryDeletion({
    onSessionDeleted: handleSessionDeleted,
    onWipedAll: handleWipedAll,
  });
  const resetDeletion = deletion.reset;

  useEffect(() => {
    if (busy && open) {
      setOpen(false);
      setSelectedSessionId(null);
      closeSession();
      resetDeletion();
    }
  }, [busy, open, closeSession, resetDeletion]);

  const pickSession = (sessionId: string) => {
    setSelectedSessionId(sessionId);
    openSession(sessionId);
  };

  const backToList = () => {
    setSelectedSessionId(null);
    closeSession();
  };

  const closePanel = () => {
    setOpen(false);
    setSelectedSessionId(null);
    closeSession();
    deletion.reset();
  };

  if (!open) {
    return (
      <section className="history-panel" aria-label="Lịch sử buổi đã luyện">
        <div className="history-head">
          <h2 className="lesson-title">Lịch sử buổi đã luyện</h2>
          <button
            type="button"
            className="dws-button"
            disabled={busy}
            aria-expanded={false}
            onClick={() => {
              deletion.reset();
              setOpen(true);
            }}
          >
            Mở lịch sử
          </button>
        </div>
        <p className="hint">
          {busy
            ? "Lịch sử tạm khóa khi một lượt đang chạy hoặc đang phát, và khi phản hồi của buổi vừa kết thúc đang hiện."
            : "Xem lại các buổi đã kết thúc và đã lưu trên máy này, kèm transcript và kết quả đánh giá của từng buổi."}
        </p>
      </section>
    );
  }

  return (
    <section className="history-panel" aria-label="Lịch sử buổi đã luyện">
      <div className="history-head">
        <h2 className="lesson-title">Lịch sử buổi đã luyện</h2>
        <button type="button" className="dws-button" aria-expanded={true} onClick={closePanel}>
          Đóng lịch sử
        </button>
      </div>
      <p className="hint history-note">{HISTORY_STORAGE_NOTE}</p>
      {deletion.notice !== null && (
        <p className="status-box status-box--success" role="status">
          {deletionNoticeText(deletion.notice)}
        </p>
      )}

      {detailLoad !== null ? (
        <>
          <p className="history-back-row">
            <button type="button" className="dws-button" onClick={backToList}>
              Tất cả buổi đã lưu
            </button>
          </p>
          {selectedSessionId !== null && (
            <SessionDeleteControls
              sessionId={selectedSessionId}
              state={deletion.sessionDelete}
              deleting={deletion.deleting}
              onAsk={deletion.askDelete}
              onCancel={deletion.cancelDelete}
              onConfirm={deletion.confirmDelete}
            />
          )}
          {detailLoad.kind === "loading" && (
            <p className="result-empty" role="status">
              Đang đọc buổi đã lưu trên máy…
            </p>
          )}
          {detailLoad.kind === "error" && (
            <div className="status-box status-box--error" role="alert">
              <p>{historyFailureInstruction(detailLoad.failure)}</p>
              {selectedSessionId !== null && (
                <button
                  type="button"
                  className="dws-button"
                  onClick={() => pickSession(selectedSessionId)}
                >
                  Thử đọc lại
                </button>
              )}
            </div>
          )}
          {detailLoad.kind === "loaded" && (
            <HistoryDetail record={detailLoad.record} />
          )}
        </>
      ) : listView.kind === "loading" ? (
        <p className="result-empty" role="status">
          Đang đọc lịch sử đã lưu trên máy…
        </p>
      ) : listView.kind === "empty" ? (
        <>
          <p className="status-box" role="status">
            Chưa có buổi nào được lưu trên máy này. Khi bạn kết thúc một buổi, báo cáo và
            transcript của buổi đó sẽ hiện tại đây để xem lại. {HISTORY_STORAGE_NOTE}
          </p>
          <WipeAllControls
            state={deletion.wipeAll}
            deleting={deletion.deleting}
            onArm={deletion.armWipe}
            onCancel={deletion.cancelWipe}
            onConfirm={deletion.confirmWipe}
          />
        </>
      ) : listView.kind === "error" ? (
        <div className="status-box status-box--error" role="alert">
          <p>{listView.message}</p>
          <button type="button" className="dws-button" onClick={reloadList}>
            Thử đọc lại
          </button>
        </div>
      ) : (
        <ul className="history-list">
          {listView.summaries.map((summary) => (
            <li key={summary.sessionId} className="history-list-item">
              <button
                type="button"
                className="history-item"
                disabled={deletion.deleting}
                onClick={() => pickSession(summary.sessionId)}
              >
                <span className="history-item-situation">{summary.situation}</span>
                <span className="history-item-goal">{summary.goal}</span>
                <span className="history-item-meta">
                  <time dateTime={summary.recordedAt}>{summary.recordedAt}</time>
                  {" · "}
                  {summary.sufficient
                    ? "Đủ bằng chứng để kết luận"
                    : "Chưa đủ bằng chứng để kết luận"}
                  {" · "}
                  {summary.turnCount} lượt
                  {summary.droppedTurnCount > 0 &&
                    ` · ${summary.droppedTurnCount} lượt bị loại`}
                  {summary.observationCount > 0 &&
                    ` · ${summary.observationCount} quan sát`}
                </span>
              </button>
              <SessionDeleteControls
                sessionId={summary.sessionId}
                state={deletion.sessionDelete}
                deleting={deletion.deleting}
                onAsk={deletion.askDelete}
                onCancel={deletion.cancelDelete}
                onConfirm={deletion.confirmDelete}
              />
            </li>
          ))}
        </ul>
      )}
      {detailLoad === null && listView.kind === "data" && (
        <WipeAllControls
          state={deletion.wipeAll}
          deleting={deletion.deleting}
          onArm={deletion.armWipe}
          onCancel={deletion.cancelWipe}
          onConfirm={deletion.confirmWipe}
        />
      )}
    </section>
  );
}

function deletionNoticeText(notice: DeletionNotice): string {
  switch (notice.kind) {
    case "session-deleted":
      return SESSION_DELETED_NOTICE;
    case "session-already-gone":
      return SESSION_ALREADY_GONE_NOTICE;
    case "wiped-all":
      return wipeAllNotice(notice.removed);
  }
}

interface SessionDeleteControlsProps {
  sessionId: string;
  state: SessionDeleteState;
  deleting: boolean;
  onAsk: (sessionId: string) => void;
  onCancel: () => void;
  onConfirm: () => void;
}

/**
 * The two-step delete for one session, inline where the session is
 * listed or opened: ask, then confirm with the scope spelled out.
 * While a deletion runs the controls lock; a failure stays on this
 * item, says it was not deleted, and offers the confirmed retry.
 */
function SessionDeleteControls({
  sessionId,
  state,
  deleting,
  onAsk,
  onCancel,
  onConfirm,
}: SessionDeleteControlsProps) {
  const mine =
    (state.kind === "confirming" ||
      state.kind === "pending" ||
      state.kind === "error") &&
    state.sessionId === sessionId
      ? state
      : null;
  if (mine === null) {
    return (
      <button
        type="button"
        className="dws-button dws-button--danger history-delete-button"
        disabled={deleting}
        onClick={() => onAsk(sessionId)}
      >
        Xóa buổi này
      </button>
    );
  }
  if (mine.kind === "pending") {
    return (
      <div className="status-box history-confirm" role="status" aria-busy="true">
        <p>Đang xóa buổi này trên máy…</p>
        <button type="button" className="dws-button dws-button--danger" disabled>
          Đang xóa…
        </button>
      </div>
    );
  }
  if (mine.kind === "error") {
    return (
      <div className="status-box status-box--error history-confirm" role="alert">
        <p>{deleteFailureInstruction(mine.failure, "session")}</p>
        <div className="history-delete-actions">
          <button type="button" className="dws-button dws-button--danger" onClick={onConfirm}>
            Thử xóa lại
          </button>
          <button type="button" className="dws-button" onClick={onCancel}>
            Để lại buổi này
          </button>
        </div>
      </div>
    );
  }
  return (
    <div className="status-box history-confirm" role="group" aria-label="Xác nhận xóa buổi này">
      <p>{DELETE_SESSION_CONFIRM_COPY}</p>
      <p className="hint">{DELETION_SCOPE_NOTE}</p>
      <div className="history-delete-actions">
        <button type="button" className="dws-button dws-button--danger" onClick={onConfirm}>
          Xóa hẳn buổi này
        </button>
        <button type="button" className="dws-button" onClick={onCancel}>
          Giữ lại buổi này
        </button>
      </div>
    </div>
  );
}

interface WipeAllControlsProps {
  state: WipeAllState;
  deleting: boolean;
  onArm: () => void;
  onCancel: () => void;
  onConfirm: () => void;
}

/**
 * Wiping everything stored needs a stronger confirm than one
 * session: the danger button arms first with the full scope spelled
 * out, and only a second press executes. A failure keeps the data
 * and says so, with the confirmed retry beside it.
 */
function WipeAllControls({ state, deleting, onArm, onCancel, onConfirm }: WipeAllControlsProps) {
  if (state.kind === "pending") {
    return (
      <div className="history-wipe" role="status" aria-busy="true">
        <p>Đang xóa toàn bộ dữ liệu học trên máy…</p>
        <button type="button" className="dws-button dws-button--danger" disabled>
          Đang xóa toàn bộ…
        </button>
      </div>
    );
  }
  if (state.kind === "error") {
    return (
      <div className="history-wipe status-box status-box--error" role="alert">
        <p>{deleteFailureInstruction(state.failure, "all")}</p>
        <div className="history-delete-actions">
          <button type="button" className="dws-button dws-button--danger" onClick={onConfirm}>
            Thử xóa lại
          </button>
          <button type="button" className="dws-button" onClick={onCancel}>
            Giữ lại dữ liệu
          </button>
        </div>
      </div>
    );
  }
  if (state.kind === "armed") {
    return (
      <div className="history-wipe status-box status-box--error history-confirm" role="alert">
        <p>{WIPE_ALL_CONFIRM_COPY}</p>
        <p className="hint">{DELETION_SCOPE_NOTE}</p>
        <div className="history-delete-actions">
          <button
            type="button"
            className="dws-button dws-button--danger"
            aria-pressed={true}
            onClick={onConfirm}
          >
            Nhấn lần nữa để xóa toàn bộ
          </button>
          <button type="button" className="dws-button" onClick={onCancel}>
            Giữ lại dữ liệu
          </button>
        </div>
      </div>
    );
  }
  return (
    <div className="history-wipe">
      <h3 className="feedback-heading">Xóa toàn bộ dữ liệu học</h3>
      <p className="hint">
        Xóa tất cả buổi đã lưu cùng transcript, kết quả đánh giá và các quan sát rút từ những
        buổi đó trên máy này.
      </p>
      <button
        type="button"
        className="dws-button dws-button--danger"
        disabled={deleting}
        onClick={onArm}
      >
        Xóa toàn bộ dữ liệu học
      </button>
    </div>
  );
}

type LoadedRecord = Parameters<typeof historyDetailView>[0];

function HistoryDetail({ record }: { record: LoadedRecord }) {
  const detail = historyDetailView(record);
  return (
    <div className="history-detail">
      <p className="history-detail-meta">
        <time dateTime={detail.recordedAt}>{detail.recordedAt}</time>
        {" · "}
        {detail.sufficient
          ? "Đủ bằng chứng để kết luận"
          : "Chưa đủ bằng chứng để kết luận"}
      </p>
      <p className="hint history-note">{HISTORY_STORAGE_NOTE}</p>
      <dl className="lesson-list">
        <div className="lesson-row">
          <dt className="lesson-term">Tình huống</dt>
          <dd className="lesson-detail">{detail.situation}</dd>
        </div>
        <div className="lesson-row">
          <dt className="lesson-term">Mục tiêu của buổi</dt>
          <dd className="lesson-detail">{detail.goal}</dd>
        </div>
      </dl>

      {detail.sufficient ? (
        <>
          <h3 className="feedback-heading">Từng phần của mục tiêu</h3>
          <ul className="feedback-elements">
            {detail.elements.map((element) => (
              <li className="feedback-element" key={element.id}>
                <span className="feedback-element-label">{element.label}</span>
                <span className="feedback-element-status">{element.statusLabel}</span>
                {element.quote !== undefined && (
                  <span className="feedback-element-quote" lang="en">
                    &ldquo;{element.quote}&rdquo;
                  </span>
                )}
              </li>
            ))}
          </ul>

          {detail.feedback.length > 0 && (
            <>
              <h3 className="feedback-heading">Nhận xét từ buổi này</h3>
              <ol className="feedback-list">
                {detail.feedback.map((item, index) => (
                  <li className="feedback-item" key={`${item.kind}-${item.turn}-${index}`}>
                    <p className="feedback-kind">
                      {item.kindLabel} · Lượt {item.turn}
                    </p>
                    <blockquote className="feedback-quote" lang="en">
                      &ldquo;{item.quote}&rdquo;
                    </blockquote>
                    <p className="feedback-why">{item.why}</p>
                    <p className="feedback-next">Luyện tiếp: {item.nextStep}</p>
                  </li>
                ))}
              </ol>
            </>
          )}
        </>
      ) : (
        <p className="status-box feedback-limits" role="status">
          Buổi này chưa có bằng chứng đáng tin nên lần lưu này không nhận xét gì về câu trả lời
          — thiếu bằng chứng không phải lỗi của bạn.
        </p>
      )}

      <h3 className="feedback-heading">Transcript của buổi</h3>
      <ol className="history-turns">
        {detail.turns.map((turn) => (
          <li
            className={`history-turn${turn.isDropped ? " history-turn--dropped" : ""}`}
            key={turn.turn}
          >
            <p className="feedback-kind">
              Lượt {turn.turn} · {turn.evidenceLabel}
            </p>
            <p className="history-turn-prompt">Ứng dụng đã nói: &ldquo;{turn.prompt}&rdquo;</p>
            <blockquote className="feedback-quote" lang="en">
              &ldquo;{turn.learner}&rdquo;
            </blockquote>
            {turn.hint !== undefined && (
              <p className="feedback-next" lang="en">
                Gợi ý đã đưa: &ldquo;{turn.hint}&rdquo;
              </p>
            )}
          </li>
        ))}
      </ol>

      {detail.observations.length > 0 && (
        <>
          <h3 className="feedback-heading">Quan sát từ buổi này</h3>
          <ul className="feedback-elements">
            {detail.observations.map((observation) => (
              <li className="feedback-element" key={observation.elementId}>
                <span className="feedback-element-label">{observation.elementLabel}</span>
                <span className="feedback-element-status">
                  {observation.outcomeLabel} · Lượt {observation.sourceTurn}
                </span>
                <span className="feedback-element-quote" lang="en">
                  &ldquo;{observation.quote}&rdquo;
                </span>
              </li>
            ))}
          </ul>
        </>
      )}

      {detail.limits.length > 0 && (
        <>
          <h3 className="feedback-heading">Giới hạn của buổi này</h3>
          <ul className="feedback-limits-list">
            {detail.limits.map((limit, index) => (
              <li key={index}>{limit}</li>
            ))}
          </ul>
        </>
      )}

      {detail.nextSteps.length > 0 && (
        <>
          <h3 className="feedback-heading">Bước luyện tiếp theo</h3>
          <ul className="feedback-steps">
            {detail.nextSteps.map((step, index) => (
              <li key={index}>{step}</li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}
