use crate::adapters::discord::commands::dispatch::slash;
use serenity::{model::application::Interaction, prelude::Context};

pub async fn execute(ctx: Context, interaction: Interaction) {
  let Interaction::Command(command) = interaction else {
    return;
  };

  if let Err(error) = slash::execute(&ctx, command).await {
    tracing::error!("Failed to dispatch slash command: {error}");
  }
}
