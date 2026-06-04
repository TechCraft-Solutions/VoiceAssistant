use lazy_static::lazy_static;
use regex::Regex;

const MUSIC_PATTERNS_EN_STR: &[(&str, &str)] = &[
  (r"(?i)^play (.+)", "play"),
  (r"(?i)^start playing (.+)", "play"),
  (r"(?i)^listen to (.+)", "play"),
  (r"(?i)^put on (.+)", "play"),
  (r"(?i)^spin (.+)", "play"),
  (r"(?i)^queue (.+)", "queue"),
  (r"(?i)^find (.+)", "search"),
  (r"(?i)^search for (.+)", "search"),
];

const MUSIC_PATTERNS_RU_STR: &[(&str, &str)] = &[
  (r"(?i)^включи (.+)", "play"),
  (r"(?i)^играй (.+)", "play"),
  (r"(?i)^запусти (.+)", "play"),
  (r"(?i)^поставь (.+)", "play"),
  (r"(?i)^воспроизведи (.+)", "play"),
  (r"(?i)^сыграй (.+)", "play"),
  (r"(?i)^добавь (.+)", "queue"),
  (r"(?i)^найди (.+)", "search"),
  (r"(?i)^поиск (.+)", "search"),
  (r"(?i)^найти (.+)", "search"),
];

const SONG_ARTIST_PATTERN_STR: &str = r"(?i)(.+?)\s+by\s+(.+)";
const SONG_ARTIST_PATTERN_RU_STR: &str = r"(?i)(.+?)\s+от\s+(.+)";
const SONG_ARTIST_PATTERN_RU_2_STR: &str = r"(?i)(.+?)\s+исполнителя\s+(.+)";

lazy_static! {
  pub static ref MUSIC_PATTERNS_EN: Vec<(Regex, String)> = {
    MUSIC_PATTERNS_EN_STR
      .iter()
      .map(|(p, a)| (Regex::new(p).unwrap(), a.to_string()))
      .collect()
  };
  pub static ref MUSIC_PATTERNS_RU: Vec<(Regex, String)> = {
    MUSIC_PATTERNS_RU_STR
      .iter()
      .map(|(p, a)| (Regex::new(p).unwrap(), a.to_string()))
      .collect()
  };
  pub static ref SONG_ARTIST_PATTERN: Regex = Regex::new(SONG_ARTIST_PATTERN_STR).unwrap();
  pub static ref SONG_ARTIST_PATTERN_RU: Regex = Regex::new(SONG_ARTIST_PATTERN_RU_STR).unwrap();
  pub static ref SONG_ARTIST_PATTERN_RU_2: Regex =
    Regex::new(SONG_ARTIST_PATTERN_RU_2_STR).unwrap();
}
