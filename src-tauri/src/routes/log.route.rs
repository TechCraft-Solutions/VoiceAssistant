/* sys lib */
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
