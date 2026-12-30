#[derive(Debug)]
pub struct BotConfig {
  pub prefix: String,
  pub default_locale: String,
}

impl Default for BotConfig {
  fn default() -> Self {
    Self {
      prefix: "!".to_string(),
      default_locale: "en-US".to_string(),
    }
  }
}
