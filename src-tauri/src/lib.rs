/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;
pub mod traits;

/* sys lib */
use std::collections::HashSet;
use std::sync::Arc;
use tauri::AppHandle;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* routes */
use routes::{
  command::{loadCommands, saveCommands},
  settings::{
    getDeviceType, getOllamaAvailableModels, loadSettings, openFileDialog, openFolderDialog,
    saveSettings,
  },
  tauri_stt::{getInputDevices, startTauriSttRecognition, stopTauriSttRecognition},
  vlm::{listWindows, processVlmRequest, startVlmRecognition, stopVlmRecognition},
  voice::{startApplicationOnlyRecognition, startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, vlm::VlmController,
  voice::VoiceController,
};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger, file::FileHelper};

/* models */
use crate::models::{
  ai_config::AiConfig, settings::SettingsModel, stt_config::SttConfig, tts_config::TtsConfig,
  vlm_config::VlmConfig, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, character_window::CharacterWindowService, command::CommandService,
  debug_window::DebugWindowService, music::MusicService, search::SearchService,
  settings::SettingsService, stt::SttService, tts::TtsService, vlm::VlmService,
  vlm_command::VlmCommandService, voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub vlmController: Arc<TokioMutex<VlmController>>,
  pub debugWindowService: Arc<TokioMutex<DebugWindowService>>,
  pub characterWindowService: Arc<TokioMutex<CharacterWindowService>>,
  pub vlmService: Arc<TokioMutex<VlmService>>,
  pub musicService: Arc<TokioMutex<MusicService>>,
  pub searchService: Arc<TokioMutex<SearchService>>,
  pub logger: Logger,
  pub debugWindow: Arc<TokioMutex<HashSet<String>>>,
  pub characterWindow: Arc<TokioMutex<HashSet<String>>>,
  pub appHandle: Arc<TokioMutex<AppHandle>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(non_snake_case)]
pub fn run() {
  #[cfg(target_os = "linux")]
  {
    std::env::set_var("ALSA_CONF_PATH", "/dev/null");
    std::env::set_var("PULSE_LATENCY_MSEC", "60");
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    std::env::set_var("WEBKIT_FORCE_SANDBOX", "0");
  }

  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_stt::init())
    .setup(move |app| {
      let appHandle = app.handle().clone();

      let logger = Logger::new(appHandle.clone());

      let commandService = Arc::new(TokioMutex::new(CommandService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      {
        let commandServiceClone = commandService.clone();
        let appHandleClone = appHandle.clone();
        let loggerClone = logger.clone();
        tauri::async_runtime::spawn(async move {
          let service = commandServiceClone.lock().await;
          if let Err(e) = service.initialize().await {
            loggerClone.error(&format!("Failed to initialize command service: {}", e));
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
          logger.error(&format!("Failed to load settings from file: {}", e));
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
      let voiceConfigClone = voiceConfig.clone();
      let settings = Arc::new(TokioMutex::new(initialSettings));

      let ttsService = Arc::new(TokioMutex::new({
        TtsService::new(
          TtsConfig::default(),
          logger.clone(),
          Some(appHandle.clone()),
        )
      }));

      let aiService = Arc::new(TokioMutex::new({
        AiService::new(AiConfig::default(), logger.clone())
      }));

      let _vlmCommandService = Arc::new(TokioMutex::new({
        VlmCommandService::new(Some(appHandle.clone()), logger.clone())
      }));

      let vlmService = Arc::new(TokioMutex::new({
        VlmService::new(VlmConfig::default(), logger.clone())
      }));

      let musicService = Arc::new(TokioMutex::new(MusicService::new(logger.clone())));
      {
        let musicServiceClone = musicService.clone();
        tauri::async_runtime::spawn(async move {
          let service = musicServiceClone.lock().await;
          service.initialize();
        });
      }

      let sttService = Arc::new(TokioMutex::new({
        SttService::new(
          appHandle.clone(),
          SttConfig::default(),
          voiceConfig.clone(),
          logger.clone(),
        )
      }));

      let searchService = Arc::new(TokioMutex::new(SearchService::new(logger.clone())));

      let mut voiceService = VoiceService::new(
        voiceConfig,
        commandService.clone(),
        sttService.clone(),
        logger.clone(),
      );
      voiceService.setFromSettings(&initialSettingsClone);
      voiceService.setServices(
        appHandle.clone(),
        ttsService.clone(),
        aiService.clone(),
        searchService.clone(),
      );
      let voiceServiceArc = Arc::new(TokioMutex::new(voiceService));

      let debugWindowService = Arc::new(TokioMutex::new(DebugWindowService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      let characterWindowService = Arc::new(TokioMutex::new(CharacterWindowService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      let voiceController = Arc::new(TokioMutex::new(VoiceController::new(
        voiceServiceArc.clone(),
        logger.clone(),
      )));

      let commandController = Arc::new(TokioMutex::new(CommandController::new(
        commandService.clone(),
        logger.clone(),
      )));

      let vlmCommandService = Arc::new(TokioMutex::new({
        VlmCommandService::new(Some(appHandle.clone()), logger.clone())
      }));

      let mut vlmVoiceService = crate::services::vlm_voice::VlmVoiceService::new(
        voiceConfigClone,
        commandService.clone(),
        sttService.clone(),
        logger.clone(),
      );
      vlmVoiceService.setServices(
        appHandle.clone(),
        ttsService.clone(),
        vlmService.clone(),
        vlmCommandService.clone(),
      );
      let vlmVoiceServiceArc = Arc::new(TokioMutex::new(vlmVoiceService));

      let vlmController = Arc::new(TokioMutex::new(VlmController::new(
        vlmVoiceServiceArc.clone(),
        logger.clone(),
      )));

      let settingsService = Arc::new(SettingsService::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
        aiService.clone(),
        vlmService.clone(),
        settings.clone(),
        logger.clone(),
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
        logger.clone(),
      )));

      let debugWindow = Arc::new(TokioMutex::new(HashSet::new()));
      let characterWindow = Arc::new(TokioMutex::new(HashSet::new()));
      #[cfg(desktop)]
      let appHandleClone = appHandle.clone();

      let appState = AppState {
        settingsController,
        voiceController,
        commandController,
        vlmController,
        debugWindowService,
        characterWindowService,
        vlmService,
        musicService,
        searchService: searchService.clone(),
        logger,
        debugWindow: debugWindow.clone(),
        characterWindow: characterWindow.clone(),
        appHandle: Arc::new(TokioMutex::new(appHandle.clone())),
      };

      app.manage(appState);

      #[cfg(desktop)]
      if let Some(mainWindow) = app.get_webview_window("main") {
        let debugWindowClone = debugWindow.clone();
        let characterWindowClone = characterWindow.clone();

        mainWindow.on_window_event(move |event| {
          if let tauri::WindowEvent::CloseRequested { .. } = event {
            let debugWindowClone = debugWindowClone.clone();
            let characterWindowClone = characterWindowClone.clone();
            let appHandleClone = appHandleClone.clone();

            tauri::async_runtime::spawn(async move {
              let debugWindow = debugWindowClone.lock().await;
              let characterWindow = characterWindowClone.lock().await;
              for windowLabel in debugWindow.iter() {
                if let Some(window) = appHandleClone.get_webview_window(windowLabel) {
                  let _ = window.destroy();
                }
              }
              for windowLabel in characterWindow.iter() {
                if let Some(window) = appHandleClone.get_webview_window(windowLabel) {
                  let _ = window.destroy();
                }
              }
            });
          }
        });
      }

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      startApplicationOnlyRecognition,
      startVoiceRecognition,
      stopVoiceRecognition,
      saveCommands,
      loadCommands,
      loadSettings,
      saveSettings,
      getOllamaAvailableModels,
      openFolderDialog,
      openFileDialog,
      getDeviceType,
      startTauriSttRecognition,
      stopTauriSttRecognition,
      getInputDevices,
      listWindows,
      processVlmRequest,
      startVlmRecognition,
      stopVlmRecognition,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
