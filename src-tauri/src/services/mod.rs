#[path = "ai.service.rs"]
pub mod ai;
#[path = "anthropic.service.rs"]
pub mod anthropic;
#[path = "deepseek.service.rs"]
pub mod deepseek;
#[path = "google_gemini.service.rs"]
pub mod google_gemini;
#[path = "grok.service.rs"]
pub mod grok;
#[path = "lm_studio.service.rs"]
pub mod lm_studio;
#[path = "ollama.service.rs"]
pub mod ollama;
#[path = "openai.service.rs"]
pub mod openai;
#[path = "qwen.service.rs"]
pub mod qwen;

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
#[path = "tts.service.rs"]
pub mod tts;

#[path = "vlm_voice/mod.rs"]
pub mod vlm_voice;
#[path = "voice/mod.rs"]
pub mod voice;
#[path = "voice_helpers.rs"]
pub mod voice_helpers;

#[path = "command/mod.rs"]
pub mod command;

#[path = "settings.service.rs"]
pub mod settings;
#[path = "settings_handler.rs"]
pub mod settings_handler;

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
