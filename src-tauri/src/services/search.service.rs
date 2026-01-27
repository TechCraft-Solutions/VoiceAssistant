/* sys lib */
use serde::{Deserialize, Serialize};

/* models */
use crate::models::response::Response;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[derive(Serialize, Deserialize, Debug)]
struct DuckDuckGoResponse {
  #[serde(rename = "AbstractText")]
  abstractText: String,
  #[serde(rename = "AbstractURL")]
  abstractURL: String,
  #[serde(rename = "Answer")]
  answer: String,
  #[serde(rename = "AnswerType")]
  answerType: String,
  #[serde(rename = "Definition")]
  definition: String,
  #[serde(rename = "DefinitionSource")]
  definitionSource: String,
  #[serde(rename = "Heading")]
  heading: String,
  #[serde(rename = "Image")]
  image: String,
  #[serde(rename = "Infobox")]
  infobox: serde_json::Value,
  #[serde(rename = "Redirect")]
  redirect: String,
  #[serde(rename = "RelatedTopics")]
  relatedTopics: serde_json::Value,
  #[serde(rename = "Results")]
  results: serde_json::Value,
  #[serde(rename = "Type")]
  resultType: String,
}

pub struct SearchService {
  logger: Logger,
}

#[allow(non_snake_case)]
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

  fn extractConciseAnswer(&self, data: &DuckDuckGoResponse) -> String {
    if !data.answer.is_empty() {
      return data.answer.clone();
    }
    if !data.abstractText.is_empty() {
      return data.abstractText.clone();
    }
    if !data.definition.is_empty() {
      return data.definition.clone();
    }
    "No concise answer found.".to_string()
  }
}
