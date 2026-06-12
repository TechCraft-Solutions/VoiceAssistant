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

    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      if prefix.is_empty() {
        let result = voice_lower.len() > placeholderPos;
        logger.debug(&format!(
          "PhraseMatcher: Empty prefix match result: {}",
          result
        ));
        return result;
      }

      let prefixLower = prefix.to_lowercase();
      let result = voice_lower.starts_with(&prefixLower) && voice_lower.len() > prefixLower.len();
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
    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      let prefixLower = prefix.to_lowercase();

      if voice_lower.starts_with(&prefixLower) && voice_lower.len() > prefixLower.len() {
        let message = voice_lower[prefixLower.len()..].to_string();
        logger.debug(&format!("PhraseMatcher: Extracted message '{}'", message));
        return Some(message);
      }
    }
    logger.debug("PhraseMatcher: No message extracted");
    None
  }
}
