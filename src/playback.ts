import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/**
 * IPC boundary to the Rust-owned output playback. The UI sends
 * play/stop intents only; audio samples stay in Rust and the UI receives
 * turn-level state: when playback actually starts sounding, when its
 * samples are fully consumed (finished), or a failure describing how to
 * recover the output device.
 */
export type PlaybackFailureKind =
  | "permission_denied"
  | "no_device"
  | "device_disconnected"
  | "stream_error"
  | "empty_audio"
  | "already_playing";

export interface PlaybackFailure {
  kind: PlaybackFailureKind;
  detail: string;
  playback_id?: number;
}

/** Facts reported once the output device is actually sounding. */
export interface StartedPlayback {
  playback_id: number;
  device_name: string;
  sample_rate: number;
  channels: number;
  duration_ms: number;
}

/** Terminal facts for a playback that is no longer sounding. */
export interface FinishedPlayback extends StartedPlayback {
  /** True when the learner stopped playback before it ran to the end. */
  stopped: boolean;
}

export type PlaybackStatus = "idle" | "playing" | "finished" | "error";

export interface PlaybackSnapshot {
  status: PlaybackStatus;
  playback_id: number | null;
  device_name: string | null;
  sample_rate: number;
  channels: number;
  duration_ms: number;
}

const FAILURE_INSTRUCTIONS: Record<PlaybackFailureKind, string> = {
  permission_denied:
    "Chưa dùng được thiết bị đầu ra. Mở Cài đặt Windows → Hệ thống → Âm thanh, " +
    "kiểm tra thiết bị đầu ra đang chọn có hoạt động không, rồi thử phát lại.",
  no_device:
    "Không tìm thấy thiết bị đầu ra khả dụng. Hãy kết nối loa hoặc tai nghe, mở Cài đặt " +
    "Windows → Hệ thống → Âm thanh → Đầu ra và chọn thiết bị đang hoạt động, rồi thử lại.",
  device_disconnected:
    "Thiết bị đầu ra mất kết nối trong lúc phát. Hãy kiểm tra lại kết nối loa/tai nghe " +
    "(kể cả Bluetooth), hoặc chọn lại thiết bị trong Cài đặt Windows → Hệ thống → Âm thanh " +
    "→ Đầu ra, rồi thử phát lại.",
  stream_error:
    "Không phát được âm thanh qua thiết bị đầu ra. Hãy chọn lại thiết bị trong Cài đặt " +
    "Windows → Hệ thống → Âm thanh → Đầu ra, đóng các ứng dụng đang chiếm thiết bị, rồi thử lại.",
  empty_audio: "Chưa có âm thanh nào để phát. Hãy thử phát lại.",
  already_playing: "Đang phát âm thanh. Hãy đợi phát xong hoặc bấm Dừng phát trước khi thử lại.",
};

/** Learner-facing recovery steps for a playback failure. */
export function playbackFailureInstruction(failure: PlaybackFailure): string {
  const instruction =
    FAILURE_INSTRUCTIONS[failure.kind] ?? FAILURE_INSTRUCTIONS.stream_error;
  const detail = failure.detail.trim();
  return detail && !instruction.includes(detail) ? `${instruction} (${detail})` : instruction;
}

function isFailureKind(value: unknown): value is PlaybackFailureKind {
  return typeof value === "string" && value in FAILURE_INSTRUCTIONS;
}

export function parsePlaybackFailure(error: unknown): PlaybackFailure {
  if (typeof error === "object" && error !== null && "kind" in error) {
    const kind: unknown = error.kind;
    const detail: unknown = "detail" in error ? error.detail : undefined;
    const playbackId: unknown = "playback_id" in error ? error.playback_id : undefined;
    if (isFailureKind(kind)) {
      return {
        kind,
        detail: typeof detail === "string" ? detail : "",
        playback_id: typeof playbackId === "number" ? playbackId : undefined,
      };
    }
  }
  return {
    kind: "stream_error",
    detail: error instanceof Error ? error.message : String(error),
  };
}

/** Plays the test tone through the default output device. */
export function playTestTone(): Promise<StartedPlayback> {
  return invoke<StartedPlayback>("play_test_tone");
}

/** Stops sounding now and reports the resulting playback state. */
export function stopPlayback(): Promise<PlaybackSnapshot> {
  return invoke<PlaybackSnapshot>("stop_playback");
}

/** Current playback state: playing, finished, ended in error, or idle. */
export function playbackState(): Promise<PlaybackSnapshot> {
  return invoke<PlaybackSnapshot>("playback_state");
}

/** Emitted by Rust once the output device is actually sounding. */
export function onPlaybackStarted(
  handler: (started: StartedPlayback) => void,
): Promise<UnlistenFn> {
  return listen<StartedPlayback>("playback-started", (event) => handler(event.payload));
}

/** Emitted by Rust when a playback's samples run out, or it is stopped. */
export function onPlaybackFinished(
  handler: (finished: FinishedPlayback) => void,
): Promise<UnlistenFn> {
  return listen<FinishedPlayback>("playback-finished", (event) => handler(event.payload));
}

/** Emitted by Rust when the output device fails during playback. */
export function onPlaybackError(
  handler: (failure: PlaybackFailure) => void,
): Promise<UnlistenFn> {
  return listen<PlaybackFailure>("playback-error", (event) =>
    handler(parsePlaybackFailure(event.payload)),
  );
}
