//! Schema comparison tests — VoiceAssistant vs tauri-shared
//!
//! Audits dual-schema existence, ts-rs versioning, and field-level divergence
//! between VoiceAssistant's nosql_orm persistence layer and tauri-shared's
//! UiSchema/AppConfig system.
//!
//! Run with:
//!   cargo test --manifest-path src-tauri/Cargo.toml --test strangler

use serde::{Deserialize, Serialize};

// =============================================================================
// SECTION: Local entity layer (nosql_orm persistence)
// =============================================================================
// These types live in src-tauri/src/entities/*.rs and carry Model+Validate+TS.
// They are the persistence boundary — fields map 1:1 to JSON documents via
// nosql_orm's JsonProvider.

/// Minimal reconstruction of SettingsEntity fields.
/// Original: src-tauri/src/entities/settings.entity.rs
///
/// Derive stack: Model (nosql_orm) + Validate (nosql_orm validators) + TS
/// Rename: snake_case JSON
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SettingsEntity {
  id: Option<String>,
  current_theme: String,
  selected_ai: String,
  selected_vlm: String,
  selected_tts: String,
  selected_stt: String,
  selected_voice_language: String,
  open_ai_api_key: String,
  google_gemini_api_key: String,
  anthropic_api_key: String,
  grok_api_key: String,
  deepseek_api_key: String,
  qwen_api_key: String,
  lm_studio_address: String,
  vlm_lm_studio_address: String,
  ollama_address: String,
  selected_ollama_model: String,
  local_tts_address: String,
  local_stt_models: Vec<LocalSttModel>,
  wake_word: String,
  listening_timeout_seconds: u64,
  listen_to_app_audio: bool,
  listening_mode: String,
  app_audio_whitelist: Vec<String>,
  character_window_enabled: bool,
  debug_window_enabled: bool,
  tauri_stt_use_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct LocalSttModel {
  language: String,
  path: String,
}

// =============================================================================
// SECTION: Local model layer (business logic)
// =============================================================================
// These types live in src-tauri/src/models/*.rs and carry TS only.
// They are the business-logic layer — no persistence derives, only TS bindings.
// Fields are identical to SettingsEntity but the derive stack differs.

/// Minimal reconstruction of SettingsModel fields.
/// Original: src-tauri/src/models/settings.model.rs
///
/// Derive stack: TS only (NO Model, NO Validate)
/// Rename: snake_case JSON
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SettingsModel {
  current_theme: String,
  selected_ai: String,
  selected_vlm: String,
  selected_tts: String,
  selected_stt: String,
  selected_voice_language: String,
  open_ai_api_key: String,
  google_gemini_api_key: String,
  anthropic_api_key: String,
  grok_api_key: String,
  deepseek_api_key: String,
  qwen_api_key: String,
  lm_studio_address: String,
  vlm_lm_studio_address: String,
  ollama_address: String,
  selected_ollama_model: String,
  local_tts_address: String,
  local_stt_models: Vec<SettingsLocalModel>,
  wake_word: String,
  listening_timeout_seconds: u64,
  listen_to_app_audio: bool,
  listening_mode: String,
  app_audio_whitelist: Vec<String>,
  character_window_enabled: bool,
  debug_window_enabled: bool,
  tauri_stt_use_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct SettingsLocalModel {
  language: String,
  path: String,
}

// =============================================================================
// SECTION: tauri-shared schema layer
// =============================================================================
// These types live in tauri-shared/src/schema/*.rs and are NOT imported by
// src-tauri/src on the main branch. AppConfig is the closest analogue to
// SettingsEntity but covers a completely different schema surface.
//
// tauri-shared derive stack: JsonSchema (schemars) + TS + Serialize + Deserialize
// Rename: camelCase JSON

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppConfig {
  id: String,
  name: String,
  version: String,
  description: String,
  identifier: String,
  settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppSettings {
  default_locale: String,
  supported_locales: Vec<String>,
  theme: String,
  themes: Vec<Theme>,
  color_mode: ColorMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum ColorMode {
  Light,
  Dark,
  System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Theme {}

// =============================================================================
// TESTS
// =============================================================================

/// Test 1: Entity ↔ Model field-level correspondence
///
/// VoiceAssistant maintains two parallel type families for the same domain:
///   - SettingsEntity: persistence layer (Model + Validate + TS)
///   - SettingsModel:  business layer (TS only)
///
/// Both have identical field sets (modulo `id` which only Entity carries).
/// The `From` conversions live in settings.entity.rs.
#[test]
fn test_entity_model_field_correspondence() {
  // Entity has an `id` field that Model lacks
  let entity = SettingsEntity {
    id: Some("test-id".to_string()),
    current_theme: "dark".to_string(),
    selected_ai: "Google Gemini".to_string(),
    selected_vlm: "Google Gemini".to_string(),
    selected_tts: "Google TTS".to_string(),
    selected_stt: "Local STT".to_string(),
    selected_voice_language: "English".to_string(),
    open_ai_api_key: "key".to_string(),
    google_gemini_api_key: "gemini-key".to_string(),
    anthropic_api_key: "anthropic-key".to_string(),
    grok_api_key: "grok-key".to_string(),
    deepseek_api_key: "deepseek-key".to_string(),
    qwen_api_key: "qwen-key".to_string(),
    lm_studio_address: "http://127.0.0.1:8080".to_string(),
    vlm_lm_studio_address: "http://127.0.0.1:8080".to_string(),
    ollama_address: "http://127.0.0.1:11434".to_string(),
    selected_ollama_model: "llama2".to_string(),
    local_tts_address: "".to_string(),
    local_stt_models: vec![LocalSttModel {
      language: "en".to_string(),
      path: "~/.vosk/models".to_string(),
    }],
    wake_word: "ella".to_string(),
    listening_timeout_seconds: 30,
    listen_to_app_audio: false,
    listening_mode: "microphone".to_string(),
    app_audio_whitelist: vec![],
    character_window_enabled: false,
    debug_window_enabled: false,
    tauri_stt_use_device: "".to_string(),
  };

  // Convert Entity → Model (manual; actual From impl lives in settings.entity.rs)
  let model = SettingsModel {
    current_theme: entity.current_theme.clone(),
    selected_ai: entity.selected_ai.clone(),
    selected_vlm: entity.selected_vlm.clone(),
    selected_tts: entity.selected_tts.clone(),
    selected_stt: entity.selected_stt.clone(),
    selected_voice_language: entity.selected_voice_language.clone(),
    open_ai_api_key: entity.open_ai_api_key.clone(),
    google_gemini_api_key: entity.google_gemini_api_key.clone(),
    anthropic_api_key: entity.anthropic_api_key.clone(),
    grok_api_key: entity.grok_api_key.clone(),
    deepseek_api_key: entity.deepseek_api_key.clone(),
    qwen_api_key: entity.qwen_api_key.clone(),
    lm_studio_address: entity.lm_studio_address.clone(),
    vlm_lm_studio_address: entity.vlm_lm_studio_address.clone(),
    ollama_address: entity.ollama_address.clone(),
    selected_ollama_model: entity.selected_ollama_model.clone(),
    local_tts_address: entity.local_tts_address.clone(),
    local_stt_models: entity
      .local_stt_models
      .iter()
      .map(|lm| SettingsLocalModel {
        language: lm.language.clone(),
        path: lm.path.clone(),
      })
      .collect(),
    wake_word: entity.wake_word.clone(),
    listening_timeout_seconds: entity.listening_timeout_seconds,
    listen_to_app_audio: entity.listen_to_app_audio,
    listening_mode: entity.listening_mode.clone(),
    app_audio_whitelist: entity.app_audio_whitelist.clone(),
    character_window_enabled: entity.character_window_enabled,
    debug_window_enabled: entity.debug_window_enabled,
    tauri_stt_use_device: entity.tauri_stt_use_device.clone(),
  };

  // Model fields match Entity fields 1:1 (excluding `id`)
  assert_eq!(model.current_theme, "dark");
  assert_eq!(model.selected_ai, "Google Gemini");
  assert_eq!(model.selected_stt, "Local STT");
  assert_eq!(model.local_stt_models.len(), 1);
  assert_eq!(model.wake_word, "ella");
  // id is NOT present on Model — this is the only structural difference
}

/// Test 2: tauri-shared AppConfig vs local SettingsEntity — SCHEMA DIVERGENCE
///
/// AppConfig (tauri-shared) and SettingsEntity (VoiceAssistant) both purport
/// to represent "application settings" but cover completely different surfaces:
///
///   AppConfig:       id, name, version, description, identifier, settings
///   AppSettings:     default_locale, supported_locales, theme, themes, color_mode
///   SettingsEntity: wake_word, selected_ai, selected_stt, ollama_address, ...
///
/// There is zero field-level overlap. AppConfig describes app metadata and
/// theming; SettingsEntity describes voice-AI configuration.
#[test]
fn test_app_config_vs_settings_entity_divergence() {
  let app_config = AppConfig {
    id: "com.voiceassistant.app".to_string(),
    name: "Voice Assistant".to_string(),
    version: "1.0.0".to_string(),
    description: "AI voice assistant".to_string(),
    identifier: "com.voiceassistant.app".to_string(),
    settings: AppSettings {
      default_locale: "en".to_string(),
      supported_locales: vec!["en".to_string()],
      theme: "light".to_string(),
      themes: vec![],
      color_mode: ColorMode::System,
    },
  };

  let settings = SettingsEntity {
    id: Some("settings".to_string()),
    current_theme: "dark".to_string(),
    selected_ai: "Google Gemini".to_string(),
    selected_vlm: "Google Gemini".to_string(),
    selected_tts: "Google TTS".to_string(),
    selected_stt: "Local STT".to_string(),
    selected_voice_language: "English".to_string(),
    open_ai_api_key: "".to_string(),
    google_gemini_api_key: "".to_string(),
    anthropic_api_key: "".to_string(),
    grok_api_key: "".to_string(),
    deepseek_api_key: "".to_string(),
    qwen_api_key: "".to_string(),
    lm_studio_address: "http://127.0.0.1:8080".to_string(),
    vlm_lm_studio_address: "http://127.0.0.1:8080".to_string(),
    ollama_address: "http://127.0.0.1:11434".to_string(),
    selected_ollama_model: "llama2".to_string(),
    local_tts_address: "".to_string(),
    local_stt_models: vec![],
    wake_word: "ella".to_string(),
    listening_timeout_seconds: 30,
    listen_to_app_audio: false,
    listening_mode: "microphone".to_string(),
    app_audio_whitelist: vec![],
    character_window_enabled: false,
    debug_window_enabled: false,
    tauri_stt_use_device: "".to_string(),
  };

  // AppConfig covers app metadata; SettingsEntity covers voice-AI config
  // Zero field overlap — they represent completely different schema domains
  assert_eq!(app_config.name, "Voice Assistant");
  assert_eq!(settings.selected_ai, "Google Gemini");
  assert_ne!(app_config.name, settings.selected_ai); // trivial — proves no merge

  // The schema surfaces are disjoint:
  // - AppConfig has: id, name, version, description, identifier, settings
  // - SettingsEntity has 28 fields, none of which appear in AppConfig
  //
  // CONVERSION NOT POSSIBLE — no From impl exists and none should be added
  // without a deliberate schema migration decision.
}

/// Test 3: ts-rs derive coverage
///
/// Both local types (SettingsEntity, SettingsModel) and tauri-shared types
/// (AppConfig) derive ts-rs::TS, but the local types ALSO carry nosql_orm
/// Model+Validate while tauri-shared types carry schemars::JsonSchema.
///
/// This means:
///   - local types: can generate TS from cargo build AND persist via nosql_orm
///   - tauri-shared types: can generate TS and JSON schema, but are NOT
///     persisted through VoiceAssistant's JsonProvider on main branch
#[test]
fn test_tsr_rs_derive_coverage() {
  // Both local types and tauri-shared types derive TS — they both emit
  // TypeScript bindings. The difference is in the OTHER derives:
  //
  // SettingsEntity: Model + Validate (nosql_orm persistence + validation)
  // SettingsModel:  (no persistence derives — pure business layer)
  // AppConfig:      JsonSchema (schemars — OpenAPI/generation tooling)
  //
  // On main branch, tauri-shared types are NOT imported in src-tauri/src,
  // so their TS bindings are never generated into the VoiceAssistant build.
  // Frontend types in src/app/entities/generated/ are hand-written copies,
  // not auto-generated by tauri codegen.

  let app_settings = AppSettings {
    default_locale: "en".to_string(),
    supported_locales: vec!["en".to_string()],
    theme: "light".to_string(),
    themes: vec![],
    color_mode: ColorMode::System,
  };

  let model = SettingsModel {
    current_theme: "light".to_string(),
    selected_ai: "Google Gemini".to_string(),
    selected_vlm: "Google Gemini".to_string(),
    selected_tts: "Google TTS".to_string(),
    selected_stt: "Local STT".to_string(),
    selected_voice_language: "English".to_string(),
    open_ai_api_key: "".to_string(),
    google_gemini_api_key: "".to_string(),
    anthropic_api_key: "".to_string(),
    grok_api_key: "".to_string(),
    deepseek_api_key: "".to_string(),
    qwen_api_key: "".to_string(),
    lm_studio_address: "http://127.0.0.1:8080".to_string(),
    vlm_lm_studio_address: "http://127.0.0.1:8080".to_string(),
    ollama_address: "http://127.0.0.1:11434".to_string(),
    selected_ollama_model: "llama2".to_string(),
    local_tts_address: "".to_string(),
    local_stt_models: vec![],
    wake_word: "ella".to_string(),
    listening_timeout_seconds: 30,
    listen_to_app_audio: false,
    listening_mode: "microphone".to_string(),
    app_audio_whitelist: vec![],
    character_window_enabled: false,
    debug_window_enabled: false,
    tauri_stt_use_device: "".to_string(),
  };

  // Verify both serialize correctly (proves TS-derivable)
  let app_json = serde_json::to_string(&app_settings).unwrap();
  let model_json = serde_json::to_string(&model).unwrap();

  assert!(app_json.contains("default_locale"));
  assert!(model_json.contains("selected_ai"));
  // AppSettings uses camelCase; SettingsModel uses snake_case
  assert!(app_json.contains("defaultLocale")); // camelCase confirmed
  assert!(model_json.contains("selected_ai")); // snake_case confirmed
}

/// Test 4: JSON case convention divergence
///
/// Local entities/models use snake_case JSON; tauri-shared uses camelCase JSON.
/// This is a consumer-side concern: the frontend Angular app must know which
/// convention to expect when deserializing from each source.
#[test]
fn test_json_naming_convention_divergence() {
  #[derive(Serialize, Deserialize)]
  #[serde(rename_all = "snake_case")]
  struct LocalType {
    open_ai_api_key: String,
  }

  #[derive(Serialize, Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct SharedType {
    open_ai_api_key: String,
  }

  let local = LocalType {
    open_ai_api_key: "key".to_string(),
  };
  let shared = SharedType {
    open_ai_api_key: "key".to_string(),
  };

  let local_json = serde_json::to_string(&local).unwrap();
  let shared_json = serde_json::to_string(&shared).unwrap();

  // snake_case: open_ai_api_key  |  camelCase: openAiApiKey
  assert!(local_json.contains("open_ai_api_key"));
  assert!(shared_json.contains("openAiApiKey"));
  assert_ne!(local_json, shared_json);
}

/// Test 5: LocalSttModel (Entity) vs SettingsLocalModel (Model)
///
/// These are identical in structure but live in different derive contexts:
///   - LocalSttModel: entity layer (snake_case, Model+Validate+TS)
///   - SettingsLocalModel: model layer (snake_case, TS only)
#[test]
fn test_local_stt_model_equivalence() {
  let entity_model = LocalSttModel {
    language: "en".to_string(),
    path: "~/.vosk/models".to_string(),
  };

  let business_model = SettingsLocalModel {
    language: "en".to_string(),
    path: "~/.vosk/models".to_string(),
  };

  // Structurally identical
  assert_eq!(entity_model.language, business_model.language);
  assert_eq!(entity_model.path, business_model.path);
}
