/* sys lib */
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct Command {
  pub id: String,
  pub name: String,
  pub triggerPhrase: String,
  pub target: String,
  pub commandType: String,
}
