#[path = "ai/mod.rs"]
pub mod ai;
#[path = "ai.service.rs"]
pub mod ai_service;

#[path = "google_stt.service.rs"]
pub mod google_stt;
#[path = "local_stt.service.rs"]
pub mod local_stt;
#[path = "stt.service.rs"]
pub mod stt;
#[path = "tauri_stt.service.rs"]
pub mod tauri_stt;

#[path = "google_tts.service.rs"]
pub mod google_tts;
#[path = "local_tts.service.rs"]
pub mod local_tts;
#[path = "tts/mod.rs"]
pub mod tts;
#[path = "tts.service.rs"]
pub mod tts_service;

#[path = "vlm_voice/mod.rs"]
pub mod vlm_voice;
#[path = "voice/mod.rs"]
pub mod voice;
#[path = "voice_helpers.rs"]
pub mod voice_helpers;

#[path = "command/mod.rs"]
pub mod command;

#[path = "settings/mod.rs"]
pub mod settings;
#[path = "settings_change_detector.rs"]
pub mod settings_change_detector;
#[path = "settings_handler.rs"]
pub mod settings_handler;
#[path = "settings.service.rs"]
pub mod settings_service;

#[path = "vlm.service.rs"]
pub mod vlm;
#[path = "vlm_command.service.rs"]
pub mod vlm_command;
#[path = "vlm_google_gemini.service.rs"]
pub mod vlm_google_gemini;
#[path = "vlm_lm_studio.service.rs"]
pub mod vlm_lm_studio;

#[path = "debug_window.service.rs"]
pub mod debug_window;

#[path = "character_window.service.rs"]
pub mod character_window;

#[path = "search.service.rs"]
pub mod search;

#[path = "music/mod.rs"]
pub mod music;

#[path = "base_crud_service.rs"]
pub mod base_crud_service;

#[path = "base_subwindow.service.rs"]
pub mod base_subwindow;

#[path = "voice_common/mod.rs"]
pub mod voice_common;
