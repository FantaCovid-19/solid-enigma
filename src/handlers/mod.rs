mod ready;

use serenity::{
  async_trait,
  model::gateway::Ready,
  prelude::{Context, EventHandler},
};

pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
  async fn ready(&self, ctx: Context, ready: Ready) {
    ready::execute(ctx, ready).await;
  }
}
