import { useEffect, useRef } from "react";
import type {
  ElementStatus,
  FeedbackKind,
  SessionAssessment,
} from "./assessment.ts";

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
  /** Clears this session in memory and opens a fresh one. */
  onStartNewSession: () => void;
}

/**
 * End-of-session feedback for the session that just ended, presented in
 * place on the practice screen — no separate page, no stored report.
 * Every concrete remark cites the learner's own transcribed sentence
 * from this session with its turn number, so it can be checked against
 * the transcript above. When the assessment found too little
 * trustworthy evidence it says so and states its limits instead of
 * inventing remarks. Starting a new session discards this session's
 * turns; nothing here is written to disk or to the diagnostic log.
 */
export function SessionFeedback({ assessment, onStartNewSession }: SessionFeedbackProps) {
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
      <div className="feedback-actions">
        <button
          type="button"
          className="dws-button dws-button--primary"
          onClick={onStartNewSession}
        >
          Bắt đầu buổi mới
        </button>
        <p className="hint">
          Bắt đầu buổi mới sẽ xóa các lượt của buổi vừa kết thúc khỏi bộ nhớ và mở lại phần chọn
          bài; buổi cũ không lẫn vào buổi mới và không có lịch sử học nào được lưu.
        </p>
      </div>
    </section>
  );
}
