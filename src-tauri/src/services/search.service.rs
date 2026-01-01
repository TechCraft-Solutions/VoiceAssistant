/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::Response;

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

#[allow(non_snake_case)]
pub struct SearchService {
  logger: Logger,
}

impl SearchService {
  #[allow(non_snake_case)]
  pub fn new(logger: Logger) -> Self {
    SearchService { logger }
  }

  #[allow(non_snake_case)]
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
          let answer = self.extractConciseAnswer(&data);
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
          Response::error(format!("Failed to parse search response: {}", e))
        }
      },
      Err(e) => {
        self
          .logger
          .error(&format!("Failed to query DuckDuckGo: {}", e));
        Response::error(format!("Failed to perform search: {}", e))
      }
    }
  }

  #[allow(non_snake_case)]
  fn extractConciseAnswer(&self, data: &DuckDuckGoResponse) -> String {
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
