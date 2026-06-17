#[path = "ai_config.model.rs"]
pub mod ai_config;

#[path = "command.model.rs"]
pub mod command;

#[path = "response.model.rs"]
pub mod response;

pub use response::{Response, Status};

#[path = "settings.model.rs"]
pub mod settings;

#[path = "stt_config.model.rs"]
pub mod stt_config;
#[path = "tts_config.model.rs"]
pub mod tts_config;

#[path = "vlm_config.model.rs"]
pub mod vlm_config;

#[path = "voice_config.model.rs"]
pub mod voice_config;

#[path = "log_entry.model.rs"]
pub mod log_entry;
