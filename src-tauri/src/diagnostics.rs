//! Structured diagnostic log sink: one JSON line per speaking turn.
//!
//! The UI hands over a single-line JSON record per turn (identifiers,
//! failure kinds, stage durations, and content lengths only — never speech
//! or reply text). This command appends that line to the diagnostic log
//! file and mirrors it to stderr so a development terminal shows the same
//! readable record. A log location can be pinned with the
//! `PERLINGUAL_DIAGNOSTIC_LOG` environment variable; otherwise the file
//! lives in the app-local `logs` folder.
//!
//! The log is an observation aid for comparing runs under stated
//! conditions, not a learning record and not a speed gate.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// Environment variable overriding the diagnostic log file location. A
/// relative value is resolved against the current working directory.
pub const LOG_ENV_VAR: &str = "PERLINGUAL_DIAGNOSTIC_LOG";

const LOG_DIR_NAME: &str = "logs";
const LOG_FILENAME: &str = "perlingual-diagnostic.jsonl";

fn resolve_log_path(app: &AppHandle) -> PathBuf {
    if let Ok(value) = std::env::var(LOG_ENV_VAR) {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            return path;
        }
        return std::env::current_dir()
            .unwrap_or_default()
            .join(path);
    }
    if let Ok(dir) = app.path().app_local_data_dir() {
        return dir.join(LOG_DIR_NAME).join(LOG_FILENAME);
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.parent()
                .map(|parent| parent.join(LOG_DIR_NAME).join(LOG_FILENAME))
        })
        .unwrap_or_else(|| PathBuf::from(LOG_FILENAME))
}

/// Append one entry as exactly one line. Anything that is not a single
/// non-empty line is refused, so a malformed record can never fragment
/// the log's one-record-per-line shape.
fn append_entry(writer: &mut dyn Write, entry: &str) -> Result<(), String> {
    let entry = entry.trim();
    if entry.is_empty() || entry.contains('\n') || entry.contains('\r') {
        return Err("diagnostic log entry must be one non-empty line".to_string());
    }
    writeln!(writer, "{entry}")
        .map_err(|_| "could not write the diagnostic log".to_string())
}

/// Append one turn's diagnostic record to the log file.
#[tauri::command]
pub fn write_diagnostic_log(app: AppHandle, entry: String) -> Result<(), String> {
    let path = resolve_log_path(&app);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|_| "could not create the diagnostic log folder".to_string())?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|_| "could not open the diagnostic log".to_string())?;
    append_entry(&mut file, &entry)?;
    eprintln!("{}", entry.trim());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_entry_writes_one_line_per_entry() {
        let mut sink: Vec<u8> = Vec::new();
        append_entry(&mut sink, r#"{"turn_id":1}"#).expect("first entry");
        append_entry(&mut sink, r#"{"turn_id":2}"#).expect("second entry");
        assert_eq!(
            String::from_utf8(sink).expect("utf8"),
            "{\"turn_id\":1}\n{\"turn_id\":2}\n"
        );
    }

    #[test]
    fn append_entry_refuses_blank_and_multiline_entries() {
        let mut sink: Vec<u8> = Vec::new();
        assert!(append_entry(&mut sink, "  ").is_err());
        assert!(append_entry(&mut sink, "one\ntwo").is_err());
        assert!(sink.is_empty());
    }
}
