import { isPresentLesson, type ProposedLesson } from "./lesson.ts";

interface LessonPanelProps {
  lesson: ProposedLesson;
  options: readonly ProposedLesson[];
  selectedLessonId: string;
  /** Practice has begun this launch, so the lesson is fixed for the session. */
  locked: boolean;
  busy: boolean;
  processing: boolean;
  onSelect: (id: string) => void;
}

/**
 * The lesson shown before the learner speaks. While practice has not
 * begun, the learner can pick another lesson; situation, opening line,
 * goal and reason always describe the one selected lesson. Once a turn
 * is running the panel is read-only, and once practice has begun the
 * choice stays locked for the rest of the session.
 */
export function LessonPanel({
  lesson,
  options,
  selectedLessonId,
  locked,
  busy,
  processing,
  onSelect,
}: LessonPanelProps) {
  const present = isPresentLesson(lesson);
  return (
    <section
      className={`lesson-panel${busy ? " lesson-panel--busy" : ""}`}
      aria-label="Bài luyện đề xuất"
      aria-busy={processing}
    >
      <div className="lesson-panel-head">
        <h2 className="lesson-title">Bài luyện đề xuất</h2>
        <p className="lesson-head-note">Xem trước khi nói</p>
      </div>
      {present ? (
        <dl className="lesson-list">
          <div className="lesson-row">
            <dt className="lesson-term">Tình huống</dt>
            <dd className="lesson-detail">{lesson.situation}</dd>
          </div>
          <div className="lesson-row">
            <dt className="lesson-term">Câu mở đầu</dt>
            <dd className="lesson-detail lesson-opening" lang="en">
              &ldquo;{lesson.openingLine}&rdquo;
            </dd>
          </div>
          <div className="lesson-row">
            <dt className="lesson-term">Mục tiêu luyện</dt>
            <dd className="lesson-detail">{lesson.goal}</dd>
          </div>
          <div className="lesson-row">
            <dt className="lesson-term">Vì sao bài này</dt>
            <dd className="lesson-detail">{lesson.reason}</dd>
          </div>
        </dl>
      ) : (
        <p className="status-box lesson-empty" role="status">
          Chưa có bài luyện đề xuất cho buổi này. Bạn vẫn có thể giữ nút để nói như bình
          thường.
        </p>
      )}
      <fieldset
        className="lesson-options"
        aria-describedby={locked && !busy ? "lesson-locked-note" : undefined}
      >
        <legend className="lesson-options-legend">Đổi bài luyện</legend>
        <div className="lesson-options-list">
          {options.map((option) => (
            <span className="lesson-option" key={option.id}>
              <input
                className="lesson-option-input"
                type="radio"
                name="lesson-choice"
                id={`lesson-choice-${option.id}`}
                value={option.id}
                checked={option.id === selectedLessonId}
                disabled={locked}
                onChange={() => onSelect(option.id)}
              />
              <label className="lesson-option-label" htmlFor={`lesson-choice-${option.id}`}>
                {option.label}
              </label>
            </span>
          ))}
        </div>
      </fieldset>
      {busy && present && (
        <p className="hint lesson-busy-note">Bài đề xuất giữ nguyên trong lượt luyện này.</p>
      )}
      {locked && !busy && (
        <p className="hint lesson-busy-note" id="lesson-locked-note">
          Bạn đã bắt đầu buổi luyện với bài này nên không đổi bài giữa buổi. Muốn chọn bài
          khác, hãy kết thúc buổi, bắt đầu buổi mới rồi chọn trước khi nói.
        </p>
      )}
    </section>
  );
}
