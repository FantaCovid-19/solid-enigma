use crate::{
  adapters::discord::{data::ConfigKey, handlers::Handler},
  application::settings::AppConfig,
};
use serenity::{Client, prelude::GatewayIntents};
use std::time::Duration;
use tokio::time::sleep;

pub async fn start(config: AppConfig, token: String) -> serenity::Result<()> {
  let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
  let mut client = Client::builder(&token, intents).event_handler(Handler).await?;

  let manager = client.shard_manager.clone();
  client.data.write().await.insert::<ConfigKey>(config);

  tokio::spawn(async move {
    loop {
      sleep(Duration::from_secs(30)).await;
      let shard = manager.runners.lock().await;

      for (shard_id, shard_runner) in shard.iter() {
        if let Some(latency) = shard_runner.latency {
          tracing::debug!(
            "Shard ID {} is {} with latency {:.1} ms",
            shard_id,
            shard_runner.stage,
            latency.as_secs_f64() * 1000.0
          );
        } else {
          tracing::debug!("Shard ID {} is {} with unknown latency", shard_id, shard_runner.stage);
        }
      }
    }
  });

  client.start_shards(2).await?;
  Ok(())
}
