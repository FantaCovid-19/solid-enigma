use crate::adapters::discord::{
  commands::{CommandMetadata, DiscordCommand, Invocation},
  data::ShardManagerKey,
};
use rust_i18n::t;
use serenity::{
  async_trait,
  builder::{CreateInteractionResponse, CreateInteractionResponseMessage},
  prelude::Context,
};
use std::time::Duration;

pub struct Ping;

#[async_trait]
impl DiscordCommand for Ping {
  fn metadata(&self) -> CommandMetadata {
    CommandMetadata {
      id: "ping",
      name_key: "commands.ping.name",
      description_key: "commands.ping.description",
      supports_prefix: true,
      supports_slash: true,
    }
  }

  async fn execute(&self, ctx: &Context, invocation: Invocation, _args: Vec<String>) -> serenity::Result<()> {
    let content = match gateway_latency(ctx).await {
      Some(latency) => t!("commands.ping.response", latency = format!("{:.0}", latency.as_secs_f64() * 1000.0)).to_string(),
      None => t!("commands.ping.unavailable").to_string(),
    };

    match invocation {
      Invocation::Prefix(message) => {
        message.channel_id.say(&ctx.http, content).await?;
      }

      Invocation::Slash(interaction) => {
        let response = CreateInteractionResponse::Message(CreateInteractionResponseMessage::new().content(content).ephemeral(true));

        interaction.create_response(&ctx.http, response).await?;
      }
    }

    Ok(())
  }
}

async fn gateway_latency(ctx: &Context) -> Option<Duration> {
  let shard_manager = {
    let data = ctx.data.read().await;
    data.get::<ShardManagerKey>()?.clone()
  };

  let runners = shard_manager.runners.lock().await;
  runners.get(&ctx.shard_id).and_then(|runner| runner.latency)
}
