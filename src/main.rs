mod adapters;
mod bootstrap;
mod config;
mod shared;

rust_i18n::i18n!("locales", fallback = "en");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  bootstrap::init().await?;
  Ok(())
}
