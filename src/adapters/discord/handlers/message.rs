use crate::adapters::discord::commands::dispatch::prefix;
use serenity::{model::channel::Message, prelude::Context};

pub async fn execute(ctx: Context, message: Message) {
  if let Err(error) = prefix::execute(&ctx, message).await {
    tracing::error!("Failed to dispatch prefix command: {error}")
  }
}
