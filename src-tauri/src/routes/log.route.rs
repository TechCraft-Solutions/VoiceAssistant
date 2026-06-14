/* sys lib */
use crate::helpers::debug_logger::EnhancedLogEntry;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn write_log_file(
  level: String,
  message: String,
  data: Option<String>,
  state: State<'_, AppState>,
) -> Result<(), String> {
  state.logger.log_to_file(&level, &message, data.as_deref());
  Ok(())
}

#[tauri::command]
pub fn write_enhanced_log(
  level: String,
  category: String,
  message: String,
  context: Option<String>,
  operation_id: Option<String>,
  data: Option<String>,
  state: State<'_, AppState>,
) -> Result<(), String> {
  let entry = EnhancedLogEntry {
    level,
    category,
    message,
    timestamp: chrono::Utc::now().to_rfc3339(),
    context,
    operation_id,
    data,
  };
  let _ = state.logger.log_entry(entry);
  Ok(())
}

//Removed duplicate command
pub fn get_log_files(state: State<'_, AppState>) -> Result<Vec<String>, String> {
  let log_dir = state
    .logger
    .get_log_dir()
    .ok_or("Log directory not available")?;

  let mut files = Vec::new();
  if let Ok(entries) = std::fs::read_dir(log_dir) {
    for entry in entries.flatten() {
      if let Some(name) = entry.path().to_str() {
        files.push(name.to_string());
      }
    }
  }

  Ok(files)
}

//Removed duplicate command
pub fn read_log_file(path: String, lines: Option<usize>) -> Result<String, String> {
  let limit = lines.unwrap_or(1000);
  let content =
    std::fs::read_to_string(&path).map_err(|e| format!("Failed to read log file: {}", e))?;

  let all_lines: Vec<&str> = content.lines().collect();
  let start = if all_lines.len() > limit {
    all_lines.len() - limit
  } else {
    0
  };
  let selected_lines = &all_lines[start..];

  Ok(selected_lines.join("\n"))
}
