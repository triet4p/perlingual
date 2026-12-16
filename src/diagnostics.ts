import { invoke } from "@tauri-apps/api/core";

/**
 * Structured per-turn diagnostic timing.
 *
 * One recorder lives for a single hold-to-talk attempt. The UI stamps the
 * moment each stage is entered and left as the turn moves through capture,
 * recognition, reply generation, speech synthesis, and playback; when the
 * turn ends — spoken to completion, stopped, or failed at a stage — the
 * recorder emits exactly one JSON line through the diagnostic log command.
 *
 * A record carries only identifiers, failure kinds, durations, and content
 * lengths (character counts). Speech and reply text never enter a record:
 * lengths describe how much was said, never what was said.
 *
 * Timing anchors, measured here in the UI:
 * - `capture_ms` is the hold itself, from press to release handling.
 * - `stt_ms`, `llm_ms`, and `tts_ms` span their stage call, from entry
 *   until it resolves or fails. `tts_ms` therefore includes opening the
 *   output device at the end of synthesis; the failure stage still names
 *   the playback step when the device, not synthesis, is what failed.
 * - `playback_ms` spans from the reply sounding (the speak call resolved)
 *   until playback finishes, stops, or errors.
 * - `release_to_first_audio_ms` and `release_to_finished_ms` anchor at the
 *   moment the hold ended, per the measurement notes.
 *
 * The first turn after launch includes one-time model loading inside the
 * stage that loads it; `attempt` (turns since launch) marks that turn so
 * its timings are never compared against warm turns. What is written here
 * is a baseline for later comparison, never a pass/fail speed gate.
 */
export type TurnStage = "capture" | "stt" | "llm" | "tts" | "playback";

export type TurnOutcome = "finished" | "failed" | "stopped";

export interface TurnTimings {
  capture_ms?: number;
  stt_ms?: number;
  llm_ms?: number;
  tts_ms?: number;
  playback_ms?: number;
  release_to_first_audio_ms?: number;
  release_to_finished_ms?: number;
}

export interface TurnLengths {
  audio_ms?: number;
  transcript_chars?: number;
  reply_chars?: number;
  reply_audio_ms?: number;
}

export interface TurnDiagnostic {
  schema: "perlingual.turn-diagnostic/v1";
  ended_at: string;
  attempt: number;
  turn_id: number | null;
  outcome: TurnOutcome;
  failed_stage: TurnStage | null;
  error_kind: string | null;
  timings_ms: TurnTimings;
  lengths: TurnLengths;
}

const TIMING_KEYS: Record<TurnStage, keyof TurnTimings> = {
  capture: "capture_ms",
  stt: "stt_ms",
  llm: "llm_ms",
  tts: "tts_ms",
  playback: "playback_ms",
};

/** Timing record for one hold-to-talk attempt; emits at most once. */
export class TurnRecorder {
  private timings: TurnTimings = {};
  private lengths: TurnLengths = {};
  private turnId: number | null = null;
  private pressAt: number;
  private releaseAt: number | null = null;
  private firstAudioAt: number | null = null;
  private stageStartedAt: number;
  private currentStage: TurnStage = "capture";
  private done = false;

  constructor(
    readonly attempt: number,
    pressAt: number = performance.now(),
  ) {
    this.pressAt = pressAt;
    this.stageStartedAt = pressAt;
  }

  /** Facts from the finished capture: the turn's id and how much audio it held. */
  setTurnInfo(turnId: number, audioMs: number): void {
    if (this.done) {
      return;
    }
    this.turnId = turnId;
    this.lengths.audio_ms = audioMs;
  }

  setTranscriptChars(chars: number): void {
    if (!this.done) {
      this.lengths.transcript_chars = chars;
    }
  }

  setReplyChars(chars: number): void {
    if (!this.done) {
      this.lengths.reply_chars = chars;
    }
  }

  /** Duration of the synthesized reply audio, as reported when it starts sounding. */
  setReplyAudioMs(durationMs: number): void {
    if (!this.done) {
      this.lengths.reply_audio_ms = durationMs;
    }
  }

  /** The hold ended: the capture stage is the press-to-release span. */
  markRelease(): void {
    if (this.done || this.releaseAt !== null) {
      return;
    }
    this.releaseAt = performance.now();
    this.timings.capture_ms = Math.round(this.releaseAt - this.pressAt);
  }

  beginStage(stage: TurnStage): void {
    if (this.done) {
      return;
    }
    this.currentStage = stage;
    this.stageStartedAt = performance.now();
  }

  endStage(stage: TurnStage): void {
    if (this.done) {
      return;
    }
    const key = TIMING_KEYS[stage];
    if (this.timings[key] === undefined) {
      this.timings[key] = Math.round(performance.now() - this.stageStartedAt);
    }
  }

  /** The output device is sounding the reply: first-audio anchors land here. */
  markFirstAudio(): void {
    if (this.done) {
      return;
    }
    const now = performance.now();
    this.firstAudioAt = now;
    this.currentStage = "playback";
    this.stageStartedAt = now;
    if (this.releaseAt !== null) {
      this.timings.release_to_first_audio_ms = Math.round(now - this.releaseAt);
    }
  }

  /**
   * The turn failed at `failedStage` with failure `kind`. The stage that
   * was running keeps its elapsed time (a speak call that failed opening
   * the output device still spent its time synthesizing), and stages
   * completed before it keep theirs.
   */
  fail(failedStage: TurnStage, kind: string): TurnDiagnostic | null {
    if (this.done) {
      return null;
    }
    this.done = true;
    const key = TIMING_KEYS[this.currentStage];
    if (this.timings[key] === undefined) {
      this.timings[key] = Math.round(performance.now() - this.stageStartedAt);
    }
    return this.build("failed", failedStage, kind);
  }

  /** The reply sounded to its end, or the learner stopped it. */
  finish(stopped: boolean): TurnDiagnostic | null {
    if (this.done) {
      return null;
    }
    this.done = true;
    const now = performance.now();
    if (this.firstAudioAt !== null) {
      this.timings.playback_ms = Math.round(now - this.firstAudioAt);
    }
    if (this.releaseAt !== null) {
      this.timings.release_to_finished_ms = Math.round(now - this.releaseAt);
    }
    return this.build(stopped ? "stopped" : "finished", null, null);
  }

  private build(
    outcome: TurnOutcome,
    failedStage: TurnStage | null,
    errorKind: string | null,
  ): TurnDiagnostic {
    return {
      schema: "perlingual.turn-diagnostic/v1",
      ended_at: new Date().toISOString(),
      attempt: this.attempt,
      turn_id: this.turnId,
      outcome,
      failed_stage: failedStage,
      error_kind: errorKind,
      timings_ms: this.timings,
      lengths: this.lengths,
    };
  }
}

/**
 * Appends one diagnostic record as a single JSON line in the log file.
 * Logging must never disturb a turn, so a failed write is dropped here;
 * the log file is a diagnostic aid, not part of the conversation.
 */
export function writeTurnDiagnostic(record: TurnDiagnostic): void {
  void invoke("write_diagnostic_log", { entry: JSON.stringify(record) }).catch(
    () => undefined,
  );
}
