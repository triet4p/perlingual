import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/**
 * IPC boundary to the Rust-owned microphone capture. The UI sends
 * press/release intents only; a finished hold's audio stays in Rust and the
 * UI receives turn-level facts (or a failure describing how to recover).
 */
export type CaptureFailureKind =
  | "permission_denied"
  | "no_device"
  | "device_disconnected"
  | "stream_error"
  | "empty_capture"
  | "already_capturing";

export interface CaptureFailure {
  kind: CaptureFailureKind;
  detail: string;
}

export interface StartedCapture {
  device_name: string;
  sample_rate: number;
  channels: number;
}

export interface TurnSummary {
  turn_id: number;
  sample_rate: number;
  channels: number;
  frames: number;
  duration_ms: number;
  peak_amplitude: number;
}

const FAILURE_INSTRUCTIONS: Record<CaptureFailureKind, string> = {
  permission_denied:
    "Micrô chưa được phép truy cập. Mở Cài đặt Windows → Quyền riêng tư & bảo mật → Micrô, " +
    "bật quyền truy cập micrô cho ứng dụng, rồi giữ nút để thử lại.",
  no_device:
    "Không tìm thấy mic khả dụng. Hãy kết nối mic (nếu dùng mic rời), mở Cài đặt Windows → " +
    "Hệ thống → Âm thanh → Đầu vào và chọn mic đang hoạt động, rồi thử lại.",
  device_disconnected:
    "Mic mất kết nối trong lúc ghi. Kiểm tra lại kết nối mic, hoặc chọn lại mic trong Cài đặt " +
    "Windows → Hệ thống → Âm thanh → Đầu vào, rồi giữ nút để thử lại.",
  stream_error:
    "Không dùng được mic. Hãy đóng các ứng dụng đang dùng mic, chọn lại mic trong Cài đặt " +
    "Windows → Hệ thống → Âm thanh → Đầu vào, rồi thử lại.",
  empty_capture:
    "Chưa thu được âm thanh nào. Hãy giữ nút, nói gần mic thật rõ, rồi thả nút để thử lại.",
  already_capturing: "Đang ghi âm. Hãy thả nút trước khi thử lại.",
};

/** Learner-facing recovery steps for a capture failure. */
export function failureInstruction(failure: CaptureFailure): string {
  const instruction = FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.stream_error;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isFailureKind(value: unknown): value is CaptureFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

export function parseFailure(error: unknown): CaptureFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    if (isFailureKind(kind)) {
      return { kind, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return { kind: "stream_error", detail: error instanceof Error ? error.message : String(error) };
}

export function startCapture(): Promise<StartedCapture> {
  return invoke<StartedCapture>("start_capture");
}

/** Ends the current hold; resolves to the turn summary, or null if nothing was captured. */
export function stopCapture(): Promise<TurnSummary | null> {
  return invoke<TurnSummary | null>("stop_capture");
}

/** Emitted by Rust when the device fails while a hold is in progress. */
export function onCaptureError(
  handler: (failure: CaptureFailure) => void,
): Promise<UnlistenFn> {
  return listen<CaptureFailure>("capture-error", (event) =>
    handler(parseFailure(event.payload)),
  );
}
