use crate::utils::debug_logger::Logger;
use async_trait::async_trait;
#[async_trait]
pub trait ProviderTrait: Send + Sync {
  fn get_provider_name(&self) -> &'static str;
}
