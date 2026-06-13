/* models */
use crate::models::{
  settings::SettingsModel,
  stt_config::{SttConfig, SttProvider},
  voice_config::{Language, VoiceConfig},
};

/* traits */
use crate::traits::stt::SttServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

/* sys lib */
use tauri::AppHandle;

/* services */
pub struct SttService {
  config: SttConfig,
  voice_config: VoiceConfig,
  current_service: Option<Box<dyn SttServiceTrait>>,
  logger: Logger,
  app_handle: AppHandle,
}

impl SttService {
  pub fn new(
    app_handle: AppHandle,
    config: SttConfig,
    voice_config: VoiceConfig,
    logger: Logger,
  ) -> Self {
    let mut service = SttService {
      config,
      voice_config,
      current_service: None,
      logger,
      app_handle,
    };

    let _ = service.initialize_service();

    service
  }

  fn initialize_service(&mut self) -> Result<(), String> {
    self.logger.debug(&format!(
      "STT Service: Initializing service for provider: {:?}, language: {:?}",
      self.config.selected_provider, self.voice_config.selected_language
    ));

    let mut new_service = self.config.get_current_service(
      self.app_handle.clone(),
      &self.voice_config,
      self.logger.clone(),
    );

    if new_service.is_none() && matches!(self.config.selected_provider, SttProvider::Google) {
      self
        .logger
        .info("STT Service: Attempting fallback to Local STT");
      if let Some(service) = self
        .config
        .get_local_stt_service(&self.voice_config, self.logger.clone())
      {
        self
          .logger
          .success("STT Service: Successfully fell back to Local STT");
        new_service = Some(Box::new(service) as Box<dyn SttServiceTrait>);

        self.config.selected_provider = SttProvider::Local;
      }
    }

    if let Some(service) = new_service {
      self.current_service = Some(service);
      self.logger.success(&format!(
        "STT Service: Successfully initialized for provider: {:?}, language: {:?}",
        self.config.selected_provider, self.voice_config.selected_language
      ));
      Ok(())
    } else {
      self
        .logger
        .error("STT Service: Failed to initialize STT service");
      Err("Failed to initialize STT service".to_string())
    }
  }

  pub async fn recognize_speech(&mut self, audio_bytes: &[i16]) -> Result<String, String> {
    self.logger.debug(&format!(
      "STT Service: Starting speech recognition with {} audio samples",
      audio_bytes.len()
    ));

    if let Some(ref service) = self.current_service {
      let language = match self.voice_config.selected_language {
        Language::English => "English",
        Language::Russian => "Russian",
      };

      let result = service.recognize_speech(audio_bytes, language).await;

      match &result {
        Ok(text) => {
          if !text.is_empty() {
            self.logger.success(&format!(
              "STT Service: Successfully recognized speech: '{}'",
              text
            ));
          }
        }
        Err(e) => {
          self
            .logger
            .error(&format!("STT Service: Failed to recognize speech: {}", e));
        }
      }

      result
    } else {
      self
        .logger
        .error("STT Service: STT service not initialized");
      Err("STT service not initialized".to_string())
    }
  }

  pub async fn start(&mut self) -> Result<(), String> {
    if let Some(ref service) = self.current_service {
      let language = match self.voice_config.selected_language {
        Language::English => "English",
        Language::Russian => "Russian",
      };
      service.start(language).await
    } else {
      Err("STT service not initialized".to_string())
    }
  }

  pub async fn stop(&mut self) -> Result<(), String> {
    if let Some(ref service) = self.current_service {
      service.stop().await
    } else {
      Ok(())
    }
  }

  pub fn get_provider_name(&self) -> String {
    if let Some(ref service) = self.current_service {
      service.get_provider_name().to_string()
    } else {
      "None".to_string()
    }
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    let old_provider = self.config.selected_provider.clone();
    let old_language = self.voice_config.selected_language.clone();
    let had_service = self.current_service.is_some();

    self.config.set_from_settings(settings);

    let provider_changed = old_provider != self.config.selected_provider;
    let language_changed = old_language != self.voice_config.selected_language;
    let needs_reinit = !had_service || provider_changed || language_changed;

    if needs_reinit {
      self.logger.info(&format!("🔄 STT Service: Reinitializing due to changes - HadService: {}, ProviderChanged: {}, LanguageChanged: {}",
        had_service, provider_changed, language_changed));
      let _ = self.initialize_service();
      self
        .logger
        .success("✅ STT Service: Service reinitialized successfully");
    } else {
      self
        .logger
        .debug("STT Service: Settings updated but no reinitialization needed");
    }
  }
}
