pub mod commands;
pub mod patterns;
pub mod playback;
pub mod service;

pub use commands::{extract_song_info, parse_music_query, MusicSearchQuery};
pub use playback::{MusicApp, MusicDetectionResult, MusicPlayerInfo};
pub use service::MusicService;
