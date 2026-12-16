import { invoke } from "@tauri-apps/api/core";
import {
  parsePlaybackFailure,
  type PlaybackFailure,
  type StartedPlayback,
} from "./playback.ts";

/**
 * IPC boundary to the local speech stage. A generated reply text is handed
 * to the on-machine Kokoro model, which synthesizes it with a locally
 * installed English voice and sounds it through the same output playback
 * used by the test tone — audio samples never cross this boundary. Without
 * usable local model files it reports the problem instead of falling back
 * to a network service.
 */
export type SpeechFailureKind =
  | "model_missing"
  | "model_unloadable"
  | "empty_text"
  | "synthesis_failed";

export interface SpeechFailure {
  kind: SpeechFailureKind;
  detail: string;
}

const FAILURE_INSTRUCTIONS: Record<SpeechFailureKind, string> = {
  model_missing:
    "Chưa tìm thấy model giọng nói trên máy. Hãy tải file model_q8f16.onnx " +
    "(khoảng 86 MB) và file giọng af_bella.bin (khoảng 0,5 MB) rồi đặt cả hai vào " +
    "thư mục models/ ở thư mục gốc của ứng dụng — hoặc trỏ biến môi trường " +
    "PERLINGUAL_TTS_MODEL và PERLINGUAL_TTS_VOICE tới hai file đó — rồi giữ nút để " +
    "thử lại. Ứng dụng chỉ đọc lời đáp ngay trên máy này, không gửi văn bản lên mạng.",
  model_unloadable:
    "Model giọng nói có trên máy nhưng không nạp được (file có thể hỏng hoặc chưa " +
    "tải đầy đủ). Hãy tải lại model_q8f16.onnx (khoảng 86 MB) và af_bella.bin, đặt vào " +
    "thư mục models/ (hoặc chỉnh PERLINGUAL_TTS_MODEL / PERLINGUAL_TTS_VOICE), rồi giữ " +
    "nút để thử lại. Lời đáp của lượt vừa nói vẫn hiện trên màn hình.",
  empty_text:
    "Chưa có lời đáp nào để đọc. Hãy giữ nút, nói tiếng Anh gần mic thật rõ, rồi " +
    "thả nút để thử lại.",
  synthesis_failed:
    "Không đọc được lời đáp lần này. Hãy giữ nút và nói lại; nếu vẫn lỗi, hãy đóng " +
    "ứng dụng rồi mở lại và thử tiếp.",
};

/** Learner-facing recovery steps for a speech failure. */
export function speechFailureInstruction(failure: SpeechFailure): string {
  const instruction =
    FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.synthesis_failed;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isSpeechFailureKind(value: unknown): value is SpeechFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

const PLAYBACK_FAILURE_KINDS: Record<string, true> = {
  permission_denied: true,
  no_device: true,
  device_disconnected: true,
  stream_error: true,
  empty_audio: true,
  already_playing: true,
};

/**
 * When speaking failed at the playback stage (no usable output device),
 * returns that failure in playback terms; otherwise null, and the error is
 * a speech-stage failure for `parseSpeechFailure` to describe.
 */
export function playbackFailureFromSpeakError(error: unknown): PlaybackFailure | null {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    if (typeof kind === "string" && PLAYBACK_FAILURE_KINDS[kind] === true) {
      return parsePlaybackFailure(error);
    }
  }
  return null;
}

export function parseSpeechFailure(error: unknown): SpeechFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    if (isSpeechFailureKind(kind)) {
      return { kind, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return {
    kind: "synthesis_failed",
    detail: error instanceof Error ? error.message : String(error),
  };
}

/**
 * Reads a reply text aloud on this machine and reports once the output
 * device is sounding; completion arrives through the playback events.
 */
export function speakReply(text: string): Promise<StartedPlayback> {
  return invoke<StartedPlayback>("speak_reply", { text });
}
