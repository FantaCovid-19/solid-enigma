use crate::application::settings::AppConfig;
use serenity::prelude::TypeMapKey;

pub struct ConfigKey;
impl TypeMapKey for ConfigKey {
  type Value = AppConfig;
}
