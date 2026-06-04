use super::patterns::{
  MUSIC_PATTERNS_EN, MUSIC_PATTERNS_RU, SONG_ARTIST_PATTERN, SONG_ARTIST_PATTERN_RU,
};
use crate::models::voice_config::Language;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct MusicSearchQuery {
  pub query: String,
  pub songTitle: Option<String>,
  pub artist: Option<String>,
  pub album: Option<String>,
}

pub fn parse_music_query(voice_input: &str, language: &Language) -> Option<MusicSearchQuery> {
  let patterns = match language {
    Language::English => &*MUSIC_PATTERNS_EN,
    _ => &*MUSIC_PATTERNS_RU,
  };

  for (pattern, _action) in patterns.iter() {
    if let Some(captures) = pattern.captures(voice_input) {
      if let Some(query_match) = captures.get(1) {
        let query = query_match.as_str().trim().to_string();
        return Some(extract_song_info(&query, language));
      }
    }
  }

  None
}

pub fn extract_song_info(query: &str, language: &Language) -> MusicSearchQuery {
  let mut song_title = None;
  let mut artist = None;

  let pattern = match language {
    Language::Russian => &*SONG_ARTIST_PATTERN_RU,
    _ => &*SONG_ARTIST_PATTERN,
  };

  if let Some(captures) = pattern.captures(query) {
    if let Some(title) = captures.get(1) {
      song_title = Some(title.as_str().trim().to_string());
    }
    if let Some(art) = captures.get(2) {
      artist = Some(art.as_str().trim().to_string());
    }
  }

  if song_title.is_none() && artist.is_none() {
    song_title = Some(query.to_string());
  }

  MusicSearchQuery {
    query: query.to_string(),
    songTitle: song_title,
    artist,
    album: None,
  }
}
