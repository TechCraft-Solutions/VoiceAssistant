/* sys lib */
use std::sync::{Arc, Mutex};
use tauri::Manager;

/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;

/* controllers */
use crate::controllers::voice::VoiceController;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::tts_config::TtsConfig;

/* routes */
use crate::routes::{
  command_route::{loadCommands, saveCommands, setCommands},
  tts_route::{loadTtsConfig, saveTtsConfig, speakText},
  voice_route::{startVoiceRecognition, stopVoiceRecognition},
};

/* services */
use crate::services::{
  command_executor::CommandExecutor, tts::TtsService, voice_recognizer::VoiceRecognizer,
};

#[cfg_attr(mobile, tauri::mobileEntryPoint)]
#[allow(non_snake_case)]
pub fn run() {
  let voskModelPath = "../vosk_model/vosk-model-small-en-us-0.15";

  tauri::Builder::default()
    .setup(move |app| {
      let appHandle = app.handle().clone();
      let commandExecutor = Arc::new(Mutex::new(CommandExecutor::new(appHandle.clone())));
      let voiceRecognizer =
        VoiceRecognizer::new(voskModelPath, commandExecutor.clone(), appHandle.clone())
          .expect("Failed to initialize VoiceRecognizer");

      let voiceController = Mutex::new(VoiceController::new(voiceRecognizer));

      let initialTtsConfig = FileHelper::loadTtsConfigFromFile(&appHandle.clone())
        .unwrap_or_else(|_| TtsConfig::default());
      let ttsService = Arc::new(Mutex::new(TtsService::new(initialTtsConfig)));

      app.manage(voiceController);
      app.manage(commandExecutor);
      app.manage(ttsService);
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      startVoiceRecognition,
      stopVoiceRecognition,
      setCommands,
      saveCommands,
      loadCommands,
      saveTtsConfig,
      loadTtsConfig,
      speakText
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
