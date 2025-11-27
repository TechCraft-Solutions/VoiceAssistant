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

#[allow(non_snake_case)]
pub struct SttService {
  config: SttConfig,
  voiceConfig: VoiceConfig,
  currentService: Option<Box<dyn SttServiceTrait>>,
  logger: Logger,
}

impl SttService {
  #[allow(non_snake_case)]
  pub fn new(config: SttConfig, voiceConfig: VoiceConfig, logger: Logger) -> Self {
    let mut service = SttService {
      config,
      voiceConfig,
      currentService: None,
      logger,
    };

    let _ = service.initializeService();

    service
  }

  #[allow(non_snake_case)]
  fn initializeService(&mut self) -> Result<(), String> {
    self.logger.debug(&format!(
      "STT Service: Initializing service for provider: {:?}, language: {:?}",
      self.config.selectedProvider, self.voiceConfig.selectedLanguage
    ));

    let newService = match self.config.selectedProvider {
      SttProvider::Google => {
        if let Some(service) = self.config.getGoogleSttService(self.logger.clone()) {
          Some(Box::new(service) as Box<dyn SttServiceTrait>)
        } else {
          self
            .logger
            .error("STT Service: Failed to create Google STT service");
          None
        }
      }
      SttProvider::Local => {
        if let Some(service) = self
          .config
          .getLocalSttService(&self.voiceConfig, self.logger.clone())
        {
          Some(Box::new(service) as Box<dyn SttServiceTrait>)
        } else {
          if let Some(google_service) = self.config.getGoogleSttService(self.logger.clone()) {
            self
              .logger
              .info("STT Service: Local STT failed to initialize, falling back to Google STT");
            Some(Box::new(google_service) as Box<dyn SttServiceTrait>)
          } else {
            self
              .logger
              .error("STT Service: Could not initialize any STT service");
            None
          }
        }
      }
    };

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

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let oldProvider = self.config.selectedProvider.clone();
    let oldLanguage = self.voiceConfig.selectedLanguage.clone();

    self.config.setFromSettings(settings);

    if oldProvider != self.config.selectedProvider
      || oldLanguage != self.voiceConfig.selectedLanguage
    {
      self.logger.debug(&format!("STT Service: Settings changed, reinitializing. Provider: {:?} -> {:?}, Language: {:?} -> {:?}",
        oldProvider, self.config.selectedProvider,
        oldLanguage, self.voiceConfig.selectedLanguage));
      let _ = self.initializeService();
      self
        .logger
        .success("STT Service: Service reinitialized due to settings change");
    } else {
      self
        .logger
        .debug("STT Service: Settings updated but no reinitialization needed");
    }
  }
}
