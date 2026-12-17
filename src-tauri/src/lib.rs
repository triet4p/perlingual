mod capture;
mod diagnostics;
mod observation_summaries;
mod playback;
mod reply;
mod session_deletion;
mod session_history;
mod session_store;
mod speech;
mod storage;
mod transcription;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(capture::CaptureState::default())
        .manage(playback::PlaybackState::default())
        .manage(transcription::TranscriptionState::default())
        .manage(reply::ReplyState::default())
        .manage(speech::SpeechState::default())
        .invoke_handler(tauri::generate_handler![
            capture::start_capture,
            capture::stop_capture,
            playback::play_test_tone,
            playback::stop_playback,
            playback::playback_state,
            transcription::transcribe_last_turn,
            reply::ask_follow_up,
            speech::speak_reply,
            storage::storage_status,
            session_store::store_session,
            session_store::list_observations_for_selection,
            session_history::list_sessions,
            session_history::get_session,
            session_deletion::delete_session,
            session_deletion::wipe_all_learning_data,
            diagnostics::write_diagnostic_log
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Perlingual application");
}
