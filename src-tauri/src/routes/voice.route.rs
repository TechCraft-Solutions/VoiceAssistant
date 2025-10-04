/* sys lib */
use std::sync::Mutex;
use tauri::State;

/* models */
use crate::models::response::Response;

/* controllers */
use crate::controllers::voice::VoiceController;

#[tauri::command]
#[allow(non_snake_case)]
pub fn startVoiceRecognition(voiceController: State<Mutex<VoiceController>>) -> Response {
  let mut controller = voiceController.lock().unwrap();
  controller.startVoiceRecognition()
}

#[tauri::command]
#[allow(non_snake_case)]
pub fn stopVoiceRecognition(voiceController: State<Mutex<VoiceController>>) -> Response {
  let mut controller = voiceController.lock().unwrap();
  controller.stopVoiceRecognition()
}
