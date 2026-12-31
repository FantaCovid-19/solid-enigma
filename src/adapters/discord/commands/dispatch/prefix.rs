use crate::adapters::discord::{
  commands::{Invocation, InvocationMode, find},
  data::ConfigKey,
};
use serenity::{model::channel::Message, prelude::Context};

pub async fn execute(ctx: &Context, message: Message) -> serenity::Result<()> {
  if message.author.bot {
    return Ok(());
  }

  let prefix = {
    let data = ctx.data.read().await;
    let Some(config) = data.get::<ConfigKey>() else {
      tracing::error!("AppConfig missing from serenity TypeMap");
      return Ok(());
    };

    config.bot.prefix.clone()
  };

  let Some(content) = message.content.strip_prefix(&prefix) else {
    return Ok(());
  };

  let mut parts = content.split_whitespace();
  let Some(name) = parts.next() else {
    return Ok(());
  };

  let args = parts.map(str::to_owned).collect();
  let Some(command) = find(name, InvocationMode::Prefix) else {
    return Ok(());
  };

  command.execute(ctx, Invocation::Prefix(Box::new(message)), args).await
}
