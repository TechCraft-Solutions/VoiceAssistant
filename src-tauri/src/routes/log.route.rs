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


