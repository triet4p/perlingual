# S01-T08 A1 — structured diagnostic logging (Light, uncommitted)

## Outcome

One JSON line per hold-to-talk attempt, correlated by `turn_id` (and
`attempt` when capture never delivered one), with per-stage timings
(capture, STT, LLM, TTS, playback, release→first-audio,
release→finished) and, on failure, the failed stage + error kind plus
completed-stage timings. Records carry only ids, kinds, durations and
content lengths — never speech or reply text. Baseline recorded in
README without any speed PASS/FAIL.

## Changed files

- `src/diagnostics.ts` (new) — `TurnRecorder`: stage stamps, release /
  first-audio anchors, single-emit guard, `writeTurnDiagnostic`.
- `src/App.tsx` — recorder created per accepted press; stage timing
  marks in the turn chain; every failure path finalizes via its
  `show*Failure` handler; playback-finished finalizes success/stopped.
  Test-tone playback never creates or finalizes a turn record.
- `src-tauri/src/diagnostics.rs` (new) — `write_diagnostic_log` command:
  appends one validated single-line JSON entry to
  `PERLINGUAL_DIAGNOSTIC_LOG` (relative → cwd) or
  `<app_local_data>/logs/perlingual-diagnostic.jsonl`, mirrors to stderr.
- `src-tauri/src/lib.rs` — module + handler registration.
- `README.md` — diagnostic-log section (location, field/timing
  meanings, cold first turn) + recorded baseline.
- `CHANGELOG.md` — Unreleased entry.

## Verification (actually run)

- `npm run build` — tsc + vite pass.
- `LIBCLANG_PATH=.tmp/llvm/bin cargo test` — 50 passed, 6 ignored
  (48 prior + 2 new: single-line append, blank/multiline refusal).
  Note: plain `cargo test/build` in a fresh shell needs
  `LIBCLANG_PATH` and RC.EXE on PATH (Windows SDK) — inherited setup.
- Live conversational turns on the debug exe (cargo debug + Vite dev
  server :1420; plain debug exe uses devUrl) with
  `PERLINGUAL_DIAGNOSTIC_LOG=.tmp/t08-diagnostic-*.jsonl`, driven by
  real mouse holds while a mock utterance played speaker→mic:
  - Success (attempt 1, turn_id 1, `outcome=finished`):
    capture_ms 19366, stt_ms 16235, llm_ms 5926, tts_ms 8985,
    release_to_first_audio_ms 31212, playback_ms 2265,
    release_to_finished_ms 33476; lengths audio_ms 18660,
    transcript_chars 13, reply_chars 25, reply_audio_ms 2275.
  - Failure (Whisper model missing env):
    `failed_stage=stt`, `error_kind=model_missing`, capture_ms 19395
    completed, stt_ms 11, audio_ms 18660.
  - Also observed live: capture/empty_capture and stt/empty_transcript
    failure records. All 8 emitted lines parse as JSON with the v1
    schema and contain no speech/reply content (checked programmatically).
- Conditions: Windows 10.0.26300, i5-11320H, 16 GB RAM, debug build,
  local models ggml-small.en / Qwen2.5-1.5B Q4_K_M / Kokoro q8f16 +
  af_bella. Debug timings are baseline-only, not release expectations.

## Findings / limitations

- Acoustic speaker→mic pickup succeeded 1 of 4 full holds; the
  LLM-missing fault was therefore not isolated live (turns failed
  earlier at STT/empty_transcript) — the STT-fault record above covers
  the failed-turn criterion deterministically.
- UIA TogglePattern holds race the tap-release replay on debug build;
  real mouse holds were used instead. Harness scripts/logs/screenshots
  for these runs live in `.tmp/t08-*` (ignored scratch).
- Side effect to know: the reused hold harness overwrote
  `artifacts/sprint-1/turn-full-after.png` with a fresh screenshot from
  the successful run; left untouched for Main (no restore performed).
- No commit made (none authorized); working tree carries the change.
