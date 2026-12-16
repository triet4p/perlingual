import { invoke } from "@tauri-apps/api/core";

/**
 * IPC boundary to the local reply model. A recognized transcript is handed to
 * the on-machine model, which returns a short English text reply (or a
 * failure describing how to recover). Reply generation never calls a network
 * service: without a usable local model it reports the problem instead of
 * falling back to the cloud.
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

/** English reply generated on this machine for one spoken turn. */
export interface Reply {
  text: string;
}

const FAILURE_INSTRUCTIONS: Record<ReplyFailureKind, string> = {
  model_missing:
    "Chưa tìm thấy model sinh lời đáp trên máy. Hãy tải file " +
    "qwen2.5-1.5b-instruct-q4_k_m.gguf (khoảng 1,12 GB) rồi đặt vào thư mục models/ " +
    "ở thư mục gốc của ứng dụng — hoặc trỏ biến môi trường PERLINGUAL_LLM_MODEL tới " +
    "file đó — rồi giữ nút để thử lại. Ứng dụng chỉ sinh lời đáp trên máy này, không " +
    "gửi lời nói lên mạng.",
  model_unloadable:
    "Model sinh lời đáp có trên máy nhưng không nạp được (file có thể hỏng hoặc chưa " +
    "tải đầy đủ). Hãy tải lại qwen2.5-1.5b-instruct-q4_k_m.gguf (khoảng 1,12 GB), đặt " +
    "vào thư mục models/, rồi giữ nút để thử lại.",
  empty_transcript:
    "Chưa nhận diện được lời nói trong đoạn thu vừa rồi. Hãy giữ nút, nói tiếng Anh " +
    "gần mic thật rõ, rồi thả nút để thử lại.",
  generation_failed:
    "Không sinh được lời đáp lần này. Hãy giữ nút và nói lại; nếu vẫn lỗi, hãy đóng " +
    "ứng dụng rồi mở lại và thử tiếp.",
};

/** Learner-facing recovery steps for a reply failure. */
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

/** Generates a short English reply to a recognized transcript on this machine. */
export function replyToTranscript(transcript: string): Promise<Reply> {
  return invoke<Reply>("reply_to_transcript", { transcript });
}
