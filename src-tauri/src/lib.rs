/* sys lib */
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;

/* routes */
use routes::{
  command::{loadCommands, saveCommands},
  settings::{getOllamaAvailableModels, loadSettings, openFolderDialog, saveSettings},
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, voice::VoiceController,
};

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{ai_config::AiConfig, settings::SettingsModel, tts_config::TtsConfig};

/* services */
use crate::services::{
  ai::AiService, command::CommandService, settings::SettingsService, tts::TtsService,
  voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
}

#[cfg_attr(mobile, tauri::mobileEntryPoint)]
#[allow(non_snake_case)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .setup(move |app| {
      let appHandle = app.handle().clone();

      let commandService = Arc::new(Mutex::new(CommandService::new(appHandle.clone())));

      let initialSettings = match FileHelper::loadSettingsFromFile(&appHandle) {
        Ok(settings) => settings,
        Err(e) => {
          println!("Failed to load settings from file, using defaults: {}", e);
          SettingsModel::default()
        }
      };
      let voiceConfig = initialSettings.toVoiceConfig();
      let settings = Arc::new(Mutex::new(initialSettings));

      let ttsService = Arc::new(TokioMutex::new(TtsService::new(TtsConfig::default())));

      let aiService = Arc::new(TokioMutex::new(AiService::new(AiConfig::default())));

      let voiceServiceResult = VoiceService::new(
        &voiceConfig,
        commandService.clone(),
        ttsService.clone(),
        aiService.clone(),
        appHandle.clone(),
        settings.clone(),
      );
      let voiceService = match voiceServiceResult {
        Ok(service) => service,
        Err(e) => {
          println!("Failed to initialize VoiceService: {}", e);
          panic!("Failed to initialize VoiceService: {}", e);
        }
      };
      let voiceServiceArc = Arc::new(Mutex::new(voiceService));

      let voiceController = Arc::new(TokioMutex::new(VoiceController::new(
        voiceServiceArc.clone(),
      )));
      let commandController = Arc::new(TokioMutex::new(CommandController::new(
        commandService.clone(),
      )));

      let settingsService = Arc::new(Mutex::new(SettingsService::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
        aiService.clone(),
        settings.clone(),
      )));

      let settingsController = Arc::new(TokioMutex::new(SettingsController::new(
        settingsService.clone(),
        aiService.clone(),
      )));

      let appState = AppState {
        settingsController,
        voiceController,
        commandController,
      };

      app.manage(appState);
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      startVoiceRecognition,
      stopVoiceRecognition,
      saveCommands,
      loadCommands,
      loadSettings,
      saveSettings,
      getOllamaAvailableModels,
      openFolderDialog,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
