import { useCallback, useEffect, useRef, useState } from "react";
import {
  failureInstruction,
  onCaptureError,
  parseFailure,
  startCapture,
  stopCapture,
  type CaptureFailure,
  type StartedCapture,
  type TurnSummary,
} from "./capture.ts";
import {
  onPlaybackError,
  onPlaybackFinished,
  onPlaybackStarted,
  playbackFailureInstruction,
  parsePlaybackFailure,
  playTestTone,
  stopPlayback,
  type FinishedPlayback,
  type PlaybackFailure,
  type StartedPlayback,
} from "./playback.ts";
import {
  parseTranscriptionFailure,
  transcribeLastTurn,
  transcriptionFailureInstruction,
  type TranscriptionFailure,
} from "./transcription.ts";
import {
  askFollowUp,
  parseReplyFailure,
  replyFailureInstruction,
  type ReplyFailure,
} from "./reply.ts";
import type { ConversationTurn } from "./reply.ts";
import {
  parseSpeechFailure,
  playbackFailureFromSpeakError,
  speakReply,
  speechFailureInstruction,
  type SpeechFailure,
} from "./speech.ts";
import {
  TurnRecorder,
  writeTurnDiagnostic,
  type TurnStage,
} from "./diagnostics.ts";
import { defaultLesson, lessonOptions } from "./lesson.ts";
import { LessonPanel } from "./lesson-panel.tsx";
import { assessSession, type SessionAssessment } from "./assessment.ts";
import { useSessionSave } from "./session-save.ts";
import { useLessonSuggestion } from "./lesson-suggestion.ts";
import { SessionFeedback } from "./session-feedback.tsx";
import { BrandMark, MicIcon, MoonIcon, StopIcon, SunIcon, VolumeIcon } from "./icons.tsx";

/**
 * One speaking turn moves through these states:
 * idle (awaiting) -> listening -> processing -> speaking -> idle,
 * with error shown whenever a step needs the learner's attention.
 * This screen owns the hold-to-talk button: pressing starts microphone
 * capture in Rust, releasing ends the hold and hands that hold's audio to
 * local recognition; the transcript is shown and handed to the local
 * follow-up model together with the selected lesson and the exchanges so
 * far, and its English follow-up question is shown and read aloud.
 * A test-tone
 * control exercises the output playback path (playing vs finished,
 * guided output errors). Ending the session assesses this session's
 * recorded exchanges and shows feedback in place (see below).
 */
type TurnStatus = "idle" | "listening" | "processing" | "speaking" | "error";

const STATUS_LABELS: Record<TurnStatus, string> = {
  idle: "Chờ — sẵn sàng luyện nói",
  listening: "Đang nghe…",
  processing: "Đang xử lý…",
  speaking: "Đang phát…",
  error: "Có lỗi cần xử lý",
};

export default function App() {
  const [status, setStatus] = useState<TurnStatus>("idle");
  const [failure, setFailure] = useState<CaptureFailure | null>(null);
  const [started, setStarted] = useState<StartedCapture | null>(null);
  const [lastTurn, setLastTurn] = useState<TurnSummary | null>(null);
  const [playingPlayback, setPlayingPlayback] = useState<StartedPlayback | null>(null);
  const [playbackNotice, setPlaybackNotice] = useState<string | null>(null);
  const [playbackFailure, setPlaybackFailure] = useState<PlaybackFailure | null>(null);
  const [transcript, setTranscript] = useState<string | null>(null);
  const [transcriptionFailure, setTranscriptionFailure] =
    useState<TranscriptionFailure | null>(null);
  const [reply, setReply] = useState<string | null>(null);
  const [replyFailure, setReplyFailure] = useState<ReplyFailure | null>(null);
  const [speechFailure, setSpeechFailure] = useState<SpeechFailure | null>(null);
  // The proposal is re-selected from stored observations at launch and at
  // each new session; once capture starts it stays fixed for the session.
  const [selectedLessonId, setSelectedLessonId] = useState(defaultLesson.id);
  const [practiceStarted, setPracticeStarted] = useState(false);
  const [assessment, setAssessment] = useState<SessionAssessment | null>(null);
  const { saveState, canRetrySave, beginSave, retrySave, clearSave } = useSessionSave();
  const { suggestedLesson, refreshSuggestion, noteManualSelect, notePracticeStarted } = useLessonSuggestion(setSelectedLessonId);

  // Rust-side capture may be running even after the UI has already shown a
  // device error event; releasing the button must still end it there.
  const capturingRef = useRef(false);
  const transitionRef = useRef(false);
  // A release that arrives while a start is still in flight (a short tap)
  // would otherwise be dropped by the transition guard, leaving capture
  // running with no hold. startingRef marks that window; the release is
  // recorded and replayed as soon as the start resolves.
  const startingRef = useRef(false);
  const releasePendingRef = useRef(false);
  // Playback events arrive outside React's render cycle; this mirror lets
  // capture/readiness guards see "sounding now" without stale closures.
  const playingRef = useRef(false);
  const playbackBusyRef = useRef(false);
  // Playback events do not say what is sounding; this marks the current
  // playback as the spoken reply (rather than the test tone) so the
  // finished notice can name the right thing.
  const replySpeechRef = useRef(false);
  // The current attempt's diagnostic recorder and its number since launch
  // (attempt 1 includes one-time model loading in its stage timings).
  const recorderRef = useRef<TurnRecorder | null>(null);
  const attemptRef = useRef(0);

  // Successful exchanges of this session, in order, with the prompt that
  // preceded each turn and its capture peak — what the assessment needs.
  // Recorded only after a question was generated, so an empty or failed
  // turn never becomes part of the conversation or the evidence.
  const turnsRef = useRef<
    Array<ConversationTurn & { prompt: string; peakAmplitude?: number }>
  >([]);

  // Every failure replaces the previous stage's guidance, so the screen
  // never shows recovery steps for two different stages at once.
  const clearFailures = useCallback(() => {
    setFailure(null);
    setPlaybackFailure(null);
    setTranscriptionFailure(null);
    setReplyFailure(null);
    setSpeechFailure(null);
  }, []);

  // Every stage failure ends the current turn's diagnostic record with the
  // failed stage and kind; the recorder itself guards against emitting
  // twice when one failure is reported through two paths.
  const finalizeFailedTurn = useCallback((stage: TurnStage, kind: string) => {
    const record = recorderRef.current?.fail(stage, kind);
    if (record !== null && record !== undefined) {
      writeTurnDiagnostic(record);
    }
  }, []);

  const showFailure = useCallback(
    (next: CaptureFailure) => {
      finalizeFailedTurn("capture", next.kind);
      clearFailures();
      setFailure(next);
      setStatus("error");
    },
    [clearFailures, finalizeFailedTurn],
  );

  const showPlaybackFailure = useCallback(
    (next: PlaybackFailure) => {
      finalizeFailedTurn("playback", next.kind);
      playingRef.current = false;
      replySpeechRef.current = false;
      clearFailures();
      setPlayingPlayback(null);
      setPlaybackFailure(next);
      setStatus("error");
    },
    [clearFailures, finalizeFailedTurn],
  );

  const showTranscriptionFailure = useCallback(
    (next: TranscriptionFailure) => {
      finalizeFailedTurn("stt", next.kind);
      clearFailures();
      setTranscript(null);
      setTranscriptionFailure(next);
      setStatus("error");
    },
    [clearFailures, finalizeFailedTurn],
  );

  // A reply failure keeps the transcript on screen: the learner can see what
  // was heard and fix the local model before trying the next hold.
  const showReplyFailure = useCallback(
    (next: ReplyFailure) => {
      finalizeFailedTurn("llm", next.kind);
      clearFailures();
      setReply(null);
      setReplyFailure(next);
      setStatus("error");
    },
    [clearFailures, finalizeFailedTurn],
  );

  // A speech failure keeps the reply itself on screen: the learner can
  // read what could not be read aloud and fix the local voice model
  // before trying the next hold.
  const showSpeechFailure = useCallback(
    (next: SpeechFailure) => {
      finalizeFailedTurn("tts", next.kind);
      replySpeechRef.current = false;
      clearFailures();
      setSpeechFailure(next);
      setStatus("error");
    },
    [clearFailures, finalizeFailedTurn],
  );

  const playTone = useCallback(async () => {
    if (
      playingRef.current ||
      playbackBusyRef.current ||
      capturingRef.current ||
      transitionRef.current
    ) {
      return;
    }
    playbackBusyRef.current = true;
    try {
      const info = await playTestTone();
      playingRef.current = true;
      setPlayingPlayback(info);
      setPlaybackFailure(null);
      setPlaybackNotice(null);
      setStatus("speaking");
    } catch (error) {
      showPlaybackFailure(parsePlaybackFailure(error));
    } finally {
      playbackBusyRef.current = false;
    }
  }, [showPlaybackFailure]);

  const stopTone = useCallback(async () => {
    if (!playingRef.current) {
      return;
    }
    try {
      // The finished event settles the UI; this call just stops the sound.
      await stopPlayback();
    } catch (error) {
      showPlaybackFailure(parsePlaybackFailure(error));
    }
  }, [showPlaybackFailure]);

  const endCapture = useCallback(async () => {
    if (startingRef.current) {
      releasePendingRef.current = true;
      return;
    }
    if (!capturingRef.current || transitionRef.current) {
      return;
    }
    transitionRef.current = true;
    recorderRef.current?.markRelease();
    try {
      const turn = await stopCapture();
      capturingRef.current = false;
      setStarted(null);
      if (turn !== null) {
        recorderRef.current?.setTurnInfo(turn.turn_id, turn.duration_ms);
        setLastTurn(turn);
        clearFailures();
        setPlaybackNotice(null);
        setTranscript(null);
        setReply(null);
        // The hold is released: recognize locally while "processing" shows,
        // generate the next follow-up question on this machine from the
        // selected lesson, the exchanges so far and what the learner just
        // said, then read that question aloud through the output device.
        // The transition guard stays held until speaking starts, so no new
        // hold can start while this turn is still being processed or
        // sounding.
        setStatus("processing");
        try {
          recorderRef.current?.beginStage("stt");
          const result = await transcribeLastTurn();
          recorderRef.current?.endStage("stt");
          recorderRef.current?.setTranscriptChars(result.text.length);
          setTranscript(result.text);
          const learnerText = result.text.trim();
          if (learnerText === "") {
            // Nothing was recognized: this turn adds no evidence and asks
            // no question. The learner simply holds the button again.
            showTranscriptionFailure({ kind: "empty_transcript", detail: "" });
            return;
          }
          try {
            const activeLesson =
              lessonOptions.find((option) => option.id === selectedLessonId) ??
              defaultLesson;
            recorderRef.current?.beginStage("llm");
            const replyResult = await askFollowUp(
              activeLesson,
              turnsRef.current,
              learnerText,
            );
            recorderRef.current?.endStage("llm");
            recorderRef.current?.setReplyChars(replyResult.text.length);
            setReply(replyResult.text);
            const turnPrompt =
              turnsRef.current.length > 0
                ? turnsRef.current[turnsRef.current.length - 1].question
                : activeLesson.openingLine;
            turnsRef.current = [
              ...turnsRef.current,
              {
                learner: learnerText,
                question: replyResult.text,
                prompt: turnPrompt,
                peakAmplitude: turn.peak_amplitude,
              },
            ];
            try {
              recorderRef.current?.beginStage("tts");
              replySpeechRef.current = true;
              const info = await speakReply(replyResult.text);
              recorderRef.current?.endStage("tts");
              recorderRef.current?.setReplyAudioMs(info.duration_ms);
              recorderRef.current?.markFirstAudio();
              playingRef.current = true;
              setPlayingPlayback(info);
              setSpeechFailure(null);
              setStatus("speaking");
            } catch (error) {
              replySpeechRef.current = false;
              const playbackFailure = playbackFailureFromSpeakError(error);
              if (playbackFailure !== null) {
                showPlaybackFailure(playbackFailure);
              } else {
                showSpeechFailure(parseSpeechFailure(error));
              }
            }
          } catch (error) {
            showReplyFailure(parseReplyFailure(error));
          }
        } catch (error) {
          showTranscriptionFailure(parseTranscriptionFailure(error));
        }
      } else {
        // Nothing was captured (the hold already ended): never leave the
        // status on "listening" with no capture in progress.
        setStatus((prev) => (prev === "listening" ? "idle" : prev));
      }
    } catch (error) {
      capturingRef.current = false;
      setStarted(null);
      showFailure(parseFailure(error));
    } finally {
      transitionRef.current = false;
    }
  }, [
    clearFailures,
    selectedLessonId,
    showFailure,
    showPlaybackFailure,
    showReplyFailure,
    showSpeechFailure,
    showTranscriptionFailure,
  ]);

  const beginCapture = useCallback(async () => {
    // Never capture while audio is sounding or a turn is still being
    // processed: the mic would record the speakers, and one turn at a
    // time keeps states unambiguous.
    if (
      capturingRef.current ||
      transitionRef.current ||
      playingRef.current ||
      playbackBusyRef.current
    ) {
      return;
    }
    transitionRef.current = true;
    releasePendingRef.current = false;
    attemptRef.current += 1;
    recorderRef.current = new TurnRecorder(attemptRef.current);
    clearFailures();
    setPlaybackNotice(null);
    replySpeechRef.current = false;
    setLastTurn(null);
    setTranscript(null);
    setReply(null);
    try {
      startingRef.current = true;
      const info = await startCapture();
      capturingRef.current = true;
      setStarted(info);
      setPracticeStarted(true); notePracticeStarted();
      setStatus("listening");
    } catch (error) {
      showFailure(parseFailure(error));
    } finally {
      startingRef.current = false;
      transitionRef.current = false;
    }
    if (releasePendingRef.current) {
      releasePendingRef.current = false;
      if (capturingRef.current) {
        void endCapture();
      }
    }
  }, [clearFailures, endCapture, showFailure, notePracticeStarted]);

  // A mic that fails mid-hold stops the turn here, while the button may
  // still be held; endCapture then releases the Rust-side stream.
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    void onCaptureError((next) => {
      showFailure(next);
      void endCapture();
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlisten = fn;
      }
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [endCapture, showFailure]);

  // Rust reports the playback lifecycle: actually sounding, samples fully
  // consumed (finished or stopped), or the output device failing. Each
  // settles the status pill between "Đang phát…" and its resting state.
  useEffect(() => {
    const unlisteners: Array<() => void> = [];
    let disposed = false;
    const track = (pending: Promise<() => void>) => {
      void pending.then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisteners.push(fn);
        }
      });
    };
    track(
      onPlaybackStarted((info) => {
        playingRef.current = true;
        setPlayingPlayback(info);
        setPlaybackFailure(null);
        setSpeechFailure(null);
        setPlaybackNotice(null);
        setStatus((prev) => (prev === "listening" ? prev : "speaking"));
      }),
    );
    track(
      onPlaybackFinished((finished: FinishedPlayback) => {
        playingRef.current = false;
        setPlayingPlayback(null);
        setPlaybackFailure(null);
        const spokenReply = replySpeechRef.current;
        replySpeechRef.current = false;
        if (spokenReply) {
          const record = recorderRef.current?.finish(finished.stopped);
          if (record !== null && record !== undefined) {
            writeTurnDiagnostic(record);
          }
        }
        const facts =
          `trên ${finished.device_name} ` +
          `(${(finished.duration_ms / 1000).toFixed(1)} giây, ` +
          `${finished.sample_rate} Hz, ${finished.channels} kênh)`;
        setPlaybackNotice(
          spokenReply
            ? finished.stopped
              ? `Đã dừng đọc lời đáp ${facts}.`
              : `Đã đọc xong lời đáp ${facts}.`
            : finished.stopped
              ? `Đã dừng phát âm kiểm tra trên ${finished.device_name}.`
              : `Đã phát xong âm kiểm tra ${facts}.`,
        );
        setStatus((prev) => (prev === "speaking" ? "idle" : prev));
      }),
    );
    track(onPlaybackError((next) => showPlaybackFailure(next)));
    return () => {
      disposed = true;
      unlisteners.forEach((fn) => fn());
    };
  }, [showPlaybackFailure]);

  // Losing window focus mid-hold must never leave capture running.
  useEffect(() => {
    const onBlur = () => {
      void endCapture();
    };
    window.addEventListener("blur", onBlur);
    return () => window.removeEventListener("blur", onBlur);
  }, [endCapture]);

  const [theme, setTheme] = useState<"light" | "dark">(() =>
    document.documentElement.dataset.theme === "dark" ? "dark" : "light",
  );
  const toggleTheme = useCallback(() => {
    const next = theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    try {
      window.localStorage.setItem("perlingual-theme", next);
    } catch {
      // A denied storage write only loses the preference across launches.
    }
    setTheme(next);
  }, [theme]);

  const isListening = status === "listening";
  // One selected lesson drives the whole panel, so situation, opening
  // line, goal and reason always switch together and practice never
  // continues on the previous lesson. The picker locks at the first
  // started capture (practiceStarted) and during every running turn;
  // it unlocks only when a new session starts after this one ends.
  const lesson = selectedLessonId === suggestedLesson.id ? suggestedLesson : lessonOptions.find((option) => option.id === selectedLessonId) ?? defaultLesson;
  const lessonBusy =
    status === "listening" || status === "processing" || status === "speaking";

  // Ending the session assesses this session's recorded exchanges
  // against the selected lesson and saves the finished record as one
  // unit. Refused while a turn is running or sounding; the feedback
  // stays visible even if saving fails, with a retry reusing the
  // same record identity so it cannot duplicate the session.
  const endSession = useCallback(() => {
    if (assessment !== null || lessonBusy || playingPlayback !== null ||
      capturingRef.current || transitionRef.current ||
      playingRef.current || playbackBusyRef.current) return;
    const turnInputs = turnsRef.current.map((t) => ({ learner: t.learner, prompt: t.prompt, peakAmplitude: t.peakAmplitude }));
    const finished = assessSession({ lessonId: lesson.id, situation: lesson.situation, goal: lesson.goal, turns: turnInputs });
    setAssessment(finished);
    beginSave({ turns: turnInputs, assessment: finished });
  }, [assessment, lesson, lessonBusy, playingPlayback, beginSave]);

  // A new session starts clean: old exchanges, transcript, reply and
  // failures are discarded, the lesson proposal is re-selected from the
  // stored observations and the picker unlocks before the next capture.
  const startNewSession = useCallback(() => {
    turnsRef.current = []; recorderRef.current = null; clearSave();
    setAssessment(null); setPracticeStarted(false);
    setSelectedLessonId(defaultLesson.id); void refreshSuggestion();
    setTranscript(null); setReply(null); setLastTurn(null); setStarted(null);
    setPlaybackNotice(null); clearFailures(); setStatus("idle");
  }, [clearFailures, clearSave, refreshSuggestion]);

  return (
    <div className="dws-shell">
      <a className="skip-link" href="#practice-main">
        Bỏ qua tới màn hình luyện nói
      </a>
      <header className="dws-topbar">
        <span className="brand">
          <span className="brand-mark" aria-hidden="true">
            <BrandMark />
          </span>
          <span className="brand-name">Perlingual</span>
        </span>
        <span className="topbar-spacer" />
        <button
          type="button"
          className="dws-button"
          aria-label={theme === "dark" ? "Chuyển sang giao diện sáng" : "Chuyển sang giao diện tối"}
          onClick={toggleTheme}
        >
          {theme === "dark" ? <SunIcon /> : <MoonIcon />}
          <span className="topbar-action-label">{theme === "dark" ? "Sáng" : "Tối"}</span>
        </button>
      </header>
      <div className="dws-workspace">
        <nav className="dws-sidebar" aria-label="Điều hướng chính">
          <p className="sidebar-section-label">Luyện tập</p>
          <button
            type="button"
            className="dws-nav-item"
            aria-current="page"
            aria-label="Luyện nói"
            title="Luyện nói"
          >
            <MicIcon />
            <span className="dws-nav-label">Luyện nói</span>
          </button>
          <p className="sidebar-note">Chạy offline ngay trên máy</p>
        </nav>
        <main className="dws-main" id="practice-main" tabIndex={-1}>
          <div className="page-header">
            <div className="page-header-text">
              <h1 className="dws-title">Luyện nói</h1>
              <p className="page-subtitle">Luyện nói tiếng Anh ngay trên máy của bạn</p>
            </div>
            <p className={`turn-status turn-status--${status}`} role="status" aria-live="polite">
              <span className="turn-status-dot" aria-hidden="true" />
              {STATUS_LABELS[status]}
            </p>
          </div>

          <LessonPanel
            lesson={lesson}
            options={lessonOptions}
            selectedLessonId={selectedLessonId}
            locked={practiceStarted}
            busy={lessonBusy}
            processing={status === "processing"}
            onSelect={noteManualSelect}
          />

          <section
            className="practice-panel"
            aria-label="Màn hình luyện nói"
            aria-busy={status === "processing"}
          >
            <div className="control-section">

        <button
          type="button"
          className={`dws-button dws-button--primary ptt-button${isListening ? " is-listening" : ""}`}
          aria-pressed={isListening}
          disabled={assessment !== null || playingPlayback !== null || status === "processing"}
          onPointerDown={(event) => {
            if (event.button !== 0) {
              return;
            }
            event.currentTarget.setPointerCapture(event.pointerId);
            void beginCapture();
          }}
          onPointerUp={() => {
            void endCapture();
          }}
          onPointerCancel={() => {
            void endCapture();
          }}
          onKeyDown={(event) => {
            if ((event.code === "Space" || event.code === "Enter") && !event.repeat) {
              event.preventDefault();
              void beginCapture();
            }
          }}
          onKeyUp={(event) => {
            if (event.code === "Space" || event.code === "Enter") {
              event.preventDefault();
              void endCapture();
            }
          }}
          onContextMenu={(event) => event.preventDefault()}
        >
          <MicIcon />
          {isListening ? "Đang ghi… thả để kết thúc" : "Giữ để nói"}
        </button>
        <p className="hint">
          Giữ nút để bắt đầu thu âm qua mic, thả nút để kết thúc lượt; phần vừa nói sẽ được
          nhận diện ngay trên máy và hiện thành lời ở phần “Lời vừa nói” bên dưới.
        </p>
        <div className="session-end-controls">
          <button type="button" className="dws-button session-end-button"
            disabled={assessment !== null || lessonBusy || playingPlayback !== null}
            onClick={endSession}>Kết thúc buổi</button>
          <p className="hint">
            Bấm <strong>Kết thúc buổi</strong> để xem phản hồi từ chính các câu đã nói trong
            buổi; nút tạm khóa khi một lượt đang chạy hay đang phát, và kết thúc khi chưa có
            lượt dùng được sẽ nêu giới hạn thay vì nhận xét.
          </p>
        </div>
        {started !== null && (
          <p className="capture-meta">
            Mic: {started.device_name} · {started.sample_rate} Hz · {started.channels} kênh
          </p>
        )}
        {lastTurn !== null && (
          <p className="capture-meta capture-meta--success" role="status">
            Đã tiếp nhận lượt thu {(lastTurn.duration_ms / 1000).toFixed(1)} giây (
            {lastTurn.sample_rate} Hz, {lastTurn.channels} kênh, mức cao nhất{" "}
            {Math.round(lastTurn.peak_amplitude * 100)}%).
          </p>
        )}
        {failure !== null && (
          <p className="status-box status-box--error" role="alert">
            {failureInstruction(failure)}
          </p>
        )}

        <h2 className="control-section-title">Âm thanh kiểm tra</h2>
        <div className="playback-controls" role="group" aria-label="Âm thanh kiểm tra">
          <button
            type="button"
            className="dws-button playback-button"
            disabled={
              assessment !== null ||
              playingPlayback !== null ||
              isListening ||
              status === "processing"
            }
            onClick={() => {
              void playTone();
            }}
          >
            <VolumeIcon />
            {playingPlayback !== null ? "Đang phát âm kiểm tra…" : "Nghe âm kiểm tra"}
          </button>
          {playingPlayback !== null && (
            <button
              type="button"
              className="dws-button dws-button--danger playback-button"
              onClick={() => {
                void stopTone();
              }}
            >
              <StopIcon />
              Dừng phát
            </button>
          )}
        </div>
        <p className="hint">
          Bấm <strong>Nghe âm kiểm tra</strong> để phát một đoạn âm ngắn qua loa hoặc tai nghe
          đang chọn của Windows. Màn hình sẽ báo đang phát, rồi báo phát xong khi đoạn âm kết
          thúc; nếu thiết bị đầu ra không khả dụng, màn hình nêu cách kiểm tra và chọn lại thiết
          bị rồi thử lại.
        </p>
        {playingPlayback !== null && (
          <p className="capture-meta" role="status">
            Đang phát trên {playingPlayback.device_name} · {playingPlayback.sample_rate} Hz ·{" "}
            {playingPlayback.channels} kênh · {(playingPlayback.duration_ms / 1000).toFixed(1)}{" "}
            giây
          </p>
        )}
        {playbackNotice !== null && playingPlayback === null && (
          <p className="status-box status-box--success" role="status">
            {playbackNotice}
          </p>
        )}
        {playbackFailure !== null && (
          <p className="status-box status-box--error" role="alert">
            {playbackFailureInstruction(playbackFailure)}
          </p>
        )}

            </div>
            <div>
              <section className="result-section" aria-label="Lời vừa nói">
                <h2 className="result-title">Lời vừa nói</h2>
                {transcript !== null ? (
                  <p className="result-text">{transcript}</p>
                ) : status === "processing" ? (
                  <>
                    <div className="result-skeleton" aria-hidden="true">
                      <div className="result-skeleton-bar" />
                      <div className="result-skeleton-bar result-skeleton-bar--short" />
                    </div>
                    <p className="result-empty">Đang xử lý âm vừa thu…</p>
                  </>
                ) : (
                  <p className="result-empty">Transcript nhận diện từ giọng nói sẽ hiện tại đây.</p>
                )}
                {transcriptionFailure !== null && (
                  <p className="status-box status-box--error" role="alert">
                    {transcriptionFailureInstruction(transcriptionFailure)}
                  </p>
                )}
              </section>

              <section className="result-section" aria-label="Câu hỏi nối tiếp">
                <h2 className="result-title">Câu hỏi nối tiếp</h2>
                {reply !== null ? (
                  <p className="result-text">{reply}</p>
                ) : status === "processing" && transcript !== null ? (
                  <p className="result-empty">Đang sinh câu hỏi nối tiếp…</p>
                ) : (
                  <p className="result-empty">
                    Câu hỏi nối tiếp tiếng Anh sinh ngay trên máy sẽ hiện tại đây.
                  </p>
                )}
                {replyFailure !== null && (
                  <p className="status-box status-box--error" role="alert">
                    {replyFailureInstruction(replyFailure)}
                  </p>
                )}
                {speechFailure !== null && (
                  <p className="status-box status-box--error" role="alert">
                    {speechFailureInstruction(speechFailure)}
                  </p>
                )}
              </section>
            </div>
          </section>

          {assessment !== null && (
            <SessionFeedback assessment={assessment} saveState={saveState} canRetrySave={canRetrySave} onRetrySave={retrySave} onStartNewSession={startNewSession} />
          )}
        </main>
      </div>
    </div>
  );
}
