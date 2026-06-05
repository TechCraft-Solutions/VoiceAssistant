use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::response::{Response, Status};
use crate::services::search::SearchService;
use crate::services::tts::TtsService;

pub async fn process_search_mode(
  query: &str,
  search_service: &Arc<TokioMutex<SearchService>>,
  tts_service: &Arc<TokioMutex<TtsService>>,
  logger: &Logger,
) -> Result<(), String> {
  let search = search_service.lock().await;
  match search.search(query).await {
    Response {
      status: Status::Success,
      data,
      ..
    } => {
      if let Some(answer) = data.as_str() {
        logger.debug(&format!("Search result: {}", answer));
        let mut tts = tts_service.lock().await;
        let _ = tts.speak(answer, "text").await;
      }
    }
    Response { message, .. } => {
      logger.error(&format!("Search failed: {}", message));
    }
  }
  Ok(())
}
