use crate::{
  adapters::discord::client,
  infrastructure::{config, logging::Logger},
};
use std::{env, error::Error};

pub async fn init() -> Result<(), Box<dyn Error>> {
  let _log_guard = Logger::init();
  tracing::info!("Starting bot...");

  if let Err(why) = dotenv::dotenv() {
    tracing::error!("Failed to load .env file: {:?}", why);
  }

  let config = config::load_from_dir("config")?;
  let locales = rust_i18n::available_locales!();
  config.validate_locale(&locales)?;
  rust_i18n::set_locale(&config.bot.default_locale);

  let token = env::var("DISCORD_TOKEN")?;

  client::start(config, token).await?;
  Ok(())
}
