pub mod ai;
pub mod tts;
pub mod ui;
pub mod vlm;
pub mod voice;

pub use crate::services::settings_service::SettingsService;
pub use ai::register_ai_handlers;
pub use tts::register_tts_handlers;
pub use ui::register_ui_handlers;
pub use vlm::register_vlm_handlers;
pub use voice::register_voice_handlers;
