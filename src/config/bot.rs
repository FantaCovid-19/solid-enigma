use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct BotFile {
  pub bot: BotConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct BotConfig {
  pub prefix: String,
  pub default_locale: String,
}

impl Default for BotConfig {
  fn default() -> Self {
    Self {
      prefix: "!".to_string(),
      default_locale: "en".to_string(),
    }
  }
}
