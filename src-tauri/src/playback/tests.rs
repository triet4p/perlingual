use super::*;

fn empty_session() -> Session {
    Session {
        active: None,
        last: None,
        next_playback_id: 1,
    }
}

#[test]
fn prepare_passes_same_rate_stereo_through() {
    let samples = vec![0.5, -0.25, 0.1, 0.0];
    let prepared = prepare_playback_samples(&samples, 48_000, 2, 48_000, 2).expect("prepares");
    assert_eq!(prepared, samples);
}

#[test]
fn prepare_duplicates_mono_and_downmixes_to_mono() {
    let mono = prepare_playback_samples(&[0.4, -0.2], 48_000, 1, 48_000, 2).expect("prepares");
    assert_eq!(mono, vec![0.4, 0.4, -0.2, -0.2]);

    let stereo =
        prepare_playback_samples(&[0.6, 0.2, -0.4, 0.4], 48_000, 2, 48_000, 1).expect("prepares");
    assert_eq!(stereo, vec![0.4, 0.0]);
}

#[test]
fn prepare_resamples_down_and_interpolates_up() {
    let down =
        prepare_playback_samples(&[1.0, 0.5, -1.0, 0.25], 48_000, 1, 24_000, 1).expect("prepares");
    assert_eq!(down, vec![1.0, -1.0]);

    let up = prepare_playback_samples(&[0.0, 1.0], 24_000, 1, 48_000, 1).expect("prepares");
    assert_eq!(up.len(), 4);
    assert_eq!(up[0], 0.0);
    assert!(
        (up[1] - 0.5).abs() < 1e-6,
        "midpoint interpolates: {}",
        up[1]
    );
    assert_eq!(up[2], 1.0);
}

#[test]
fn prepare_trims_partial_final_frame() {
    let prepared =
        prepare_playback_samples(&[0.5, 0.25, 9.0], 48_000, 2, 48_000, 2).expect("prepares");
    assert_eq!(prepared, vec![0.5, 0.25]);
}

#[test]
fn prepare_rejects_empty_audio_and_bad_layouts() {
    let error = prepare_playback_samples(&[], 48_000, 1, 48_000, 1)
        .err()
        .expect("empty is an error");
    assert_eq!(error.kind, PlaybackFailureKind::EmptyAudio);

    let error = prepare_playback_samples(&[0.5], 48_000, 0, 48_000, 1)
        .err()
        .expect("zero channels is an error");
    assert_eq!(error.kind, PlaybackFailureKind::EmptyAudio);

    let error = prepare_playback_samples(&[0.5], 48_000, 1, 0, 1)
        .err()
        .expect("zero device rate is an error");
    assert_eq!(error.kind, PlaybackFailureKind::StreamError);
}

#[test]
fn test_tone_has_expected_length_and_no_click_edges() {
    let samples = test_tone_samples(48_000, 2);
    assert_eq!(samples.len(), 96_000 * 2);
    let peak = samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
    assert!(peak > 0.2 && peak <= 0.25 + 1e-6, "peak: {peak}");
    // Fade-in starts at silence.
    assert_eq!(samples[0], 0.0);
    assert_eq!(samples[1], 0.0);
}

#[test]
fn fill_output_converts_pads_and_reports_exhaustion() {
    let mut cursor = PlaybackCursor::new(vec![0.5, -0.5, 0.25]);
    let mut data = vec![9i16; 2];
    fill_output(&mut cursor, &mut data, &|s: f32| (s * 1000.0) as i16);
    assert_eq!(data, vec![500, -500]);
    assert!(!cursor.is_exhausted());

    let mut data = vec![9i16; 4];
    fill_output(&mut cursor, &mut data, &|s: f32| (s * 1000.0) as i16);
    assert_eq!(data, vec![250, 0, 0, 0]);
    assert!(cursor.is_exhausted());

    let mut data = vec![9i16; 2];
    fill_output(&mut cursor, &mut data, &|s: f32| (s * 1000.0) as i16);
    assert_eq!(data, vec![0, 0]);
}

#[test]
fn classify_permission_denied_access_denied_hresult() {
    assert_eq!(
        classify_error_text("Access Denied (0x80070005)"),
        PlaybackFailureKind::PermissionDenied
    );
}

#[test]
fn classify_device_invalidated_is_disconnected() {
    assert_eq!(
        classify_error_text("AUDCLNT_E_DEVICE_INVALIDATED (0x88890004)"),
        PlaybackFailureKind::DeviceDisconnected
    );
    assert_eq!(
        classify_error_text("the output device was disconnected"),
        PlaybackFailureKind::DeviceDisconnected
    );
}

#[test]
fn classify_missing_device_is_no_device() {
    assert_eq!(
        classify_error_text("The requested device is not available."),
        PlaybackFailureKind::NoDevice
    );
    assert_eq!(
        classify_error_text("no output device is available"),
        PlaybackFailureKind::NoDevice
    );
}

#[test]
fn build_and_play_device_not_available_is_no_device() {
    assert_eq!(
        failure_from_build_error(cpal::BuildStreamError::DeviceNotAvailable).kind,
        PlaybackFailureKind::NoDevice
    );
    assert_eq!(
        failure_from_play_error(cpal::PlayStreamError::DeviceNotAvailable).kind,
        PlaybackFailureKind::NoDevice
    );
}

#[test]
fn stream_device_not_available_is_disconnected() {
    assert_eq!(
        failure_from_stream_error(cpal::StreamError::DeviceNotAvailable).kind,
        PlaybackFailureKind::DeviceDisconnected
    );
}

#[test]
fn classify_unknown_error_is_stream_error() {
    assert_eq!(
        classify_error_text("A backend-specific error has occurred"),
        PlaybackFailureKind::StreamError
    );
}

#[test]
fn snapshot_keeps_terminal_facts_for_finished_and_error() {
    let info = StartedPlayback {
        playback_id: 7,
        device_name: "Speakers".to_string(),
        sample_rate: 48_000,
        channels: 2,
        duration_ms: 2_000,
    };
    let finished = snapshot_from(&info, PlaybackStatus::Finished);
    assert_eq!(finished.status, PlaybackStatus::Finished);
    assert_eq!(finished.playback_id, Some(7));
    assert_eq!(finished.device_name.as_deref(), Some("Speakers"));
    assert_eq!(finished.duration_ms, 2_000);

    let failed = snapshot_from(&info, PlaybackStatus::Error);
    assert_eq!(failed.status, PlaybackStatus::Error);
    assert_eq!(failed.playback_id, Some(7));
}

#[test]
fn start_without_output_device_is_guided_error_and_stays_idle() {
    let mut session = empty_session();
    let error = start_on_device(&mut session, None, None, vec![0.5; 480], 48_000, 1)
        .err()
        .expect("no device is an error");
    assert_eq!(error.kind, PlaybackFailureKind::NoDevice);
    assert_eq!(current_snapshot(&mut session).status, PlaybackStatus::Idle);
}

#[test]
fn start_with_empty_audio_is_an_error_before_touching_devices() {
    let mut session = empty_session();
    let error = start_on_device(&mut session, None, None, vec![], 48_000, 1)
        .err()
        .expect("empty audio is an error");
    assert_eq!(error.kind, PlaybackFailureKind::EmptyAudio);
    assert_eq!(current_snapshot(&mut session).status, PlaybackStatus::Idle);
}

#[test]
fn playback_state_starts_idle() {
    let state = PlaybackState::new();
    assert_eq!(state.state().status, PlaybackStatus::Idle);
}

fn wait_for_done(session: &Session, deadline: std::time::Instant) {
    loop {
        let done = session
            .active
            .as_ref()
            .map(|active| active.shared.done.load(Ordering::SeqCst))
            .unwrap_or(false);
        if done || session.active.is_none() {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "playback did not finish before the deadline"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Real-device check: play the test tone on the default output device,
/// require the samples to be consumed to the end (finished), then
/// require a second playback to start and stop cleanly. Run manually
/// on a machine with speakers or headphones.
#[test]
#[ignore = "requires a real output device"]
fn live_test_tone_plays_to_finish_and_replays() {
    let mut session = empty_session();
    let started = start_playback(
        &mut session,
        None,
        test_tone_samples(TEST_TONE_SAMPLE_RATE, 1),
        TEST_TONE_SAMPLE_RATE,
        1,
    )
    .expect("test tone starts on the default output device");
    assert!(started.sample_rate > 0);
    assert!(started.channels > 0);
    assert_eq!(started.duration_ms, TEST_TONE_DURATION_MS);

    // While sounding, the snapshot must say "playing", and a second
    // play must be refused.
    assert_eq!(
        current_snapshot(&mut session).status,
        PlaybackStatus::Playing
    );
    let refused = start_playback(
        &mut session,
        None,
        test_tone_samples(TEST_TONE_SAMPLE_RATE, 1),
        TEST_TONE_SAMPLE_RATE,
        1,
    )
    .err()
    .expect("second concurrent playback is refused");
    assert_eq!(refused.kind, PlaybackFailureKind::AlreadyPlaying);

    let deadline =
        std::time::Instant::now() + std::time::Duration::from_millis(TEST_TONE_DURATION_MS + 5_000);
    wait_for_done(&session, deadline);
    let snapshot = current_snapshot(&mut session);
    assert_eq!(snapshot.status, PlaybackStatus::Finished);
    assert_eq!(snapshot.playback_id, Some(started.playback_id));

    // Recovery: after finishing, playback starts again on a fresh
    // device lookup, and stopping it lands in "finished" too.
    let again = start_playback(
        &mut session,
        None,
        test_tone_samples(TEST_TONE_SAMPLE_RATE, 1),
        TEST_TONE_SAMPLE_RATE,
        1,
    )
    .expect("playback starts again after finishing");
    assert_ne!(again.playback_id, started.playback_id);
    let stopped = stop(&mut session, None);
    assert_eq!(stopped.status, PlaybackStatus::Finished);
    assert_eq!(stopped.playback_id, Some(again.playback_id));
    assert!(session.active.is_none());
}
