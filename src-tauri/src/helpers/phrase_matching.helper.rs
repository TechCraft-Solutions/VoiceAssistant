/* sys lib */
use regex::Regex;

pub struct PhraseMatcher;

impl PhraseMatcher {
  pub fn matches_phrase_optimized(phrase: &str, voice_lower: &str) -> bool {
    if voice_lower.is_empty() || phrase.is_empty() {
      return false;
    }

    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      if prefix.is_empty() {
        return voice_lower.len() > placeholderPos;
      }

      let prefixLower = prefix.to_lowercase();
      voice_lower.starts_with(&prefixLower) && voice_lower.len() > prefixLower.len()
    } else {
      let pattern = format!(r"\b{}\b", regex::escape(&phrase.to_lowercase()));
      if let Ok(re) = Regex::new(&pattern) {
        re.is_match(voice_lower)
      } else {
        false
      }
    }
  }

  pub fn extract_message(phrase: &str, voice_lower: &str) -> Option<String> {
    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      let prefixLower = prefix.to_lowercase();

      if voice_lower.starts_with(&prefixLower) && voice_lower.len() > prefixLower.len() {
        return Some(voice_lower[prefixLower.len()..].to_string());
      }
    }
    None
  }
}
