use serde::Deserialize;
use serenity::prelude::TypeMapKey;
use std::{collections::HashMap, fs};

#[derive(Debug, Deserialize)]
pub struct Config {
  pub categories: HashMap<String, CategoryConfig>,
}

#[derive(Debug, Deserialize)]
pub struct CategoryConfig {
  pub name: String,
  pub description: String,
  pub commands: Vec<String>,
}

impl Config {
  pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
    let config_content = fs::read_to_string(path)?;
    Ok(toml::from_str(&config_content)?)
  }

  pub fn category_for(&self, command_name: &str) -> Option<&str> {
    self
      .categories
      .iter()
      .find_map(|(category, config)| config.commands.iter().any(|cmd| cmd == command_name).then_some(category.as_str()))
  }
}

pub struct ConfigKey;

impl TypeMapKey for ConfigKey {
  type Value = Config;
}
