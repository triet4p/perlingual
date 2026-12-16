# Task Result: S01-T07

**Sprint:** Sprint 01
**Task and acceptance criterion:** S01-T07 — one complete offline PTT turn orchestration (capture → STT → LLM → TTS → playback) with turn status idle/listening/processing/speaking/error, no second turn while processing/speaking, empty/blank capture never calls later stages, no cloud fallback, guided recovery for mic/model/output errors and a fresh turn after recovery; plus carried-forward live verifications (a) mic denied/disconnected mid-capture, (b) output-device removal, (c) UI missing/corrupt-model guidance for STT/LLM/TTS.
**Attempt:** A1 (round 1); A2 correction (round 2, agent S01T07FixR2 — see "Round-2 correction" below)
**Review cycle / round:** RV1 / 2 (resubmission after round-1 changes_requested)
**Criterion reference:** docs/sprint-plans/sprint-1.md, S01-T07 and the agreed requirements above it.

## Worker Result

*Worker-owned information only. Main does not fill or transcribe this record.*

### Route

- **Workflow and required gates:** `full`; independent evidence review cycle RV1 (round 1 of 2 default), then a separate fresh operator checkpoint on the exact reviewed snapshot. No worker commit.
- **Task family and assignment basis:** dispatch D09 (parent ROOT); Full-route integration task on top of uncommitted S01-T01–T06.
- **Assigned role:** `worker`
- **Selection reason:** assigned by Main.
- **Relevant history refs:** artifacts/sprint-1/state/s01-t07-a1.md (Main supervision note); prior stage evidence in the sprint plan entries for S01-T02–T06.

### Outcome

- **Status:** `ready_for_review`
- **Observable result:** The end-to-end offline turn is wired and guarded in the existing chain (Rust capture → whisper STT → llama.cpp reply → Kokoro TTS → cpal playback, driven from `src/App.tsx`). This attempt hardened the turn state machine in `App.tsx` and verified the whole matrix live on Windows with the release exe:
  - One shared failure display: a new stage failure replaces the previous stage's guidance (`clearFailures()`), so the screen never shows recovery steps for two stages at once.
  - No stuck "listening": when `stop_capture` returns null (hold already ended), status returns listening → idle instead of leaving the pill on "Đang nghe…".
  - `beginCapture` also refuses while a test-tone playback is starting (`playbackBusyRef`) and clears playback notice/failure + reply-speech marker from the previous turn.
  - `playTone` refuses while capturing or transitioning; a playback failure resets the spoken-reply marker so a later test-tone finish cannot announce "đọc xong lời đáp" for the wrong playback.
  - Existing per-stage guards verified in code and live: Rust `finish_capture` rejects empty/all-zero holds (`empty_capture`) before any turn is delivered; transcription consumes the turn and rejects empty results; reply rejects blank transcripts before model resolution; speech rejects blank text before synthesis; each stage resolves its model per attempt (no cached failure), enabling in-process recovery.
  - No cloud fallback: no `fetch`/http/reqwest in `src/` or `src-tauri/src` (grep: only doc comments mention "cloud"); CSP `connect-src 'self' ipc:` (+ localhost dev only); the running app process had zero TCP connections (`Get-NetTCPConnection` found none for its PID).
- **Remaining criteria/blocker:** Items (a) and (b) could not be exercised live in this session (see Limitations); TTS-stage in-process recovery completion was acoustics-blocked in the GUI (substitute evidence listed). Everything else passed live.
- **Changed files:**
  - `src/App.tsx` — turn-state hardening described above (491 → 535 lines in round 1; 535 → 554 in the round-2 correction below).
  - `README.md` — new end-to-end turn section.
  - `CHANGELOG.md` — Unreleased entry for the complete offline turn.
  - `artifacts/sprint-1/turn-*.png` — GUI evidence screenshots (21 retained; 1.9 MB lock-screen captures deleted).

### Round-2 correction (RV1 round 2, attempt A2)

Reviewer report `artifacts/sprint-1/reviews/S01-T07-RV1.md` round 1 returned **changes_requested** with three findings. Corrections (code fix by S01T07Turn, verified and handed over; A2 re-verified, retained the screenshot, clarified the log, and resubmits):

1. **MEDIUM — release during start dropped (fixed in `src/App.tsx`, 535 → 554 lines).** `startingRef` now marks the `await startCapture()` window; `endCapture` called during that window records `releasePendingRef` instead of returning on the transition guard, and `beginCapture` replays `endCapture()` after the `finally` clears the guards when capture actually started. Pointer-up, pointer-cancel, key-up and window-blur all route through `endCapture`, so both pointer and keyboard paths are covered (handlers audited in source). Regression evidence (driven check, rerun by A2): a UIA toggle dispatches the down/up pair together, so the release lands inside the start window; the pill settles to `error` with empty-capture guidance and never sticks on listening — `.tmp/tap-race-r2.log` (`RESULT stuck-listening-after-release: False`), consistent with the peer's `.tmp/turn-tap-fix.log` Tap pass. Consequential harness finding: the round-1 toggle-driven holds only worked because the paired pointerup was dropped; post-fix a toggle "hold" correctly ends immediately as a tap (`.tmp/turn-full-r2.log`), so the Full rerun below used a real sustained mouse hold.
2. **LOW — cited screenshot not retained (regenerated and retained).** `turn-full-after.png` had been deleted with the lock-screen captures. It was regenerated post-fix by a real mouse-hold Full GUI run (`.tmp/full-hold-r2.ps1`, log `.tmp/turn-full-r2c.log`): listening during the hold → processing after release → speaking → idle, second press during processing refused, transcript and reply present. The retained `artifacts/sprint-1/turn-full-after.png` (sha256 `43145d0b5e044d7693471dc1975f93bebbcb4727ba1214ebf7008e7fa598ce18`) shows the idle pill, the finished spoken-reply notice on Speakers (1.7 s), and capture meta (18.6 s). Honest run notes: the script's `finished=False` field is its 30 s poll deadline expiring during speaking — the pill sequence in the log plus the screenshot's finished notice are the completion evidence; the first regenerated attempt (`.tmp/turn-full-r2b.log`) ended in `empty_transcript` at 30% peak pickup (acoustic variability), and the retry succeeded.
3. **LOW — misleading mic-denied log line (clarified).** A correction note is appended to `.tmp/turn-turn-mic-denied.log`: its `RESULT denied-guidance=True` line is a harness mislabel (the marker matched standing hint text while the pill was processing and the captured turn was delivered, 1.1 s at 34% peak) and must not be read as denied-path proof; the correct reading is "not exercised (inconclusive)". The harness `MicDenied` marker is replaced: denied proof now requires the permission-denied guidance text with error pill and no captured-turn meta, reports `mic-denied-path-exercised`, and prints an explicit NOTE when inconclusive. Limitations (a) below is tied to that log line.

Re-verification in round 2 (A2): `npm run build` PASS; `cargo test` **48 passed, 0 failed, 6 ignored**; tap-race rerun PASS; Full mouse-hold rerun PASS (above). `README.md`/`CHANGELOG.md` unchanged this round (hashes below remain valid).

### Verification

- **Command or scenario and observed result:**
  - `npm run build` — passes (tsc + vite).
  - `cargo test` (src-tauri, LIBCLANG_PATH=.tmp/llvm/bin) — **48 passed, 0 failed, 6 ignored**.
  - Release exe built with `npm run tauri -- build --no-bundle` and launched standalone (embedded frontend; the `cargo build` variant loads the dev URL, and the exe needs the ggml/llama DLLs copied beside it from `target/debug/` — pre-existing packaging gap, see Limitations).
  - Backend live mocks (`cargo test --ignored`, real models/devices):
    - STT mock wav → exact transcript "Hello, this is a short English listening test. The weather today is sunny and warm, and we are going for a walk in the park." PASS.
    - Silence mock wav → `empty_transcript` as expected PASS (blank audio stops before LLM/TTS).
    - LLM mock transcript → "That sounds like a nice day for a walk! Enjoy your park adventure!" (2 runs) PASS.
    - TTS synth mock → 4.62 s audio, RMS 0.0766 PASS; speak-through-device → first audio 4178 ms, played 4625 ms on Speakers (Realtek), finished PASS.
    - Capture live (tones through speakers → mic) PASS; playback live test-tone play-to-finish + replay PASS.
  - GUI live matrix (release exe, mock speech played through speakers while holding PTT — mouse when unlocked, UIA TogglePattern on the aria-pressed PTT button when the session was locked; logs in `.tmp/turn-*.log`):
    - **Full turn PASS** (`.tmp/turn-full3.log`, screenshots `turn-full-{before,mid,after}.png`): listening (Mic meta) → processing → speaking; second-press attempt during processing refused (pill never returned to listening); transcript text and reply text replaced placeholders; reply spoken 3.6 s on Speakers; finished notice shown; back to idle. Acoustic transcript wording varies per run ("[MUSIC]", "(crowd talking)") because the mock voice reaches the mic through the room; the LLM answered that text and TTS spoke the reply, proving the chain. Exact-word STT is proven by the mock-file test above.
    - **Tap/empty PASS** (`.tmp/turn-turn-empty.log`): short quiet hold → processing → error with empty-guidance; reply placeholder intact (no downstream call).
    - **Whisper missing PASS + in-process recovery PASS** (`.tmp/turn-turn-whisper-missing3.log`): guidance names `ggml-small.en.bin` + `PERLINGUAL_WHISPER_MODEL`, error pill; after placing the real model at the env target, a fresh hold completed processing → speaking → idle with finished notice.
    - **Whisper corrupt PASS** (`.tmp/turn-turn-whisper-corrupt.log`): unloadable guidance (missing-wording=False), error pill.
    - **LLM missing PASS + recovery PASS** (`.tmp/turn-turn-llm-missing.log`, `turn-llm-missing-fault.png`): guidance names the GGUF + `PERLINGUAL_LLM_MODEL`, transcript kept on screen ("[background noise]"), no reply; after placing the model, fresh hold completed to idle.
    - **LLM corrupt PASS** (`.tmp/turn-turn-llm-corrupt.log`): unloadable guidance, error pill.
    - **TTS missing fault PASS** (`.tmp/turn-turn-tts-missing2.log` attempt 1): guidance names `model_q8f16.onnx` + `af_bella.bin` + `PERLINGUAL_TTS_MODEL`/`PERLINGUAL_TTS_VOICE`, missing wording. Recovery-completion holds were acoustics-blocked (empty_transcript at 12–21% peak across 6 attempts in two runs) — see Limitations for substitutes.
    - **TTS corrupt PASS** (`.tmp/turn-turn-tts-corrupt.log`): fault guidance seen, missing-wording=False.
- **Regression test:** No new permanent test: the frontend has no test harness and the state-machine fixes are component-level; the Rust guard contracts are already covered by the 48 unit tests (classify/error-kind, empty capture/transcript, missing-vs-corrupt per stage, simulated no-output-device). GUI behavior was verified live instead (above).
- **Limitations:**
  - **(a) Mic denied/disconnected live — untestable this session.** Per-app and global HKCU ConsentStore mic Deny (the reversible registry route, restored to Allow and verified after) did not block WASAPI capture on this Windows build (capture delivered normally under both). The machine has a single built-in mic array and this session is not admin, so the endpoint cannot be disabled/removed to simulate denial/disconnect. Substitute evidence: capture classify unit tests (access-denied → `permission_denied`, invalidated → `device_disconnected`, not-found → `no_device`, `DeviceNotAvailable` variants) and the `capture-error` event → error pill + `endCapture` path (code-reviewed; exercised indirectly when toggles desynced during harness development). The `RESULT denied-guidance=True` line in `.tmp/turn-turn-mic-denied.log` is a harness mislabel, not proof of the denied path (see the round-2 correction note appended to that log and finding 3 above).
  - **(b) Output-device removal live — untestable this session.** Single built-in speaker endpoint, no admin to disable it. Substitute evidence: playback unit tests including `start_without_output_device_is_guided_error_and_stays_idle` (simulated None device), stream-error → `device_disconnected` classification tests, live playback start/finish/stop and speak-through-device mock; `speak_reply` playback failures map back through `playbackFailureFromSpeakError` to the playback guidance.
  - **TTS in-process recovery completion (GUI) — acoustics-blocked.** The recovery holds themselves transcribed nothing usable (empty_transcript guidance, correct behavior), so a completed spoken turn immediately after placing the TTS model was not captured. Substitutes: TTS fault guidance PASS (above); per-attempt model resolution is the same mechanism proven in-process for whisper and LLM; full-chain TTS completion GUI-proven in the Full, Whisper-recovery, and LLM-recovery turns; backend speak-through-device mock PASS.
  - **Live human speech — not available in this session.** Mock voice (System.Speech Zira/David wav, gain-boosted) played through speakers is the capture source; exact transcript wording from that acoustic path varies, while file-fed STT is exact (mock test).
  - **Session locking:** the Windows session locked intermittently (LogonUI) during verification; mouse input then goes to the secure desktop. Affected runs were redriven via UIA TogglePattern (InvokePattern is unsupported on this WebView2 button — only Toggle/ScrollItem are exposed). Screenshots taken under lock are lock-screen pixels and were deleted; UIA text logs are the evidence for those runs.
  - **Packaging note (pre-existing, Sprint 04 scope):** `cargo build`/tauri `--no-bundle` release exe needs `llama.dll`/`ggml*.dll` beside it (the build script copies them only to `target/debug/`); verification copied them from the debug output. Not changed here (runtime/packaging out of scope).
  - **Incident (contained):** an early harness version copied corrupt-test content over a recovery hardlink, truncating the real whisper and LLM model files to 24 bytes. Detected the same session, batch killed, harness fixed (unlink-before-write + size guard), both models re-downloaded from the README URLs and SHA256-verified (whisper `c6138d6d…`, LLM `6a1a2eb6…`); TTS models untouched; final hashes re-verified after every subsequent mode.
- **Targets versus observations:** No numeric timing gate in this criterion (timings are Sprint 01 measurement notes for the following task). Observed live (release build, this machine): full GUI turn ≈9.5 s capture; TTS first-audio 4178 ms in the backend speak mock; reply spoken segment 3.6 s in the GUI full turn.

### Commit Status

- **Authorization:** not authorized (Full route; worker never commits).
- **Result:** not attempted. Candidate snapshot (uncommitted working tree on top of S01-T01–T06):
  - `src/App.tsx` sha256 `f2d5908497c3ddfdbc60620d7b928f91148ce222179f66d013b5177104306e68` (554 lines)
  - `artifacts/sprint-1/turn-full-after.png` sha256 `43145d0b5e044d7693471dc1975f93bebbcb4727ba1214ebf7008e7fa598ce18` (regenerated post-fix, retained)
  - `README.md` sha256 `86faece51170f255431543d9d35ea551953d357830b0aa142f176a523492a330`
  - `CHANGELOG.md` sha256 `d2745a08fa1415eb3a577618f2e302997b4698b4345211b9ca4b770919df1d49`

### Assigned Gate References

- **Evidence review:** assigned RV1 round 2 (this record is the worker evidence; reviewer report separate).
- **Frozen-snapshot manifest:** reviewer-owned, after PASS (not required of worker).
- **Full-route checkpoint:** separate fresh operator assignment after evidence PASS; not planned in this record.
- **Round outcomes / continuation:** RV1 round 1 = changes_requested (3 findings, see round-2 correction above); this record resubmits the corrected candidate for RV1 round 2.

### Separate Handoff File

- **Handoff path:** `None` (not paused/replaced).

## Record Ownership

This worker record is not an independent review, frozen-snapshot manifest, checkpoint record, or commit authorization. Reviewer and checkpoint records are written separately by their assigned owners.
