use super::AppConfig;

fn invalid_string(value: &str) -> bool {
  value.trim().is_empty() || value.trim() != value
}

impl AppConfig {
  pub fn validate(&self) -> Result<(), String> {
    if invalid_string(&self.bot.prefix) {
      return Err("bot.prefix must not be empty or have surrounding whitespace.".into());
    }

    if invalid_string(&self.bot.default_locale) {
      return Err("bot.default_locale must not be empty or have surrounding whitespace.".into());
    }

    if self.categories.is_empty() {
      return Err("categories must not be empty.".into());
    }

    for (key, category) in &self.categories {
      if invalid_string(key) {
        return Err("category key must not be empty or have surrounding whitespace.".into());
      }
      if invalid_string(&category.name) {
        return Err(format!("categories.{key}.name must not be empty or have surrounding whitespace."));
      }
      if invalid_string(&category.description) {
        return Err(format!("categories.{key}.description must not be empty or have surrounding whitespace."));
      }
      if category.commands.is_empty() || category.commands.iter().any(|cmd| invalid_string(cmd)) {
        return Err(format!("categories.{key}.commands contains invalid text."));
      }
    }

    Ok(())
  }

  pub fn validate_locale<T: AsRef<str>>(&self, supported: &[T]) -> Result<(), String> {
    if supported.iter().any(|locale| locale.as_ref() == self.bot.default_locale.as_str()) {
      return Ok(());
    }

    let available = supported.iter().map(|locale| locale.as_ref()).collect::<Vec<_>>().join(", ");

    Err(format!(
      "Unsupported bot.default_locale '{}'. Available locales: {}",
      self.bot.default_locale, available
    ))
  }
}
