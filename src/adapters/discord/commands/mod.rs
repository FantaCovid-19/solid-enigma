pub mod dispatch;
mod metadata;

pub mod utility;

use metadata::{CommandMetadata, InvocationMode};
use serenity::{
  async_trait,
  builder::CreateCommand,
  model::{application::CommandInteraction, channel::Message},
  prelude::Context,
};

pub(crate) enum Invocation {
  Prefix(Box<Message>),
  Slash(Box<CommandInteraction>),
}

#[async_trait]
pub(crate) trait DiscordCommand: Send + Sync {
  fn metadata(&self) -> CommandMetadata;

  async fn execute(&self, ctx: &Context, invocation: Invocation, args: Vec<String>) -> serenity::Result<()>;

  fn register(&self) -> CreateCommand {
    let metadata = self.metadata();
    let mut command = CreateCommand::new(metadata.id).description(rust_i18n::t!(metadata.description_key).to_string());

    for locale in rust_i18n::available_locales!() {
      let locale = locale.into_owned();
      let name = rust_i18n::t!(metadata.name_key, locale = locale.as_str()).to_string();
      let description = rust_i18n::t!(metadata.description_key, locale = locale.as_str()).to_string();

      command = command.name_localized(locale.clone(), name).description_localized(locale, description);
    }

    command
  }
}

pub(crate) fn all() -> Vec<Box<dyn DiscordCommand>> {
  vec![Box::new(utility::ping::Ping)]
}

pub(crate) fn find(name: &str, mode: InvocationMode) -> Option<Box<dyn DiscordCommand>> {
  all().into_iter().find(|cmd| {
    let metadata = cmd.metadata();

    let name_matches = metadata.id.eq_ignore_ascii_case(name)
      || (matches!(mode, InvocationMode::Slash)
        && rust_i18n::available_locales!().iter().any(|locale| {
          rust_i18n::t!(metadata.name_key, locale = locale.as_ref())
            .to_string()
            .eq_ignore_ascii_case(name)
        }));

    let mode_supported = match mode {
      InvocationMode::Prefix => metadata.supports_prefix,
      InvocationMode::Slash => metadata.supports_slash,
    };

    name_matches && mode_supported
  })
}
