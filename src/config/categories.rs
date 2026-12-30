use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct CategoriesFile {
  pub categories: HashMap<String, CategoryConfig>,
}

#[derive(Debug, Deserialize)]
pub struct CategoryConfig {
  pub name: String,
  pub description: String,
  pub commands: Vec<String>,
}
