use crate::application::settings::AppConfig;
use serenity::{gateway::ShardManager, prelude::TypeMapKey};
use std::sync::Arc;

pub struct ConfigKey;
impl TypeMapKey for ConfigKey {
  type Value = AppConfig;
}

pub struct ShardManagerKey;
impl TypeMapKey for ShardManagerKey {
  type Value = Arc<ShardManager>;
}
