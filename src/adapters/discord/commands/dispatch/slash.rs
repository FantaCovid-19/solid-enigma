use crate::adapters::discord::commands::{Invocation, InvocationMode, all, find};
use rust_i18n::t;
use serenity::{
  builder::{CreateInteractionResponse, CreateInteractionResponseMessage},
  http::Http,
  model::application::{Command, CommandInteraction},
  prelude::Context,
};

pub async fn register(http: &Http) -> serenity::Result<()> {
  let definitions = all()
    .into_iter()
    .filter(|cmd| cmd.metadata().supports_slash)
    .map(|cmd| cmd.register())
    .collect();

  Command::set_global_commands(http, definitions).await?;
  Ok(())
}

pub async fn execute(ctx: &Context, interaction: CommandInteraction) -> serenity::Result<()> {
  let name = interaction.data.name.clone();

  let Some(command) = find(&name, InvocationMode::Slash) else {
    tracing::warn!("No command registered for slash command: {name}");
    let response = CreateInteractionResponse::Message(
      CreateInteractionResponseMessage::new()
        .content(t!("commands.unavailable").to_string())
        .ephemeral(true),
    );

    interaction.create_response(&ctx.http, response).await?;
    return Ok(());
  };

  command.execute(ctx, Invocation::Slash(Box::new(interaction)), Vec::new()).await
}
