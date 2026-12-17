import { useEffect, useRef } from "react";
import type {
  ElementStatus,
  FeedbackKind,
  SessionAssessment,
} from "./assessment.ts";
import {
  sessionSaveInstruction,
  type SessionSaveState,
} from "./session-save.ts";

const KIND_LABELS: Record<FeedbackKind, string> = {
  strength: "Tự làm được không cần gợi ý",
  "hinted-progress": "Dùng được với gợi ý của ứng dụng",
  improve: "Đã có cơ hội và đã thử, phần này chưa có trong câu — điểm ưu tiên luyện thêm",
  naturalness: "Cách nói tự nhiên hơn trong tình huống này",
};

const STATUS_LABELS: Record<ElementStatus, string> = {
  unaided: "Tự làm được không cần gợi ý",
  hinted: "Dùng được với gợi ý của ứng dụng",
  tried: "Đã có cơ hội và đã thử, phần này chưa có trong câu",
  "no-opportunity": "Chưa có cơ hội trong buổi này",
  "insufficient-evidence": "Chưa đủ bằng chứng để kết luận",
};

interface SessionFeedbackProps {
  assessment: SessionAssessment;
  /** Saving progress of this finished session's stored record. */
  saveState: SessionSaveState | null;
  /** Whether a failed save can be re-attempted with the same record. */
  canRetrySave: boolean;
  /** Re-attempts saving the same finished record. */
  onRetrySave: () => void;
  /** Clears this session in memory and opens a fresh one. */
  onStartNewSession: () => void;
}

/**
 * End-of-session feedback for the session that just ended, presented in
 * place on the practice screen. Every concrete remark cites the
 * learner's own transcribed sentence from this session with its turn
 * number, so it can be checked against the transcript above. When the
 * assessment found too little trustworthy evidence it says so and
 * states its limits instead of inventing remarks. The finished
 * session is saved on this machine when it ends; the save state is
 * shown honestly here — saving, saved, or not saved with a retry —
 * and the learner can still read this feedback while a save fails.
 * Starting a new session discards this session's turns from memory;
 * a saved report stays on the machine and does not leak into the new
 * session.
 */
export function SessionFeedback({ assessment, saveState, canRetrySave, onRetrySave, onStartNewSession }: SessionFeedbackProps) {
  const titleRef = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    titleRef.current?.focus();
  }, []);

  return (
    <section
      className="feedback-panel"
      aria-label="Phản hồi cuối buổi"
      aria-labelledby="feedback-title"
    >
      <h2 className="result-title feedback-title" id="feedback-title" ref={titleRef} tabIndex={-1}>
        Phản hồi cuối buổi
      </h2>
      <p className="feedback-goal">
        Mục tiêu của buổi: {assessment.goal}
      </p>
      {assessment.sufficient ? (
        <>
          <h3 className="feedback-heading">Điều đã làm được và điểm cần luyện thêm</h3>
          {assessment.feedback.length > 0 ? (
            <ol className="feedback-list">
              {assessment.feedback.map((item, index) => (
                <li className="feedback-item" key={`${item.kind}-${item.turn}-${index}`}>
                  <p className="feedback-kind">
                    {KIND_LABELS[item.kind]} · Lượt {item.turn}
                  </p>
                  <blockquote className="feedback-quote" lang="en">
                    &ldquo;{item.quote}&rdquo;
                  </blockquote>
                  <p className="feedback-why">{item.why}</p>
                  <p className="feedback-next">Luyện tiếp: {item.nextStep}</p>
                </li>
              ))}
            </ol>
          ) : (
            <p className="result-empty">
              Các lượt đã ghi nhận chưa cho thấy nhận xét cụ thể nào trong buổi này.
            </p>
          )}
          <h3 className="feedback-heading">Từng phần của mục tiêu</h3>
          <ul className="feedback-elements">
            {assessment.elements.map((element) => (
              <li className="feedback-element" key={element.id}>
                <span className="feedback-element-label">{element.label}</span>
                <span className="feedback-element-status">{STATUS_LABELS[element.status]}</span>
                {element.quote !== undefined && (
                  <span className="feedback-element-quote" lang="en">
                    &ldquo;{element.quote}&rdquo;
                  </span>
                )}
              </li>
            ))}
          </ul>
        </>
      ) : (
        <p className="status-box feedback-limits" role="status">
          Buổi này chưa có bằng chứng đáng tin nên ứng dụng không nhận xét gì về câu trả lời
          của bạn — thiếu bằng chứng không phải lỗi của bạn. Phần giới hạn dưới đây cho biết vì
          sao và có thể thử lại như thế nào.
        </p>
      )}
      {assessment.limits.length > 0 && (
        <>
          <h3 className="feedback-heading">Giới hạn của buổi này</h3>
          <ul className="feedback-limits-list">
            {assessment.limits.map((limit, index) => (
              <li key={index}>{limit}</li>
            ))}
          </ul>
        </>
      )}
      {assessment.nextSteps.length > 0 && (
        <>
          <h3 className="feedback-heading">Bước luyện tiếp theo</h3>
          <ul className="feedback-steps">
            {assessment.nextSteps.map((step, index) => (
              <li key={index}>{step}</li>
            ))}
          </ul>
        </>
      )}
      {saveState?.kind === "saving" && (
        <p className="feedback-save" role="status">
          Đang lưu buổi này trên máy…
        </p>
      )}
      {saveState?.kind === "saved" && (
        <p className="feedback-save" role="status">
          Đã lưu buổi này trên máy.
        </p>
      )}
      {saveState?.kind === "failed" && (
        <div className="feedback-save" role="alert">
          <p>Chưa lưu được buổi này trên máy. {sessionSaveInstruction(saveState.failure)}</p>
          {canRetrySave && (
            <button type="button" className="dws-button" onClick={onRetrySave}>
              Thử lưu lại
            </button>
          )}
        </div>
      )}
      <div className="feedback-actions">
        <button
          type="button"
          className="dws-button dws-button--primary"
          disabled={saveState?.kind === "saving"}
          onClick={onStartNewSession}
        >
          Bắt đầu buổi mới
        </button>
        <p className="hint">
          Bắt đầu buổi mới sẽ xóa các lượt của buổi vừa kết thúc khỏi bộ nhớ và mở lại phần chọn
          bài; buổi cũ không lẫn vào buổi mới, còn báo cáo đã lưu vẫn nằm trên máy.
        </p>
      </div>
    </section>
  );
}
