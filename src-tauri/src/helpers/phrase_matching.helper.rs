/* sys lib */
use regex::Regex;

use crate::helpers::debug_logger::Logger;

pub struct PhraseMatcher;

impl PhraseMatcher {
  pub fn matches_phrase_optimized(phrase: &str, voice_lower: &str, logger: &Logger) -> bool {
    logger.debug(&format!(
      "PhraseMatcher: Checking phrase '{}' against voice '{}'",
      phrase, voice_lower
    ));
    if voice_lower.is_empty() || phrase.is_empty() {
      logger.debug("PhraseMatcher: Empty phrase or voice, returning false");
      return false;
    }

    if let Some(placeholder_pos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholder_pos];
      if prefix.is_empty() {
        let result = voice_lower.len() > placeholder_pos;
        logger.debug(&format!(
          "PhraseMatcher: Empty prefix match result: {}",
          result
        ));
        return result;
      }

      let prefix_lower = prefix.to_lowercase();
      let result = voice_lower.starts_with(&prefix_lower) && voice_lower.len() > prefix_lower.len();
      logger.debug(&format!("PhraseMatcher: Prefix match result: {}", result));
      result
    } else {
      let pattern = format!(r"\b{}\b", regex::escape(&phrase.to_lowercase()));
      if let Ok(re) = Regex::new(&pattern) {
        let result = re.is_match(voice_lower);
        logger.debug(&format!("PhraseMatcher: Regex match result: {}", result));
        result
      } else {
        logger.warn(&format!(
          "PhraseMatcher: Failed to create regex for phrase '{}'",
          phrase
        ));
        false
      }
    }
  }

  pub fn extract_message(phrase: &str, voice_lower: &str, logger: &Logger) -> Option<String> {
    logger.debug(&format!(
      "PhraseMatcher: Extracting message from phrase '{}'",
      phrase
    ));
    if let Some(placeholder_pos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholder_pos];
      let prefix_lower = prefix.to_lowercase();

      if voice_lower.starts_with(&prefix_lower) && voice_lower.len() > prefix_lower.len() {
        let message = voice_lower[prefix_lower.len()..].to_string();
        logger.debug(&format!("PhraseMatcher: Extracted message '{}'", message));
        return Some(message);
      }
    }
    logger.debug("PhraseMatcher: No message extracted");
    None
  }
}
