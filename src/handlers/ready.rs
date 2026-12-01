use serenity::{
  all::{ActivityData, OnlineStatus},
  model::gateway::Ready,
  prelude::Context,
};

pub async fn execute(ctx: Context, ready: Ready) {
  ctx.set_presence(Some(ActivityData::watching("Text Channels")), OnlineStatus::DoNotDisturb);

  if let Some(shard) = ready.shard {
    tracing::info!("{} is connected on shard {} total {}", ready.user.name, shard.id, shard.total);
  }
}
