//! Audio playback through the default Windows output device.
//!
//! The UI only sends play/stop intents and receives turn-level state:
//! a playback starts (with the output device facts), finishes when its
//! samples are actually consumed by the device, or fails with a reason
//! describing how to recover. Samples stay here in Rust; a later stage
//! hands synthesized audio to [`PlaybackState::play`].
//!
//! The output stream is not `Send` on every platform, so a dedicated
//! thread owns it; commands reach it over a channel. Every play looks up
//! the default output device afresh, so playback works again as soon as
//! an output device is reconnected or reselected.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

/// Why playback could not start, was refused, or stopped early.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackFailureKind {
    PermissionDenied,
    NoDevice,
    DeviceDisconnected,
    StreamError,
    EmptyAudio,
    AlreadyPlaying,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaybackFailure {
    pub kind: PlaybackFailureKind,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback_id: Option<u64>,
}

impl PlaybackFailure {
    fn new(kind: PlaybackFailureKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
            playback_id: None,
        }
    }

    fn for_playback(mut self, playback_id: u64) -> Self {
        self.playback_id = Some(playback_id);
        self
    }
}

/// Classify a backend error description. WASAPI reports problems as HRESULT
/// codes inside the description text, so matching is on those codes and on
/// the wording cpal surfaces.
pub fn classify_error_text(text: &str) -> PlaybackFailureKind {
    let lowered = text.to_lowercase();
    if lowered.contains("0x80070005")
        || lowered.contains("access denied")
        || lowered.contains("permission")
        || lowered.contains("denied")
    {
        PlaybackFailureKind::PermissionDenied
    } else if lowered.contains("0x88890004")
        || lowered.contains("invalidated")
        || lowered.contains("disconnected")
        || lowered.contains("removed")
    {
        PlaybackFailureKind::DeviceDisconnected
    } else if lowered.contains("not found")
        || lowered.contains("no output device")
        || lowered.contains("not available")
        || lowered.contains("no device")
    {
        PlaybackFailureKind::NoDevice
    } else {
        PlaybackFailureKind::StreamError
    }
}

/// A failure while a stream is running means the device went away mid-play
/// (or the backend failed); the UI must stop showing "playing" and say how
/// to retry once an output device is available again.
fn failure_from_stream_error(error: cpal::StreamError) -> PlaybackFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::StreamError::DeviceNotAvailable => PlaybackFailureKind::DeviceDisconnected,
        cpal::StreamError::BackendSpecific { err } => classify_error_text(&err.description),
    };
    PlaybackFailure::new(kind, detail)
}

fn failure_from_build_error(error: cpal::BuildStreamError) -> PlaybackFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::BuildStreamError::DeviceNotAvailable => PlaybackFailureKind::NoDevice,
        cpal::BuildStreamError::BackendSpecific { err } => classify_error_text(&err.description),
        _ => PlaybackFailureKind::StreamError,
    };
    PlaybackFailure::new(kind, detail)
}

fn failure_from_play_error(error: cpal::PlayStreamError) -> PlaybackFailure {
    let detail = error.to_string();
    let kind = match error {
        cpal::PlayStreamError::DeviceNotAvailable => PlaybackFailureKind::NoDevice,
        cpal::PlayStreamError::BackendSpecific { err } => classify_error_text(&err.description),
    };
    PlaybackFailure::new(kind, detail)
}

/// Facts known as soon as a playback starts on the output device.
#[derive(Debug, Clone, Serialize)]
pub struct StartedPlayback {
    pub playback_id: u64,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_ms: u64,
}

/// Terminal facts for a playback that is no longer sounding, whether it
/// played to the end (`stopped = false`) or was stopped early.
#[derive(Debug, Clone, Serialize)]
pub struct FinishedPlayback {
    pub playback_id: u64,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_ms: u64,
    pub stopped: bool,
}

fn finished_from(info: &StartedPlayback, stopped: bool) -> FinishedPlayback {
    FinishedPlayback {
        playback_id: info.playback_id,
        device_name: info.device_name.clone(),
        sample_rate: info.sample_rate,
        channels: info.channels,
        duration_ms: info.duration_ms,
        stopped,
    }
}

/// Where playback stands right now, as the UI needs it to tell "playing"
/// apart from "finished" (or a playback that ended in an error).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackStatus {
    Idle,
    Playing,
    Finished,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaybackSnapshot {
    pub status: PlaybackStatus,
    pub playback_id: Option<u64>,
    pub device_name: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_ms: u64,
}

fn idle_snapshot() -> PlaybackSnapshot {
    PlaybackSnapshot {
        status: PlaybackStatus::Idle,
        playback_id: None,
        device_name: None,
        sample_rate: 0,
        channels: 0,
        duration_ms: 0,
    }
}

fn snapshot_from(info: &StartedPlayback, status: PlaybackStatus) -> PlaybackSnapshot {
    PlaybackSnapshot {
        status,
        playback_id: Some(info.playback_id),
        device_name: Some(info.device_name.clone()),
        sample_rate: info.sample_rate,
        channels: info.channels,
        duration_ms: info.duration_ms,
    }
}

/// Interleaved samples ready to hand to the device, with the position the
/// output callback has consumed so far. Exhaustion of this buffer is the
/// real "playback finished" signal: the device asked for every sample.
struct PlaybackCursor {
    samples: Vec<f32>,
    position: usize,
}

impl PlaybackCursor {
    fn new(samples: Vec<f32>) -> Self {
        Self {
            samples,
            position: 0,
        }
    }

    fn is_exhausted(&self) -> bool {
        self.position >= self.samples.len()
    }
}

/// Fill one output buffer from the cursor, converting each sample and
/// padding with silence once the playback's samples run out.
fn fill_output<T>(cursor: &mut PlaybackCursor, data: &mut [T], convert: &impl Fn(f32) -> T) {
    if cursor.is_exhausted() {
        for slot in data.iter_mut() {
            *slot = convert(0.0);
        }
        return;
    }
    let copy = (cursor.samples.len() - cursor.position).min(data.len());
    let end = cursor.position + copy;
    for (slot, sample) in data.iter_mut().zip(&cursor.samples[cursor.position..end]) {
        *slot = convert(*sample);
    }
    for slot in &mut data[copy..] {
        *slot = convert(0.0);
    }
    cursor.position = end;
}

/// State shared with the output callbacks, which run on the device's
/// thread while the playback thread owns the stream itself.
struct SharedPlayback {
    cursor: Mutex<PlaybackCursor>,
    failure: Mutex<Option<PlaybackFailure>>,
    /// Set exactly once, by whichever terminal event comes first: the
    /// samples ran out, or the device failed.
    done: AtomicBool,
}

/// Convert source samples to the device's channel layout and sample rate
/// so the output callback only copies and converts sample formats.
pub fn prepare_playback_samples(
    samples: &[f32],
    source_rate: u32,
    source_channels: u16,
    device_rate: u32,
    device_channels: u16,
) -> Result<Vec<f32>, PlaybackFailure> {
    if device_rate == 0 || device_channels == 0 {
        return Err(PlaybackFailure::new(
            PlaybackFailureKind::StreamError,
            "output device reported an invalid configuration",
        ));
    }
    if samples.is_empty() || source_rate == 0 || source_channels == 0 {
        return Err(PlaybackFailure::new(
            PlaybackFailureKind::EmptyAudio,
            "playback was asked to play without any audio samples",
        ));
    }

    let source_channels = source_channels as usize;
    let device_channels = device_channels as usize;
    // A trailing partial frame cannot be played; drop it.
    let source_frames = samples.len() / source_channels;
    let usable = &samples[..source_frames * source_channels];

    let channel_at = |frame: usize, channel: usize| -> f32 {
        if source_channels == 1 {
            usable[frame]
        } else if device_channels == 1 {
            let row = &usable[frame * source_channels..(frame + 1) * source_channels];
            row.iter().sum::<f32>() / source_channels as f32
        } else {
            usable[frame * source_channels + channel.min(source_channels - 1)]
        }
    };

    let device_frames = ((source_frames as u64 * device_rate as u64 + source_rate as u64 / 2)
        / source_rate as u64)
        .max(1) as usize;
    let mut prepared = Vec::with_capacity(device_frames * device_channels);
    for frame in 0..device_frames {
        let position = frame as f64 * source_rate as f64 / device_rate as f64;
        let base = (position.floor() as usize).min(source_frames - 1);
        let next = (base + 1).min(source_frames - 1);
        let fraction = (position - base as f64) as f32;
        for channel in 0..device_channels {
            let current = channel_at(base, channel);
            let following = channel_at(next, channel);
            prepared.push(current + (following - current) * fraction);
        }
    }
    Ok(prepared)
}

/// Sample rate the built-in test tone is generated at; playback resamples
/// it to whatever the output device uses.
const TEST_TONE_SAMPLE_RATE: u32 = 48_000;
const TEST_TONE_DURATION_MS: u64 = 2_000;

/// A short, clearly audible tone used to check the output path end to end.
/// Short fades at both ends keep it from starting or ending with a click.
pub fn test_tone_samples(sample_rate: u32, channels: u16) -> Vec<f32> {
    let channels = channels.max(1) as usize;
    let frames = (sample_rate as u64 * TEST_TONE_DURATION_MS / 1000) as usize;
    let fade_frames = ((sample_rate as f64 * 0.01) as usize).max(1);
    let mut samples = Vec::with_capacity(frames * channels);
    for frame in 0..frames {
        let envelope = (frame.min(frames - 1 - frame) as f32 / fade_frames as f32).min(1.0);
        let phase = 2.0 * std::f32::consts::PI * 880.0 * frame as f32 / sample_rate as f32;
        let value = phase.sin() * 0.25 * envelope;
        for _ in 0..channels {
            samples.push(value);
        }
    }
    samples
}

struct ActivePlayback {
    stream: cpal::Stream,
    shared: Arc<SharedPlayback>,
    info: StartedPlayback,
}

/// Everything playback-related that only the playback thread may touch.
struct Session {
    active: Option<ActivePlayback>,
    last: Option<PlaybackSnapshot>,
    next_playback_id: u64,
}

enum PlaybackCommand {
    PlayTestTone {
        app: AppHandle,
        reply: mpsc::Sender<Result<StartedPlayback, PlaybackFailure>>,
    },
    #[allow(dead_code)]
    PlaySamples {
        app: Option<AppHandle>,
        samples: Vec<f32>,
        sample_rate: u32,
        channels: u16,
        reply: mpsc::Sender<Result<StartedPlayback, PlaybackFailure>>,
    },
    Stop {
        app: Option<AppHandle>,
        reply: mpsc::Sender<PlaybackSnapshot>,
    },
    State {
        reply: mpsc::Sender<PlaybackSnapshot>,
    },
}

pub struct PlaybackState {
    commands: mpsc::Sender<PlaybackCommand>,
}

impl PlaybackState {
    pub fn new() -> Self {
        let (commands, receiver) = mpsc::channel();
        std::thread::spawn(move || run_playback_thread(receiver));
        Self { commands }
    }

    /// Play samples (interleaved, at their own rate/channel layout) through
    /// the default output device. Resolves once the device is actually
    /// sounding; completion arrives as a `playback-finished` event.
    #[allow(dead_code)]
    pub fn play(
        &self,
        app: Option<AppHandle>,
        samples: Vec<f32>,
        sample_rate: u32,
        channels: u16,
    ) -> Result<StartedPlayback, PlaybackFailure> {
        let (reply, result) = mpsc::channel();
        self.commands
            .send(PlaybackCommand::PlaySamples {
                app,
                samples,
                sample_rate,
                channels,
                reply,
            })
            .map_err(|_| playback_thread_unavailable())?;
        result.recv().map_err(|_| playback_thread_unavailable())?
    }

    /// Play the built-in test tone through the default output device.
    pub fn play_test_tone(&self, app: AppHandle) -> Result<StartedPlayback, PlaybackFailure> {
        let (reply, result) = mpsc::channel();
        self.commands
            .send(PlaybackCommand::PlayTestTone { app, reply })
            .map_err(|_| playback_thread_unavailable())?;
        result.recv().map_err(|_| playback_thread_unavailable())?
    }

    /// Stop sounding now. Reports the resulting state; a playback that was
    /// sounding also gets a `playback-finished` event marked as stopped.
    pub fn stop(&self, app: Option<AppHandle>) -> PlaybackSnapshot {
        let (reply, result) = mpsc::channel();
        if self
            .commands
            .send(PlaybackCommand::Stop { app, reply })
            .is_err()
        {
            return idle_snapshot();
        }
        result.recv().unwrap_or_else(|_| idle_snapshot())
    }

    /// Current playback state, reaping a playback whose samples the
    /// device has fully consumed (or whose device failed).
    pub fn state(&self) -> PlaybackSnapshot {
        let (reply, result) = mpsc::channel();
        if self
            .commands
            .send(PlaybackCommand::State { reply })
            .is_err()
        {
            return idle_snapshot();
        }
        result.recv().unwrap_or_else(|_| idle_snapshot())
    }
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self::new()
    }
}

fn run_playback_thread(commands: mpsc::Receiver<PlaybackCommand>) {
    let mut session = Session {
        active: None,
        last: None,
        next_playback_id: 1,
    };
    while let Ok(command) = commands.recv() {
        match command {
            PlaybackCommand::PlayTestTone { app, reply } => {
                let tone = test_tone_samples(TEST_TONE_SAMPLE_RATE, 1);
                let _ = reply.send(start_playback(
                    &mut session,
                    Some(app),
                    tone,
                    TEST_TONE_SAMPLE_RATE,
                    1,
                ));
            }
            PlaybackCommand::PlaySamples {
                app,
                samples,
                sample_rate,
                channels,
                reply,
            } => {
                let _ = reply.send(start_playback(
                    &mut session,
                    app,
                    samples,
                    sample_rate,
                    channels,
                ));
            }
            PlaybackCommand::Stop { app, reply } => {
                let _ = reply.send(stop(&mut session, app.as_ref()));
            }
            PlaybackCommand::State { reply } => {
                let _ = reply.send(current_snapshot(&mut session));
            }
        }
    }
}

/// If the active playback reached a terminal state on the device thread
/// (samples consumed, or device failure), drop its stream and remember
/// how it ended so state queries can report it.
fn reap_finished(session: &mut Session) {
    let done = session
        .active
        .as_ref()
        .map(|active| active.shared.done.load(Ordering::SeqCst))
        .unwrap_or(false);
    if !done {
        return;
    }
    let active = session.active.take().expect("active checked above");
    let ActivePlayback {
        stream,
        shared,
        info,
    } = active;
    drop(stream);
    let failure = shared
        .failure
        .lock()
        .map(|mut slot| slot.take())
        .unwrap_or(None);
    let status = if failure.is_some() {
        PlaybackStatus::Error
    } else {
        PlaybackStatus::Finished
    };
    session.last = Some(snapshot_from(&info, status));
}

fn current_snapshot(session: &mut Session) -> PlaybackSnapshot {
    reap_finished(session);
    match &session.active {
        Some(active) => snapshot_from(&active.info, PlaybackStatus::Playing),
        None => session.last.clone().unwrap_or_else(idle_snapshot),
    }
}

fn stop(session: &mut Session, app: Option<&AppHandle>) -> PlaybackSnapshot {
    reap_finished(session);
    if let Some(active) = session.active.take() {
        let ActivePlayback {
            stream,
            shared,
            info,
        } = active;
        // Claim the terminal transition before dropping the stream so a
        // racing callback cannot also report the finish.
        let already_done = shared.done.swap(true, Ordering::SeqCst);
        drop(stream);
        session.last = Some(snapshot_from(&info, PlaybackStatus::Finished));
        if !already_done {
            if let Some(app) = app {
                let _ = app.emit("playback-finished", finished_from(&info, true));
            }
        }
    }
    current_snapshot(session)
}

fn build_output_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: Arc<SharedPlayback>,
    app: Option<AppHandle>,
    finished: FinishedPlayback,
    convert: impl Fn(f32) -> T + Send + 'static,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample + Send + Sync + 'static,
{
    let data_shared = Arc::clone(&shared);
    let data_app = app.clone();
    let data_finished = finished.clone();
    let error_shared = Arc::clone(&shared);
    let error_app = app.clone();
    let error_playback_id = finished.playback_id;
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let exhausted = {
                let Ok(mut cursor) = data_shared.cursor.lock() else {
                    return;
                };
                fill_output(&mut cursor, data, &convert);
                cursor.is_exhausted()
            };
            if exhausted && !data_shared.done.swap(true, Ordering::SeqCst) {
                if let Some(app) = &data_app {
                    let _ = app.emit("playback-finished", data_finished.clone());
                }
            }
        },
        move |error: cpal::StreamError| {
            if error_shared.done.swap(true, Ordering::SeqCst) {
                return;
            }
            let failure = failure_from_stream_error(error).for_playback(error_playback_id);
            if let Ok(mut slot) = error_shared.failure.lock() {
                *slot = Some(failure.clone());
            }
            if let Some(app) = &error_app {
                let _ = app.emit("playback-error", failure);
            }
        },
        None,
    )
}

fn start_playback(
    session: &mut Session,
    app: Option<AppHandle>,
    samples: Vec<f32>,
    sample_rate: u32,
    channels: u16,
) -> Result<StartedPlayback, PlaybackFailure> {
    let device = cpal::default_host().default_output_device();
    start_on_device(session, app, device, samples, sample_rate, channels)
}

fn start_on_device(
    session: &mut Session,
    app: Option<AppHandle>,
    device: Option<cpal::Device>,
    samples: Vec<f32>,
    sample_rate: u32,
    channels: u16,
) -> Result<StartedPlayback, PlaybackFailure> {
    reap_finished(session);
    if session.active.is_some() {
        return Err(PlaybackFailure::new(
            PlaybackFailureKind::AlreadyPlaying,
            "a playback is already in progress",
        ));
    }
    if samples.is_empty() || sample_rate == 0 || channels == 0 {
        return Err(PlaybackFailure::new(
            PlaybackFailureKind::EmptyAudio,
            "playback was asked to play without any audio samples",
        ));
    }

    let device = device.ok_or_else(|| {
        PlaybackFailure::new(
            PlaybackFailureKind::NoDevice,
            "no default output device is available",
        )
    })?;
    let device_name = device
        .name()
        .unwrap_or_else(|_| "default output device".to_string());
    let supported = device.default_output_config().map_err(|error| {
        let detail = error.to_string();
        let kind = match error {
            cpal::DefaultStreamConfigError::DeviceNotAvailable => PlaybackFailureKind::NoDevice,
            _ => classify_error_text(&detail),
        };
        PlaybackFailure::new(kind, detail)
    })?;
    let device_rate = supported.sample_rate().0;
    let device_channels = supported.channels();
    let config = supported.config();

    let prepared = prepare_playback_samples(
        &samples,
        sample_rate,
        channels,
        device_rate,
        device_channels,
    )?;
    let frames = prepared.len() / device_channels.max(1) as usize;
    let duration_ms = if device_rate > 0 {
        (frames as u64 * 1000) / device_rate as u64
    } else {
        0
    };

    let playback_id = session.next_playback_id;
    session.next_playback_id += 1;
    let info = StartedPlayback {
        playback_id,
        device_name,
        sample_rate: device_rate,
        channels: device_channels,
        duration_ms,
    };
    let finished = finished_from(&info, false);
    let shared = Arc::new(SharedPlayback {
        cursor: Mutex::new(PlaybackCursor::new(prepared)),
        failure: Mutex::new(None),
        done: AtomicBool::new(false),
    });

    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => build_output_stream::<f32>(
            &device,
            &config,
            Arc::clone(&shared),
            app.clone(),
            finished.clone(),
            |s| s,
        ),
        cpal::SampleFormat::I16 => build_output_stream::<i16>(
            &device,
            &config,
            Arc::clone(&shared),
            app.clone(),
            finished.clone(),
            |s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16,
        ),
        cpal::SampleFormat::U16 => build_output_stream::<u16>(
            &device,
            &config,
            Arc::clone(&shared),
            app.clone(),
            finished.clone(),
            |s| (((s.clamp(-1.0, 1.0) + 1.0) / 2.0) * u16::MAX as f32) as u16,
        ),
        other => {
            return Err(PlaybackFailure::new(
                PlaybackFailureKind::StreamError,
                format!("unsupported output sample format: {other}"),
            ));
        }
    }
    .map_err(failure_from_build_error)?;

    stream.play().map_err(failure_from_play_error)?;

    if let Some(app) = &app {
        let _ = app.emit("playback-started", info.clone());
    }
    session.last = None;
    session.active = Some(ActivePlayback {
        stream,
        shared,
        info: info.clone(),
    });
    Ok(info)
}

fn playback_thread_unavailable() -> PlaybackFailure {
    PlaybackFailure::new(
        PlaybackFailureKind::StreamError,
        "audio playback is unavailable",
    )
}

#[tauri::command]
pub fn play_test_tone(
    app: AppHandle,
    state: State<'_, PlaybackState>,
) -> Result<StartedPlayback, PlaybackFailure> {
    state.play_test_tone(app)
}

#[tauri::command]
pub fn stop_playback(app: AppHandle, state: State<'_, PlaybackState>) -> PlaybackSnapshot {
    state.stop(Some(app))
}

#[tauri::command]
pub fn playback_state(state: State<'_, PlaybackState>) -> PlaybackSnapshot {
    state.state()
}

#[cfg(test)]
#[cfg(test)]
mod tests;
