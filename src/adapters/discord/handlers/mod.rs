mod interaction_create;
mod message;
mod ready;

use serenity::{
  async_trait,
  model::{application::Interaction, channel::Message, gateway::Ready},
  prelude::{Context, EventHandler},
};

pub(crate) struct DiscordEventHandler;

#[async_trait]
impl EventHandler for DiscordEventHandler {
  async fn ready(&self, ctx: Context, ready: Ready) {
    ready::execute(ctx, ready).await;
  }

  async fn message(&self, ctx: Context, message: Message) {
    message::execute(ctx, message).await;
  }

  async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
    interaction_create::execute(ctx, interaction).await;
  }
}
