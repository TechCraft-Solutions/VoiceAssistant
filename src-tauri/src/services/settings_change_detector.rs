use crate::models::settings::SettingsModel;
use log::debug;
use std::collections::HashMap;

pub trait SettingsChangeDetector: Send + 'static {
  fn detect_change(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
  ) -> bool;
}

pub struct SettingsChangeRegistry {
  detectors: HashMap<&'static str, Box<dyn SettingsChangeDetector>>,
}

impl Default for SettingsChangeRegistry {
  fn default() -> Self {
    Self::new()
  }
}

impl SettingsChangeRegistry {
  pub fn new() -> Self {
    Self {
      detectors: HashMap::new(),
    }
  }

  pub fn register<D: SettingsChangeDetector>(mut self, detector: D, key: &'static str) -> Self {
    self.detectors.insert(key, Box::new(detector));
    self
  }

  pub fn detect_change(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
  ) -> bool {
    self
      .detectors
      .get(key)
      .map(|d| d.detect_change(key, new_settings, old_settings))
      .unwrap_or(true)
  }
}

pub struct EqualityDetector<F> {
  extract: F,
}

impl<F> EqualityDetector<F> {
  pub fn new(extract: F) -> Self {
    Self { extract }
  }
}

impl<F, T: PartialEq> SettingsChangeDetector for EqualityDetector<F>
where
  F: Fn(&SettingsModel) -> T + Send + 'static,
{
  fn detect_change(
    &self,
    _key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
  ) -> bool {
    (self.extract)(new_settings) != (self.extract)(old_settings)
  }
}

pub struct DebugWindowDetector;

impl SettingsChangeDetector for DebugWindowDetector {
  fn detect_change(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
  ) -> bool {
    let changed = new_settings.debug_window_enabled != old_settings.debug_window_enabled;
    if changed {
      debug!(
        "Settings change detected: {}: new={}, old={}, changed={}",
        key, new_settings.debug_window_enabled, old_settings.debug_window_enabled, changed
      );
    }
    changed
  }
}

pub struct CharacterWindowDetector;

impl SettingsChangeDetector for CharacterWindowDetector {
  fn detect_change(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
  ) -> bool {
    let changed = new_settings.character_window_enabled != old_settings.character_window_enabled;
    if changed {
      debug!(
        "Settings change detected: {}: new={}, old={}, changed={}",
        key, new_settings.character_window_enabled, old_settings.character_window_enabled, changed
      );
    }
    changed
  }
}

pub fn build_change_registry() -> SettingsChangeRegistry {
  let mut registry = SettingsChangeRegistry::new();

  registry.detectors.insert(
    "current_theme",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.current_theme.clone()
    })),
  );
  registry.detectors.insert(
    "selected_ai",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_ai.clone()
    })),
  );
  registry.detectors.insert(
    "selected_vlm",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_vlm.clone()
    })),
  );
  registry.detectors.insert(
    "selected_tts",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_tts.clone()
    })),
  );
  registry.detectors.insert(
    "selected_stt",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_stt.clone()
    })),
  );
  registry.detectors.insert(
    "selected_voice_language",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_voice_language.clone()
    })),
  );
  registry.detectors.insert(
    "open_ai_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.open_ai_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "google_gemini_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.google_gemini_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "anthropic_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.anthropic_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "grok_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.grok_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "deepseek_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.deepseek_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "qwen_api_key",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.qwen_api_key.clone()
    })),
  );
  registry.detectors.insert(
    "lm_studio_address",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.lm_studio_address.clone()
    })),
  );
  registry.detectors.insert(
    "vlm_lm_studio_address",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.vlm_lm_studio_address.clone()
    })),
  );
  registry.detectors.insert(
    "ollama_address",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.ollama_address.clone()
    })),
  );
  registry.detectors.insert(
    "selected_ollama_model",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.selected_ollama_model.clone()
    })),
  );
  registry.detectors.insert(
    "local_tts_address",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.local_tts_address.clone()
    })),
  );
  registry.detectors.insert(
    "local_stt_models",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.local_stt_models.clone()
    })),
  );
  registry.detectors.insert(
    "wake_word",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.wake_word.clone()
    })),
  );
  registry.detectors.insert(
    "listening_timeout_seconds",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.listening_timeout_seconds
    })),
  );
  registry.detectors.insert(
    "listen_to_app_audio",
    Box::new(EqualityDetector::new(|s: &SettingsModel| {
      s.listen_to_app_audio
    })),
  );
  registry
    .detectors
    .insert("debug_window_enabled", Box::new(DebugWindowDetector));
  registry.detectors.insert(
    "character_window_enabled",
    Box::new(CharacterWindowDetector),
  );

  registry
}
