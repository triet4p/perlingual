//! Microphone capture for one hold-to-talk turn.
//!
//! The UI only sends press/release intents and receives turn-level results;
//! samples accumulate here in Rust and a finished hold's audio is handed to
//! the next stage through [`CaptureState::take_last_turn`].
//!
//! The capture stream is not `Send` on every platform, so a dedicated
//! thread owns it; commands reach it over a channel.

use std::sync::{mpsc, Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

/// Why a capture could not start, finish, or deliver a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureFailureKind {
    PermissionDenied,
    NoDevice,
    DeviceDisconnected,
    StreamError,
    EmptyCapture,
    AlreadyCapturing,
}

#[derive(Debug, Clone, Serialize)]
pub struct CaptureFailure {
    pub kind: CaptureFailureKind,
    pub detail: String,
}

impl CaptureFailure {
    fn new(kind: CaptureFailureKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

/// Classify a backend error description. WASAPI reports problems as HRESULT
/// codes inside the description text, so matching is on those codes and on
/// the wording cpal surfaces.
pub fn classify_error_text(text: &str) -> CaptureFailureKind {
    let lowered = text.to_lowercase();
    if lowered.contains("0x80070005")
        || lowered.contains("access denied")
        || lowered.contains("permission")
        || lowered.contains("denied")
    {
        CaptureFailureKind::PermissionDenied
    } else if lowered.contains("0x88890004")
        || lowered.contains("invalidated")
        || lowered.contains("disconnected")
        || lowered.contains("removed")
    {
        CaptureFailureKind::DeviceDisconnected
    } else if lowered.contains("not found")
        || lowered.contains("no input device")
        || lowered.contains("not available")
        || lowered.contains("no device")
    {
        CaptureFailureKind::NoDevice
    } else {
        CaptureFailureKind::StreamError
    }
}

/// A failure while a stream is running means the device went away mid-hold
/// (or the backend failed); the UI must stop the turn and say how to retry.
fn failure_from_stream_error(error: cpal::StreamError) -> CaptureFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::StreamError::DeviceNotAvailable => CaptureFailureKind::DeviceDisconnected,
        cpal::StreamError::BackendSpecific { err } => classify_error_text(&err.description),
    };
    CaptureFailure::new(kind, detail)
}

fn failure_from_build_error(error: cpal::BuildStreamError) -> CaptureFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::BuildStreamError::DeviceNotAvailable => CaptureFailureKind::NoDevice,
        cpal::BuildStreamError::BackendSpecific { err } => classify_error_text(&err.description),
        _ => CaptureFailureKind::StreamError,
    };
    CaptureFailure::new(kind, detail)
}

fn failure_from_play_error(error: cpal::PlayStreamError) -> CaptureFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::PlayStreamError::DeviceNotAvailable => CaptureFailureKind::NoDevice,
        cpal::PlayStreamError::BackendSpecific { err } => classify_error_text(&err.description),
    };
    CaptureFailure::new(kind, detail)
}

/// One finished hold's audio, waiting for the next stage to take it. The
/// fields are read by the recognition stage that consumes delivered turns.
#[allow(dead_code)]
pub struct CapturedTurn {
    pub id: u64,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Turn-level facts handed back to the UI when a hold ends.
#[derive(Debug, Clone, Serialize)]
pub struct TurnSummary {
    pub turn_id: u64,
    pub sample_rate: u32,
    pub channels: u16,
    pub frames: usize,
    pub duration_ms: u64,
    pub peak_amplitude: f32,
}

/// Decide whether captured samples form a deliverable turn. A hold with no
/// samples, or only digital silence, delivers nothing.
pub fn finish_capture(
    samples: Vec<f32>,
    sample_rate: u32,
    channels: u16,
    turn_id: u64,
) -> Result<(CapturedTurn, TurnSummary), CaptureFailure> {
    if samples.is_empty() || samples.iter().all(|sample| *sample == 0.0) {
        return Err(CaptureFailure::new(
            CaptureFailureKind::EmptyCapture,
            "hold ended without any captured audio",
        ));
    }
    let channels = channels.max(1);
    let frames = samples.len() / channels as usize;
    let duration_ms = if sample_rate > 0 {
        (frames as u64 * 1000) / sample_rate as u64
    } else {
        0
    };
    let peak_amplitude = samples
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    let summary = TurnSummary {
        turn_id,
        sample_rate,
        channels,
        frames,
        duration_ms,
        peak_amplitude,
    };
    Ok((
        CapturedTurn {
            id: turn_id,
            samples,
            sample_rate,
            channels,
        },
        summary,
    ))
}

#[derive(Debug, Clone, Serialize)]
pub struct StartedCapture {
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

struct ActiveCapture {
    stream: cpal::Stream,
    buffer: Arc<Mutex<Vec<f32>>>,
    failure: Arc<Mutex<Option<CaptureFailure>>>,
    sample_rate: u32,
    channels: u16,
}

/// Everything capture-related that only the capture thread may touch.
struct Session {
    active: Option<ActiveCapture>,
    last_turn: Option<CapturedTurn>,
    next_turn_id: u64,
}

enum CaptureCommand {
    Start {
        app: AppHandle,
        reply: mpsc::Sender<Result<StartedCapture, CaptureFailure>>,
    },
    Stop {
        reply: mpsc::Sender<Result<Option<TurnSummary>, CaptureFailure>>,
    },
    #[allow(dead_code)]
    TakeLastTurn {
        reply: mpsc::Sender<Option<CapturedTurn>>,
    },
}

pub struct CaptureState {
    commands: mpsc::Sender<CaptureCommand>,
}

impl CaptureState {
    pub fn new() -> Self {
        let (commands, receiver) = mpsc::channel();
        std::thread::spawn(move || run_capture_thread(receiver));
        Self { commands }
    }

    /// Take the most recently delivered turn's audio, if the next stage has
    /// not consumed it yet.
    #[allow(dead_code)]
    pub fn take_last_turn(&self) -> Option<CapturedTurn> {
        let (reply, result) = mpsc::channel();
        self.commands
            .send(CaptureCommand::TakeLastTurn { reply })
            .ok()?;
        result.recv().ok().flatten()
    }
}

impl Default for CaptureState {
    fn default() -> Self {
        Self::new()
    }
}

fn run_capture_thread(commands: mpsc::Receiver<CaptureCommand>) {
    let mut session = Session {
        active: None,
        last_turn: None,
        next_turn_id: 1,
    };
    while let Ok(command) = commands.recv() {
        match command {
            CaptureCommand::Start { app, reply } => {
                let _ = reply.send(start(&mut session, Some(app)));
            }
            CaptureCommand::Stop { reply } => {
                let _ = reply.send(stop(&mut session));
            }
            CaptureCommand::TakeLastTurn { reply } => {
                let _ = reply.send(session.last_turn.take());
            }
        }
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    buffer: Arc<Mutex<Vec<f32>>>,
    convert: impl Fn(&[T]) -> Vec<f32> + Send + Sync + 'static,
    on_error: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample + Send + Sync + 'static,
{
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let converted = convert(data);
            if let Ok(mut buffer) = buffer.lock() {
                buffer.extend(converted);
            }
        },
        on_error,
        None,
    )
}

fn start(
    session: &mut Session,
    app: Option<AppHandle>,
) -> Result<StartedCapture, CaptureFailure> {
    if session.active.is_some() {
        return Err(CaptureFailure::new(
            CaptureFailureKind::AlreadyCapturing,
            "a capture is already in progress",
        ));
    }

    let host = cpal::default_host();
    let device = host.default_input_device().ok_or_else(|| {
        CaptureFailure::new(
            CaptureFailureKind::NoDevice,
            "no default input device is available",
        )
    })?;
    let device_name = device
        .name()
        .unwrap_or_else(|_| "default microphone".to_string());
    let supported = device.default_input_config().map_err(|error| {
        let detail = error.to_string();
        let kind = classify_error_text(&detail);
        CaptureFailure::new(kind, detail)
    })?;
    let sample_rate = supported.sample_rate().0;
    let channels = supported.channels();
    let config = supported.config();

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let failure = Arc::new(Mutex::new(None));
    let callback_failure = Arc::clone(&failure);
    let on_error = move |error: cpal::StreamError| {
        let failure = failure_from_stream_error(error);
        if let Ok(mut slot) = callback_failure.lock() {
            *slot = Some(failure.clone());
        }
        if let Some(app) = &app {
            let _ = app.emit("capture-error", failure);
        }
    };

    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => build_stream::<f32>(
            &device,
            &config,
            Arc::clone(&buffer),
            |data| data.to_vec(),
            on_error,
        ),
        cpal::SampleFormat::I16 => build_stream::<i16>(
            &device,
            &config,
            Arc::clone(&buffer),
            |data| data.iter().map(|s| *s as f32 / i16::MAX as f32).collect(),
            on_error,
        ),
        cpal::SampleFormat::U16 => build_stream::<u16>(
            &device,
            &config,
            Arc::clone(&buffer),
            |data| data.iter().map(|s| (*s as f32 - 32768.0) / 32768.0).collect(),
            on_error,
        ),
        other => {
            return Err(CaptureFailure::new(
                CaptureFailureKind::StreamError,
                format!("unsupported microphone sample format: {other}"),
            ));
        }
    }
    .map_err(failure_from_build_error)?;

    stream.play().map_err(failure_from_play_error)?;

    session.active = Some(ActiveCapture {
        stream,
        buffer,
        failure,
        sample_rate,
        channels,
    });
    Ok(StartedCapture {
        device_name,
        sample_rate,
        channels,
    })
}

/// End the current hold. Returns the finished turn's summary when audio was
/// captured, `Ok(None)` when no capture was in progress, and an error (with
/// the captured audio discarded) when the device failed mid-hold or the hold
/// contained no audio.
fn stop(session: &mut Session) -> Result<Option<TurnSummary>, CaptureFailure> {
    let Some(active) = session.active.take() else {
        return Ok(None);
    };
    let ActiveCapture {
        stream,
        buffer,
        failure,
        sample_rate,
        channels,
    } = active;
    drop(stream);

    if let Some(failure) = failure.lock().unwrap().take() {
        return Err(failure);
    }
    let samples = std::mem::take(&mut *buffer.lock().unwrap());
    let turn_id = session.next_turn_id;
    session.next_turn_id += 1;
    let (turn, summary) = finish_capture(samples, sample_rate, channels, turn_id)?;
    session.last_turn = Some(turn);
    Ok(Some(summary))
}

fn capture_thread_unavailable() -> CaptureFailure {
    CaptureFailure::new(
        CaptureFailureKind::StreamError,
        "microphone capture is unavailable",
    )
}

#[tauri::command]
pub fn start_capture(
    app: AppHandle,
    state: State<'_, CaptureState>,
) -> Result<StartedCapture, CaptureFailure> {
    let (reply, result) = mpsc::channel();
    state
        .commands
        .send(CaptureCommand::Start { app, reply })
        .map_err(|_| capture_thread_unavailable())?;
    result.recv().map_err(|_| capture_thread_unavailable())?
}

#[tauri::command]
pub fn stop_capture(state: State<'_, CaptureState>) -> Result<Option<TurnSummary>, CaptureFailure> {
    let (reply, result) = mpsc::channel();
    state
        .commands
        .send(CaptureCommand::Stop { reply })
        .map_err(|_| capture_thread_unavailable())?;
    result.recv().map_err(|_| capture_thread_unavailable())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_capture_delivers_stereo_turn_with_duration_and_peak() {
        // Two stereo frames at 48 kHz: L/R interleaved.
        let samples = vec![0.5, -0.25, 0.1, 0.0];
        let (turn, summary) = finish_capture(samples.clone(), 48_000, 2, 7).expect("delivers");
        assert_eq!(turn.id, 7);
        assert_eq!(turn.samples, samples);
        assert_eq!(summary.frames, 2);
        assert_eq!(summary.duration_ms, 0); // 2 frames at 48 kHz rounds to 0 ms
        assert_eq!(summary.peak_amplitude, 0.5);

        let one_second = vec![0.25f32; 48_000];
        let (_, summary) = finish_capture(one_second, 48_000, 1, 8).expect("delivers");
        assert_eq!(summary.duration_ms, 1000);
        assert_eq!(summary.frames, 48_000);
    }

    #[test]
    fn finish_capture_with_no_samples_is_empty() {
        let error = finish_capture(vec![], 48_000, 1, 1)
            .err()
            .expect("empty hold is an error");
        assert_eq!(error.kind, CaptureFailureKind::EmptyCapture);
    }

    #[test]
    fn finish_capture_with_only_silence_is_empty() {
        let error = finish_capture(vec![0.0, 0.0, 0.0], 48_000, 1, 1)
            .err()
            .expect("silent hold is an error");
        assert_eq!(error.kind, CaptureFailureKind::EmptyCapture);
    }

    #[test]
    fn classify_permission_denied_access_denied_hresult() {
        assert_eq!(
            classify_error_text("Access Denied (0x80070005)"),
            CaptureFailureKind::PermissionDenied
        );
        assert_eq!(
            classify_error_text("The microphone is denied by system policy"),
            CaptureFailureKind::PermissionDenied
        );
    }

    #[test]
    fn classify_device_invalidated_is_disconnected() {
        assert_eq!(
            classify_error_text("AUDCLNT_E_DEVICE_INVALIDATED (0x88890004)"),
            CaptureFailureKind::DeviceDisconnected
        );
    }

    #[test]
    fn classify_missing_device_is_no_device() {
        assert_eq!(
            classify_error_text("The requested device is not available."),
            CaptureFailureKind::NoDevice
        );
        assert_eq!(
            classify_error_text("device not found"),
            CaptureFailureKind::NoDevice
        );
    }

    #[test]
    fn build_device_not_available_is_no_device() {
        let failure = failure_from_build_error(cpal::BuildStreamError::DeviceNotAvailable);
        assert_eq!(failure.kind, CaptureFailureKind::NoDevice);
    }

    #[test]
    fn stream_device_not_available_is_disconnected() {
        let failure = failure_from_stream_error(cpal::StreamError::DeviceNotAvailable);
        assert_eq!(failure.kind, CaptureFailureKind::DeviceDisconnected);
    }

    #[test]
    fn classify_unknown_error_is_stream_error() {
        assert_eq!(
            classify_error_text("A backend-specific error has occurred"),
            CaptureFailureKind::StreamError
        );
    }

    #[cfg(windows)]
    fn beep(freq: u32, ms: u32) {
        extern "system" {
            fn Beep(freq: u32, ms: u32) -> i32;
        }
        unsafe {
            Beep(freq, ms);
        }
    }

    /// Real-device check: start on the default microphone, play audible
    /// tones through the speakers, stop, and require the delivered turn to
    /// contain the sounded audio. Run manually on a machine with a mic.
    #[test]
    #[ignore = "requires a real microphone and speakers"]
    fn live_microphone_hold_delivers_turn() {
        let mut session = Session {
            active: None,
            last_turn: None,
            next_turn_id: 1,
        };
        let started = start(&mut session, None).expect("microphone capture starts");
        assert!(started.sample_rate > 0);
        assert!(started.channels > 0);

        let tones = std::thread::spawn(|| {
            for _ in 0..6 {
                beep(880, 200);
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        });
        std::thread::sleep(std::time::Duration::from_millis(2800));
        tones.join().unwrap();

        let summary = stop(&mut session)
            .expect("stop succeeds")
            .expect("a turn was delivered");
        assert!(summary.frames > 0, "frames: {}", summary.frames);
        assert!(
            summary.duration_ms >= 2000,
            "duration_ms: {}",
            summary.duration_ms
        );
        assert!(
            summary.peak_amplitude > 0.0,
            "peak: {}",
            summary.peak_amplitude
        );

        let turn = session.last_turn.take().expect("turn handed over");
        assert_eq!(turn.id, summary.turn_id);
        assert_eq!(turn.sample_rate, summary.sample_rate);
        assert!(
            turn.samples.len() >= summary.frames * turn.channels as usize,
            "samples: {}",
            turn.samples.len()
        );
    }

}
