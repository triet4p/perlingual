import { invoke } from "@tauri-apps/api/core";

/**
 * IPC boundary to the local follow-up model. The selected lesson, the
 * successful exchanges so far this session, and one recognized transcript
 * are handed to the on-machine model, which returns the next short English
 * follow-up question (or a failure describing how to recover). Generation
 * never calls a network service: without a usable local model it reports
 * the problem instead of falling back to the cloud. The caller records an
 * exchange only after a question was generated, so an empty or failed turn
 * never becomes part of the conversation.
 */
export type ReplyFailureKind =
  | "model_missing"
  | "model_unloadable"
  | "empty_transcript"
  | "generation_failed";

export interface ReplyFailure {
  kind: ReplyFailureKind;
  detail: string;
}

/** The lesson driving this session: situation, opening line and goal of the one selected lesson. */
export interface LessonContext {
  situation: string;
  openingLine: string;
  goal: string;
}

/** One completed exchange: what the learner said and the follow-up question it drew. */
export interface ConversationTurn {
  learner: string;
  question: string;
}

/** English follow-up question generated on this machine for the latest spoken turn. */
export interface FollowUp {
  text: string;
}

const FAILURE_INSTRUCTIONS: Record<ReplyFailureKind, string> = {
  model_missing:
    "Chưa tìm thấy model sinh câu hỏi nối tiếp trên máy. Hãy tải file " +
    "qwen2.5-1.5b-instruct-q4_k_m.gguf (khoảng 1,12 GB) rồi đặt vào thư mục models/ " +
    "ở thư mục gốc của ứng dụng — hoặc trỏ biến môi trường PERLINGUAL_LLM_MODEL tới " +
    "file đó — rồi giữ nút để thử lại. Ứng dụng chỉ sinh câu hỏi trên máy này, không " +
    "gửi lời nói lên mạng.",
  model_unloadable:
    "Model sinh câu hỏi nối tiếp có trên máy nhưng không nạp được (file có thể hỏng hoặc chưa " +
    "tải đầy đủ). Hãy tải lại qwen2.5-1.5b-instruct-q4_k_m.gguf (khoảng 1,12 GB), đặt " +
    "vào thư mục models/, rồi giữ nút để thử lại.",
  empty_transcript:
    "Chưa nhận diện được lời nói trong đoạn thu vừa rồi. Hãy giữ nút, nói tiếng Anh " +
    "gần mic thật rõ, rồi thả nút để thử lại.",
  generation_failed:
    "Không sinh được câu hỏi nối tiếp lần này. Hãy giữ nút và nói lại; nếu vẫn lỗi, hãy đóng " +
    "ứng dụng rồi mở lại và thử tiếp.",
};

/** Learner-facing recovery steps for a follow-up failure. */
export function replyFailureInstruction(failure: ReplyFailure): string {
  const instruction =
    FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.generation_failed;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isFailureKind(value: unknown): value is ReplyFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

export function parseReplyFailure(error: unknown): ReplyFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    if (isFailureKind(kind)) {
      return { kind, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return {
    kind: "generation_failed",
    detail: error instanceof Error ? error.message : String(error),
  };
}

/**
 * Asks for the next follow-up question: guided by the selected lesson and
 * the exchanges so far, and using a detail from the latest transcript.
 */
export function askFollowUp(
  lesson: LessonContext,
  history: readonly ConversationTurn[],
  transcript: string,
): Promise<FollowUp> {
  return invoke<FollowUp>("ask_follow_up", {
    lesson,
    history: [...history],
    transcript,
  });
}
