/* imports */
pub mod constants;
pub mod controllers;
pub mod entities;
pub mod errors;
pub mod helpers;
pub mod models;
pub mod providers;
pub mod routes;
pub mod services;
pub mod traits;

/* routes imports */
use routes::log::{get_log_files, read_log_file, write_enhanced_log, write_log_file};

/* sys lib */
use std::collections::HashSet;
use std::env;
use std::sync::Arc;
use tauri::AppHandle;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* error handling */
use crate::errors::AppError;

/* routes */
use routes::{
  command::{get_command_templates, get_current_platform, load_commands, save_commands},
  settings::{
    download_vosk_model, get_default_stt_model_path, get_default_tts_model_path, get_device_type,
    get_ollama_available_models, get_vosk_model_status, list_directory, load_settings,
    open_file_dialog, open_folder_dialog, save_settings, validate_model_path,
  },
  tauri_stt::{get_input_devices, start_tauri_stt_recognition, stop_tauri_stt_recognition},
  vlm::{list_windows, process_vlm_request, start_vlm_recognition, stop_vlm_recognition},
  voice::{
    get_voice_recognition_state, start_application_only_recognition, start_voice_recognition,
    stop_voice_recognition,
  },
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, vlm::VlmController,
  voice::VoiceController,
};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger};

/* models */
use crate::models::{
  ai_config::AiConfig, settings::SettingsModel, stt_config::SttConfig, tts_config::TtsConfig,
  vlm_config::VlmConfig, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, base_crud_service::BaseCrudService, character_window::CharacterWindowService,
  command::CommandService, debug_window::DebugWindowService, music::MusicService,
  search::SearchService, settings::SettingsService, stt::SttService, tts::TtsService,
  vlm::VlmService, vlm_command::VlmCommandService, voice::VoiceService,
};

/* nosql_orm */
use crate::providers::json_provider::JsonProvider;

/* domain state structs */
pub struct VoiceState {
  pub controller: Arc<TokioMutex<VoiceController>>,
  pub stt_service: Arc<TokioMutex<SttService>>,
  pub tts_service: Arc<TokioMutex<TtsService>>,
}

pub struct CommandState {
  pub controller: Arc<TokioMutex<CommandController>>,
  pub service: Arc<TokioMutex<CommandService>>,
}

pub struct SettingsState {
  pub controller: Arc<TokioMutex<SettingsController>>,
  pub service: Arc<SettingsService>,
}

pub struct VlmState {
  pub controller: Arc<TokioMutex<VlmController>>,
  pub service: Arc<TokioMutex<VlmService>>,
}

pub struct MusicState {
  pub service: Arc<TokioMutex<MusicService>>,
}

pub struct DebugState {
  pub window_service: Arc<TokioMutex<DebugWindowService>>,
  pub character_service: Arc<TokioMutex<CharacterWindowService>>,
}

/* main app state */
pub struct AppState {
  pub voice_state: VoiceState,
  pub command_state: CommandState,
  pub settings_state: SettingsState,
  pub vlm_state: VlmState,
  pub music_state: MusicState,
  pub debug_state: DebugState,
  pub search_service: Arc<TokioMutex<SearchService>>,
  pub logger: Logger,
  pub debug_window: Arc<TokioMutex<HashSet<String>>>,
  pub character_window: Arc<TokioMutex<HashSet<String>>>,
  pub app_handle: Arc<TokioMutex<AppHandle>>,
  pub base_crud_service: Arc<BaseCrudService>,
  pub settings_controller: Arc<TokioMutex<SettingsController>>,
  pub character_window_service: Arc<TokioMutex<CharacterWindowService>>,
  pub music_service: Arc<TokioMutex<MusicService>>,
  pub debug_window_service: Arc<TokioMutex<DebugWindowService>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  #[cfg(target_os = "linux")]
  {
    std::env::set_var("ALSA_CONF_PATH", "/dev/null");
    std::env::set_var("PULSE_LATENCY_MSEC", "60");
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    std::env::set_var("WEBKIT_SKIA_ENABLE_CPU_RENDERING", "1");
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    std::env::set_var("WEBKIT_FORCE_SANDBOX", "0");
  }

  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_fs::init())
    .plugin(tauri_plugin_stt::init())
    .plugin(tauri_plugin_mcp_bridge::init())
    .setup(move |app| {
      if let Ok(profile) = env::var("PROFILE") {
        let env_file = format!(".env.{}", profile);
        dotenv::from_filename(env_file).ok();
      } else {
        dotenv::dotenv().ok();
      }

      let app_handle = app.handle().clone();

      let logger = Logger::new(app_handle.clone());

      let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Unknown(format!("Failed to get app data directory: {}", e)))?;
      let json_db_path = app_data_dir.join("voice_assistant_db");
      std::fs::create_dir_all(&json_db_path).ok();

      let json_provider = tauri::async_runtime::block_on(JsonProvider::new(&json_db_path))
        .map_err(|e| AppError::Unknown(format!("Failed to create JSON provider: {}", e)))?;

      let base_crud_service = Arc::new(BaseCrudService::new(json_provider, logger.clone()));

      let command_service = Arc::new(TokioMutex::new(CommandService::new(
        app_handle.clone(),
        logger.clone(),
        base_crud_service.clone(),
      )));

      {
        let command_service_clone = command_service.clone();
        let app_handle_clone = app_handle.clone();
        let logger_clone = logger.clone();
        tauri::async_runtime::spawn(async move {
          let service = command_service_clone.lock().await;
          if let Err(e) = service.initialize().await {
            logger_clone.error(&format!("Failed to initialize command service: {}", e));
            let common_helper = CommonHelper::new(logger_clone.clone());
            common_helper.emit_user_error(
              &app_handle_clone,
              "Failed to initialize voice commands. Some features may not work properly.",
            );
          }
        });
      }

      let initial_settings = match tauri::async_runtime::block_on(base_crud_service.get_settings())
      {
        Ok(Some(settings)) => settings.into(),
        Ok(None) => SettingsModel::default(),
        Err(e) => {
          logger.error(&format!("Failed to load settings from database: {}", e));
          let common_helper = CommonHelper::new(logger.clone());
          common_helper.emit_user_error(
            &app_handle,
            "Unable to load your settings. Using default settings instead.",
          );
          SettingsModel::default()
        }
      };
      let initial_settings_clone = initial_settings.clone();
      let mut voice_config = VoiceConfig::default();
      voice_config.set_from_settings(&initial_settings_clone);
      let voice_config_clone = voice_config.clone();
      let settings = Arc::new(TokioMutex::new(initial_settings));

      let tts_service = Arc::new(TokioMutex::new({
        TtsService::new(
          TtsConfig::default(),
          logger.clone(),
          Some(app_handle.clone()),
        )
      }));

      let ai_service = Arc::new(TokioMutex::new({
        AiService::new(AiConfig::default(), logger.clone())
      }));

      let vlm_service = Arc::new(TokioMutex::new({
        VlmService::new(VlmConfig::default(), logger.clone())
      }));

      let music_service = Arc::new(TokioMutex::new(MusicService::new(logger.clone())));
      {
        let music_service_clone = music_service.clone();
        tauri::async_runtime::spawn(async move {
          let service = music_service_clone.lock().await;
          service.initialize();
        });
      }

      let stt_service = Arc::new(TokioMutex::new({
        SttService::new(
          app_handle.clone(),
          SttConfig::default(),
          voice_config.clone(),
          logger.clone(),
        )
      }));

      let search_service = Arc::new(TokioMutex::new(SearchService::new(logger.clone())));

      let mut voice_service = VoiceService::new(
        voice_config,
        command_service.clone(),
        stt_service.clone(),
        logger.clone(),
      );
      voice_service.set_from_settings(&initial_settings_clone);
      voice_service.set_services(
        app_handle.clone(),
        tts_service.clone(),
        ai_service.clone(),
        search_service.clone(),
      );
      let voice_service_arc = Arc::new(TokioMutex::new(voice_service));

      let debug_window_service = Arc::new(TokioMutex::new(DebugWindowService::new(
        app_handle.clone(),
        logger.clone(),
      )));

      let character_window_service = Arc::new(TokioMutex::new(CharacterWindowService::new(
        app_handle.clone(),
        logger.clone(),
      )));

      let voice_controller = Arc::new(TokioMutex::new(VoiceController::new(
        voice_service_arc.clone(),
        logger.clone(),
      )));

      let command_controller = Arc::new(TokioMutex::new(CommandController::new(
        command_service.clone(),
        logger.clone(),
      )));

      let vlm_command_service = Arc::new(TokioMutex::new({
        VlmCommandService::new(Some(app_handle.clone()), logger.clone())
      }));

      let mut vlm_voice_service = crate::services::vlm_voice::VlmVoiceService::new(
        voice_config_clone,
        command_service.clone(),
        stt_service.clone(),
        logger.clone(),
      );
      vlm_voice_service.set_services(
        app_handle.clone(),
        tts_service.clone(),
        vlm_service.clone(),
        vlm_command_service.clone(),
      );
      let vlm_voice_service_arc = Arc::new(TokioMutex::new(vlm_voice_service));

      let vlm_controller = Arc::new(TokioMutex::new(VlmController::new(
        vlm_voice_service_arc.clone(),
        logger.clone(),
      )));

      let settings_service = Arc::new(SettingsService::new(
        app_handle.clone(),
        voice_service_arc.clone(),
        tts_service.clone(),
        ai_service.clone(),
        vlm_service.clone(),
        character_window_service.clone(),
        debug_window_service.clone(),
        settings.clone(),
        base_crud_service.clone(),
        logger.clone(),
      ));

      {
        let settings_service = settings_service.clone();
        let initial_settings_clone = initial_settings_clone.clone();
        tauri::async_runtime::spawn(async move {
          settings_service.update_services(&initial_settings_clone, &SettingsModel::default());
        });
      }

      let settings_controller = Arc::new(TokioMutex::new(SettingsController::new(
        settings_service.clone(),
        ai_service.clone(),
        logger.clone(),
      )));

      let debug_window = Arc::new(TokioMutex::new(HashSet::new()));
      let character_window = Arc::new(TokioMutex::new(HashSet::new()));
      #[cfg(desktop)]
      let app_handle_clone = app_handle.clone();

      let app_state = AppState {
        voice_state: VoiceState {
          controller: voice_controller,
          stt_service,
          tts_service,
        },
        command_state: CommandState {
          controller: command_controller,
          service: command_service,
        },
        settings_state: SettingsState {
          controller: settings_controller.clone(),
          service: settings_service,
        },
        vlm_state: VlmState {
          controller: vlm_controller,
          service: vlm_service,
        },
        music_state: MusicState {
          service: music_service.clone(),
        },
        debug_state: DebugState {
          window_service: debug_window_service.clone(),
          character_service: character_window_service.clone(),
        },
        search_service: search_service.clone(),
        logger,
        debug_window: debug_window.clone(),
        character_window: character_window.clone(),
        app_handle: Arc::new(TokioMutex::new(app_handle.clone())),
        base_crud_service,
        settings_controller: settings_controller.clone(),
        character_window_service: character_window_service.clone(),
        music_service: music_service.clone(),
        debug_window_service: debug_window_service.clone(),
      };

      app.manage(app_state);

      #[cfg(desktop)]
      if let Some(main_window) = app.get_webview_window("main") {
        let debug_window_clone = debug_window.clone();
        let character_window_clone = character_window.clone();

        main_window.on_window_event(move |event| {
          if let tauri::WindowEvent::CloseRequested { .. } = event {
            let debug_window_clone = debug_window_clone.clone();
            let character_window_clone = character_window_clone.clone();
            let app_handle_clone = app_handle_clone.clone();

            tauri::async_runtime::spawn(async move {
              let debug_window = debug_window_clone.lock().await;
              let character_window = character_window_clone.lock().await;
              for window_label in debug_window.iter() {
                if let Some(window) = app_handle_clone.get_webview_window(window_label) {
                  let _ = window.destroy();
                }
              }
              for window_label in character_window.iter() {
                if let Some(window) = app_handle_clone.get_webview_window(window_label) {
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
      get_voice_recognition_state,
      start_application_only_recognition,
      start_voice_recognition,
      stop_voice_recognition,
      save_commands,
      load_commands,
      get_current_platform,
      get_command_templates,
      load_settings,
      save_settings,
      get_ollama_available_models,
      open_folder_dialog,
      open_file_dialog,
      get_device_type,
      get_vosk_model_status,
      download_vosk_model,
      validate_model_path,
      list_directory,
      get_default_stt_model_path,
      get_default_tts_model_path,
      start_tauri_stt_recognition,
      stop_tauri_stt_recognition,
      get_input_devices,
      list_windows,
      process_vlm_request,
      start_vlm_recognition,
      stop_vlm_recognition,
    ])
    .run(tauri::generate_context!())
    .map_err(|e| AppError::Unknown(format!("error while running tauri application: {}", e)));
}
