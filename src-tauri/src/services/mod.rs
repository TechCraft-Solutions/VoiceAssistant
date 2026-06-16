#[path = "ai/mod.rs"]
pub mod ai;
#[path = "ai.service.rs"]
pub mod ai_service;

#[path = "google-stt.service.rs"]
pub mod google_stt;
#[path = "local-stt.service.rs"]
pub mod local_stt;
#[path = "stt.service.rs"]
pub mod stt;
#[path = "tauri-stt.service.rs"]
pub mod tauri_stt;

#[path = "google-tts.service.rs"]
pub mod google_tts;
#[path = "local-tts.service.rs"]
pub mod local_tts;
#[path = "tts/mod.rs"]
pub mod tts;
#[path = "tts.service.rs"]
pub mod tts_service;

#[path = "vlm_voice/mod.rs"]
pub mod vlm_voice;
#[path = "voice/mod.rs"]
pub mod voice;
#[path = "voice.helper.rs"]
pub mod voice_helpers;

#[path = "command/mod.rs"]
pub mod command;

#[path = "settings/mod.rs"]
pub mod settings;
#[path = "settings_change_detector.rs"]
pub mod settings_change_detector;
#[path = "settings-handler.service.rs"]
pub mod settings_handler;
#[path = "settings.service.rs"]
pub mod settings_service;

#[path = "vlm.service.rs"]
pub mod vlm;
#[path = "vlm-command.service.rs"]
pub mod vlm_command;
#[path = "vlm-google-gemini.service.rs"]
pub mod vlm_google_gemini;
#[path = "vlm-lm-studio.service.rs"]
pub mod vlm_lm_studio;

#[path = "debug-window.service.rs"]
pub mod debug_window;

#[path = "character-window.service.rs"]
pub mod character_window;

#[path = "search.service.rs"]
pub mod search;

#[path = "music/mod.rs"]
pub mod music;

#[path = "base-crud.service.rs"]
pub mod base_crud_service;

#[path = "base-subwindow.service.rs"]
pub mod base_subwindow;

#[path = "voice_common/mod.rs"]
pub mod voice_common;
