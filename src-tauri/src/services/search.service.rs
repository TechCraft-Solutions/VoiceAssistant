use serde::{Deserialize, Serialize};

use crate::models::response::{Response, Status};
use crate::utils::debug_logger::Logger;

#[derive(Serialize, Deserialize, Debug)]
struct DuckDuckGoResponse {
  #[serde(rename = "AbstractText")]
  abstract_text: String,
  #[serde(rename = "AbstractURL")]
  abstract_url: String,
  #[serde(rename = "Answer")]
  answer: String,
  #[serde(rename = "AnswerType")]
  answer_type: String,
  #[serde(rename = "Definition")]
  definition: String,
  #[serde(rename = "DefinitionSource")]
  definition_source: String,
  #[serde(rename = "Heading")]
  heading: String,
  #[serde(rename = "Image")]
  image: String,
  #[serde(rename = "Infobox")]
  infobox: serde_json::Value,
  #[serde(rename = "Redirect")]
  redirect: String,
  #[serde(rename = "RelatedTopics")]
  related_topics: serde_json::Value,
  #[serde(rename = "Results")]
  results: serde_json::Value,
  #[serde(rename = "Type")]
  result_type: String,
}

pub struct SearchService {
  logger: Logger,
}

impl SearchService {
  pub fn new(logger: Logger) -> Self {
    SearchService { logger }
  }

  pub async fn search(&self, query: &str) -> Response {
    self
      .logger
      .debug(&format!("Search Service: Searching for '{}'", query));

    let client = reqwest::Client::new();
    let url = "https://api.duckduckgo.com/";

    let params = [
      ("q", query),
      ("format", "json"),
      ("no_html", "1"),
      ("skip_disambig", "1"),
    ];

    match client.get(url).query(&params).send().await {
      Ok(response) => match response.json::<DuckDuckGoResponse>().await {
        Ok(data) => {
          let answer = self.extract_concise_answer(&data);
          self
            .logger
            .success(&format!("Search Service: Found answer for '{}'", query));
          Response::success(
            "Search completed successfully".to_string(),
            serde_json::to_value(answer).unwrap(),
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Failed to parse DuckDuckGo response: {}", e));
          Response::error(
            Status::Error,
            format!("Failed to parse search response: {}", e),
          )
        }
      },
      Err(e) => {
        self
          .logger
          .error(&format!("Failed to query DuckDuckGo: {}", e));
        Response::error(Status::Error, format!("Failed to perform search: {}", e))
      }
    }
  }

  pub async fn find_youtube_link(&self, query: &str) -> Option<String> {
    self.logger.debug(&format!(
      "Search Service: Looking for YouTube link for '{}'",
      query
    ));

    let client = reqwest::Client::new();
    let url = format!(
      "https://duckduckgo.com/html/?q=site:music.youtube.com+{}",
      urlencoding::encode(query)
    );

    match client
      .get(url)
      .header("User-Agent", "Mozilla/5.0")
      .send()
      .await
    {
      Ok(response) => {
        if let Ok(text) = response.text().await {
          if let Some(pos) = text.find("watch?v=") {
            let start = pos;
            if let Some(end) = text[start..].find("\"") {
              let mut link = text[start..start + end].to_string();
              if !link.contains("autoplay=1") {
                if link.contains("?") {
                  link.push_str("&autoplay=1");
                } else {
                  link.push_str("?autoplay=1");
                }
              }
              let full_link = format!("https://music.youtube.com/{}", link);
              self.logger.success(&format!(
                "Search Service: Found YouTube Music link: {}",
                full_link
              ));
              return Some(full_link);
            }
          }
        }
      }
      Err(e) => {
        self.logger.error(&format!(
          "Search Service: Failed to find YouTube link: {}",
          e
        ));
      }
    }
    None
  }

  fn extract_concise_answer(&self, data: &DuckDuckGoResponse) -> String {
    if !data.answer.is_empty() {
      return data.answer.clone();
    }
    if !data.abstract_text.is_empty() {
      return data.abstract_text.clone();
    }
    if !data.definition.is_empty() {
      return data.definition.clone();
    }
    "No concise answer found.".to_string()
  }
}
