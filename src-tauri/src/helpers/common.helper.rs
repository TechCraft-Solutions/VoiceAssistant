pub struct CommonHelper;

impl CommonHelper {
  #[allow(non_snake_case)]
  pub fn cleanMarkdownForTts(text: &str) -> String {
    let cleaned = text.replace("*", "");

    cleaned.trim().to_string()
  }
}
