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
  voiceConfig: VoiceConfig,
  currentService: Option<Box<dyn SttServiceTrait>>,
  logger: Logger,
  appHandle: AppHandle,
}

#[allow(non_snake_case)]
impl SttService {
  pub fn new(
    appHandle: AppHandle,
    config: SttConfig,
    voiceConfig: VoiceConfig,
    logger: Logger,
  ) -> Self {
    let mut service = SttService {
      config,
      voiceConfig,
      currentService: None,
      logger,
      appHandle,
    };

    let _ = service.initializeService();

    service
  }

  fn initializeService(&mut self) -> Result<(), String> {
    self.logger.debug(&format!(
      "STT Service: Initializing service for provider: {:?}, language: {:?}",
      self.config.selectedProvider, self.voiceConfig.selectedLanguage
    ));

    let mut newService = self.config.getCurrentService(
      self.appHandle.clone(),
      &self.voiceConfig,
      self.logger.clone(),
    );

    if newService.is_none() && matches!(self.config.selectedProvider, SttProvider::Google) {
      self
        .logger
        .info("STT Service: Attempting fallback to Local STT");
      if let Some(service) = self
        .config
        .getLocalSttService(&self.voiceConfig, self.logger.clone())
      {
        self
          .logger
          .success("STT Service: Successfully fell back to Local STT");
        newService = Some(Box::new(service) as Box<dyn SttServiceTrait>);

        self.config.selectedProvider = SttProvider::Local;
      }
    }

    if let Some(service) = newService {
      self.currentService = Some(service);
      self.logger.success(&format!(
        "STT Service: Successfully initialized for provider: {:?}, language: {:?}",
        self.config.selectedProvider, self.voiceConfig.selectedLanguage
      ));
      Ok(())
    } else {
      self
        .logger
        .error("STT Service: Failed to initialize STT service");
      Err("Failed to initialize STT service".to_string())
    }
  }

  pub async fn recognizeSpeech(&mut self, audioBytes: &[i16]) -> Result<String, String> {
    self.logger.debug(&format!(
      "STT Service: Starting speech recognition with {} audio samples",
      audioBytes.len()
    ));

    if let Some(ref service) = self.currentService {
      let language = match self.voiceConfig.selectedLanguage {
        Language::English => "English",
        Language::Russian => "Russian",
      };

      let result = service.recognizeSpeech(audioBytes, language).await;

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
    if let Some(ref service) = self.currentService {
      let language = match self.voiceConfig.selectedLanguage {
        Language::English => "English",
        Language::Russian => "Russian",
      };
      service.start(language).await
    } else {
      Err("STT service not initialized".to_string())
    }
  }

  pub async fn stop(&mut self) -> Result<(), String> {
    if let Some(ref service) = self.currentService {
      service.stop().await
    } else {
      Ok(())
    }
  }

  pub fn getProviderName(&self) -> String {
    if let Some(ref service) = self.currentService {
      service.getProviderName().to_string()
    } else {
      "None".to_string()
    }
  }

  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let oldProvider = self.config.selectedProvider.clone();
    let oldLanguage = self.voiceConfig.selectedLanguage.clone();
    let hadService = self.currentService.is_some();

    self.config.setFromSettings(settings);

    let providerChanged = oldProvider != self.config.selectedProvider;
    let languageChanged = oldLanguage != self.voiceConfig.selectedLanguage;
    let needsReinit = !hadService || providerChanged || languageChanged;

    if needsReinit {
      self.logger.info(&format!("🔄 STT Service: Reinitializing due to changes - HadService: {}, ProviderChanged: {}, LanguageChanged: {}",
        hadService, providerChanged, languageChanged));
      let _ = self.initializeService();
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
