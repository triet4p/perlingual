import { invoke } from "@tauri-apps/api/core";

/**
 * IPC boundary to local speech recognition. A finished hold's audio stays in
 * Rust; after release the UI asks for that turn to be transcribed on this
 * machine and receives the text (or a failure describing how to recover).
 * Recognition never calls a network service: without a usable local model it
 * reports the problem instead of falling back to the cloud.
 */
export type TranscriptionFailureKind =
  | "model_missing"
  | "model_unloadable"
  | "empty_transcript"
  | "no_capture"
  | "transcription_failed";

export interface TranscriptionFailure {
  kind: TranscriptionFailureKind;
  detail: string;
}

/** Speech recognized from one captured turn. */
export interface Transcript {
  turn_id: number;
  text: string;
}

const FAILURE_INSTRUCTIONS: Record<TranscriptionFailureKind, string> = {
  model_missing:
    "Chưa tìm thấy model nhận diện giọng nói trên máy. Hãy tải file ggml-small.en.bin " +
    "(khoảng 466 MB) rồi đặt vào thư mục models/ ở thư mục gốc của ứng dụng — hoặc trỏ " +
    "biến môi trường PERLINGUAL_WHISPER_MODEL tới file đó — rồi giữ nút để thử lại. " +
    "Ứng dụng chỉ nhận diện trên máy này, không gửi giọng nói lên mạng.",
  model_unloadable:
    "Model nhận diện giọng nói có trên máy nhưng không nạp được (file có thể hỏng hoặc " +
    "chưa tải đầy đủ). Hãy tải lại ggml-small.en.bin (khoảng 466 MB), đặt vào thư mục " +
    "models/, rồi giữ nút để thử lại.",
  empty_transcript:
    "Chưa nhận diện được lời nói trong đoạn thu vừa rồi. Hãy giữ nút, nói tiếng Anh " +
    "gần mic thật rõ, rồi thả nút để thử lại.",
  no_capture:
    "Chưa có đoạn thu nào để nhận diện. Hãy giữ nút, nói gần mic thật rõ, rồi thả nút " +
    "để thử lại.",
  transcription_failed:
    "Không nhận diện được giọng nói lần này. Hãy giữ nút và nói lại; nếu vẫn lỗi, hãy " +
    "đóng ứng dụng rồi mở lại và thử tiếp.",
};

/** Learner-facing recovery steps for a transcription failure. */
export function transcriptionFailureInstruction(failure: TranscriptionFailure): string {
  const instruction =
    FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.transcription_failed;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isFailureKind(value: unknown): value is TranscriptionFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

export function parseTranscriptionFailure(error: unknown): TranscriptionFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    if (isFailureKind(kind)) {
      return { kind, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return {
    kind: "transcription_failed",
    detail: error instanceof Error ? error.message : String(error),
  };
}

/** Transcribes the most recently captured turn on this machine. */
export function transcribeLastTurn(): Promise<Transcript> {
  return invoke<Transcript>("transcribe_last_turn");
}
