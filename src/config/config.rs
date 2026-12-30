use super::{
  bot::{BotConfig, BotFile},
  categories::{CategoriesFile, CategoryConfig},
};

use std::{collections::HashMap, error::Error, fs, io, path::Path};

#[derive(Debug)]
pub struct AppConfig {
  pub bot: BotConfig,
  pub categories: HashMap<String, CategoryConfig>,
}

fn invalid_string(value: &str) -> bool {
  value.trim().is_empty() || value.trim() != value
}

impl AppConfig {
  pub fn load_from_dir(dir: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
    let dir = dir.as_ref();

    let bot_content = fs::read_to_string(dir.join("Config.toml"))?;
    let bot_file: BotFile = toml::from_str(&bot_content)?;

    let categories_content = fs::read_to_string(dir.join("Categories.toml"))?;
    let categories_file: CategoriesFile = toml::from_str(&categories_content)?;

    let config = Self {
      bot: bot_file.bot,
      categories: categories_file.categories,
    };

    config.validate().map_err(|msg| io::Error::new(io::ErrorKind::InvalidData, msg))?;

    Ok(config)
  }

  pub fn validate_locale<T: AsRef<str>>(&self, supported: &[T]) -> io::Result<()> {
    if supported.iter().any(|locale| locale.as_ref() == self.bot.default_locale.as_str()) {
      return Ok(());
    }

    let available = supported.iter().map(|locale| locale.as_ref()).collect::<Vec<_>>().join(", ");

    Err(io::Error::new(
      io::ErrorKind::InvalidData,
      format!("Unsupported bot.default_locale '{}'. Available locales: {}", self.bot.default_locale, available),
    ))
  }

  fn validate(&self) -> Result<(), String> {
    if invalid_string(&self.bot.prefix) {
      return Err("bot.prefix must not be empty or have leading/trailing whitespace.".into());
    }

    if invalid_string(&self.bot.default_locale) {
      return Err("bot.default_locale must not be empty or have leading/trailing whitespace.".into());
    }

    if self.categories.is_empty() {
      return Err("categories must not be empty.".into());
    }

    for (key, category) in &self.categories {
      if invalid_string(key) {
        return Err("category key must not be empty or have leading/trailing whitespace.".into());
      }

      if invalid_string(&category.name) {
        return Err(format!("categories.{}.name must not be empty or have leading/trailing whitespace.", key));
      }

      if invalid_string(&category.description) {
        return Err(format!("categories.{}.description must not be empty or have leading/trailing whitespace.", key));
      }

      if category.commands.is_empty() || category.commands.iter().any(|cmd| invalid_string(cmd)) {
        return Err(format!("categories.{}.commands must not be empty or have leading/trailing whitespace.", key));
      }
    }

    Ok(())
  }
}
