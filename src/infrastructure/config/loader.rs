use crate::application::settings::{AppConfig, BotConfig, CategoryConfig};
use serde::Deserialize;
use std::{collections::HashMap, error::Error, fs, io, path::Path};

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct BotFile {
  bot: BotSettingsFile,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
struct BotSettingsFile {
  prefix: String,
  default_locale: String,
}

impl Default for BotSettingsFile {
  fn default() -> Self {
    let defaults = BotConfig::default();

    Self {
      prefix: defaults.prefix,
      default_locale: defaults.default_locale,
    }
  }
}

#[derive(Debug, Deserialize)]
struct CategoriesFile {
  categories: HashMap<String, CategoryFile>,
}

#[derive(Debug, Deserialize)]
struct CategoryFile {
  name: String,
  description: String,
  commands: Vec<String>,
}

pub fn load_from_dir(dir: impl AsRef<Path>) -> Result<AppConfig, Box<dyn Error>> {
  let dir = dir.as_ref();

  let bot: BotFile = toml::from_str(&fs::read_to_string(dir.join("Config.toml"))?)?;
  let categories: CategoriesFile = toml::from_str(&fs::read_to_string(dir.join("Categories.toml"))?)?;

  let config = AppConfig {
    bot: BotConfig {
      prefix: bot.bot.prefix,
      default_locale: bot.bot.default_locale,
    },
    categories: categories
      .categories
      .into_iter()
      .map(|(key, category)| {
        (
          key,
          CategoryConfig {
            name: category.name,
            description: category.description,
            commands: category.commands,
          },
        )
      })
      .collect(),
  };

  config.validate().map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;

  Ok(config)
}
