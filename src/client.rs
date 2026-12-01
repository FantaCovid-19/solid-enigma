use dotenv::dotenv;
use serenity::{Client, prelude::GatewayIntents};
use std::{env, time::Duration};
use tokio::time::sleep;

use crate::{
  config::{Config, ConfigKey},
  handlers::Handler,
  utilities::logger::Logger,
};

pub async fn start() {
  let _log_guard = Logger::init();
  tracing::info!("Starting bot...");

  if let Err(why) = dotenv() {
    tracing::error!("Failed to load .env file: {:?}", why);
  }

  let config = Config::load_from_file("Config.toml").expect("Failed to load configuration");
  let token = env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN not found");
  let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
  let mut client = Client::builder(&token, intents).event_handler(Handler).await.expect("Error creating client");
  let manager = client.shard_manager.clone();

  client.data.write().await.insert::<ConfigKey>(config);

  tokio::spawn(async move {
    loop {
      sleep(Duration::from_secs(30)).await;

      let shards = manager.runners.lock().await;

      for (id, shard) in shards.iter() {
        if let Some(latency) = shard.latency {
          tracing::debug!("Shard ID {} is {} with latency {:.1} ms", id, shard.stage, latency.as_secs_f64() * 1000.0);
        } else {
          tracing::debug!("Shard ID {} is {} with unknown latency", id, shard.stage);
        }
      }
    }
  });

  if let Err(why) = client.start_shards(2).await {
    tracing::error!("Client error: {:?}", why);
  }
}
