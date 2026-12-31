use std::io;
use tracing_appender::{non_blocking::WorkerGuard, rolling::daily};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub struct Logger;
impl Logger {
  pub fn init() -> WorkerGuard {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,serenity=warn"));
    let files = daily("logs", "bot.log");
    let (writer, guard) = tracing_appender::non_blocking(files);

    tracing_subscriber::registry()
      .with(filter)
      .with(
        fmt::layer()
          .event_format(fmt::format().compact().with_thread_names(false).with_source_location(false))
          .with_writer(io::stderr),
      )
      .with(fmt::layer().json().flatten_event(true).with_writer(writer))
      .init();

    guard
  }
}
