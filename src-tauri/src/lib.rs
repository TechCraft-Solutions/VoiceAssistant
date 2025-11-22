/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;
pub mod traits;

/* sys lib */
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* routes */
use routes::{
  character_window::{
    closeCharacterWindow, createCharacterWindow, getCharacterWindowPosition, hideCharacterWindow,
    setCharacterEmotion, setCharacterWindowPosition, showCharacterWindow, toggleCharacterWindow,
  },
  command::{loadCommands, saveCommands},
  settings::{getOllamaAvailableModels, loadSettings, openFolderDialog, saveSettings},
  vlm::{listWindows, processVlmRequest, switchToVlmMode},
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, voice::VoiceController,
};

/* helpers */
use crate::helpers::{common::CommonHelper, file::FileHelper};

/* models */
use crate::models::{
  ai_config::AiConfig, settings::SettingsModel, stt_config::SttConfig, tts_config::TtsConfig,
  voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, command::CommandService, settings::SettingsService, stt::SttService,
  tts::TtsService, vlm::VlmService, vlm_command::VlmCommandService, voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub vlmService: Arc<TokioMutex<VlmService>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(non_snake_case)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .setup(move |app| {
      let appHandle = app.handle().clone();

      let commandService = Arc::new(TokioMutex::new(CommandService::new(appHandle.clone())));

      {
        let commandServiceClone = commandService.clone();
        let appHandleClone = appHandle.clone();
        tauri::async_runtime::spawn(async move {
          let service = commandServiceClone.lock().await;
          if let Err(e) = service.initialize().await {
            println!("Failed to initialize command service: {}", e);
            CommonHelper::emitUserError(
              &appHandleClone,
              "Failed to initialize voice commands. Some features may not work properly.",
            );
          }
        });
      }

      let initialSettings = match FileHelper::loadSettingsFromFile(&appHandle) {
        Ok(settings) => settings,
        Err(e) => {
          println!("Failed to load settings from file: {}", e);
          CommonHelper::emitUserError(
            &appHandle,
            "Unable to load your settings. Using default settings instead.",
          );
          SettingsModel::default()
        }
      };
      let initialSettingsClone = initialSettings.clone();
      let mut voiceConfig = VoiceConfig::default();
      voiceConfig.setFromSettings(&initialSettingsClone);
      let settings = Arc::new(TokioMutex::new(initialSettings));

      let ttsService = Arc::new(TokioMutex::new(TtsService::new(TtsConfig::default())));

      let aiService = Arc::new(TokioMutex::new(AiService::new(AiConfig::default())));

      let vlmCommandService = Arc::new(TokioMutex::new(VlmCommandService::new(Some(
        appHandle.clone(),
      ))));

      let vlmService = Arc::new(TokioMutex::new(VlmService::new(
        crate::models::vlm_config::VlmConfig::default(),
      )));

      let sttService = Arc::new(TokioMutex::new(SttService::new(
        SttConfig::default(),
        voiceConfig.clone(),
      )));

      let mut voiceService =
        VoiceService::new(voiceConfig, commandService.clone(), sttService.clone());
      voiceService.setFromSettings(&initialSettingsClone);
      voiceService.setServices(
        appHandle.clone(),
        ttsService.clone(),
        aiService.clone(),
        vlmService.clone(),
        vlmCommandService.clone(),
      );
      let voiceServiceArc = Arc::new(TokioMutex::new(voiceService));

      let voiceController = Arc::new(TokioMutex::new(VoiceController::new(
        voiceServiceArc.clone(),
      )));
      let commandController = Arc::new(TokioMutex::new(CommandController::new(
        commandService.clone(),
      )));

      let settingsService = Arc::new(SettingsService::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
        aiService.clone(),
        vlmService.clone(),
        settings.clone(),
      ));

      {
        let settingsService = settingsService.clone();
        let initialSettingsClone = initialSettingsClone.clone();
        tauri::async_runtime::spawn(async move {
          settingsService.updateServices(&initialSettingsClone, &SettingsModel::default());
        });
      }

      let settingsController = Arc::new(TokioMutex::new(SettingsController::new(
        settingsService.clone(),
        aiService.clone(),
      )));

      let appState = AppState {
        settingsController,
        voiceController,
        commandController,
        vlmService,
      };

      let appHandle = app.handle().clone();
      let settingsForInit = settings.clone();
      tauri::async_runtime::spawn(async move {
        let settingsGuard = settingsForInit.lock().await;
        if settingsGuard.showCharacterWindow {
          if let Err(e) = createCharacterWindow(appHandle).await {
            println!("Failed to create character window: {}", e);
          } else {
            if let Err(e) = showCharacterWindow().await {
              println!("Failed to show character window: {}", e);
            }
          }
        }
      });

      app.manage(appState);
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      closeCharacterWindow,
      createCharacterWindow,
      getCharacterWindowPosition,
      setCharacterWindowPosition,
      showCharacterWindow,
      hideCharacterWindow,
      toggleCharacterWindow,
      setCharacterEmotion,
      startVoiceRecognition,
      stopVoiceRecognition,
      saveCommands,
      loadCommands,
      loadSettings,
      saveSettings,
      getOllamaAvailableModels,
      openFolderDialog,
      listWindows,
      processVlmRequest,
      switchToVlmMode,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
