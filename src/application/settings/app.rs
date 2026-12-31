use super::{BotConfig, CategoryConfig};
use std::collections::HashMap;

#[derive(Debug)]
pub struct AppConfig {
  pub bot: BotConfig,
  pub categories: HashMap<String, CategoryConfig>,
}
