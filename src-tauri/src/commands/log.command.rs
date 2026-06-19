#[tauri::command]
pub fn write_log_file(
  _level: String,
  _message: String,
  _data: Option<String>,
) -> Result<(), String> {
  Ok(())
}

#[tauri::command]
pub fn write_enhanced_log(
  _level: String,
  _category: String,
  _message: String,
  _context: Option<String>,
  _operation_id: Option<String>,
  _data: Option<String>,
) -> Result<(), String> {
  Ok(())
}

#[tauri::command]
pub fn log_message(_level: String, _message: String) -> Result<(), String> {
  Ok(())
}
