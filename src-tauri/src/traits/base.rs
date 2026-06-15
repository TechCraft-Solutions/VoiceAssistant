use async_trait::async_trait;

use crate::helpers::debug_logger::Logger;

#[async_trait]
pub trait ProviderTrait: Send + Sync {
  fn get_provider_name(&self) -> &'static str;
}


