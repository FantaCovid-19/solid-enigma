mod client;
mod commands;
mod config;
mod handlers;
mod utilities;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "DiscordTemplateBot", version, about = "A Discord bot template written in Rust")]
struct Cli {
  #[command(subcommand)]
  command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
  Help,
  CheckConfig,
  Generate(GenerateCommand),
}

#[derive(Args)]
pub struct GenerateCommand {
  name: String,

  #[arg(short, long)]
  category: String,

  #[arg(short, long)]
  description: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let cli = Cli::parse();

  match &cli.command {
    Some(Commands::Help) => {
      println!("Help command executed");
    }
    Some(Commands::CheckConfig) => {
      config::Config::load_from_file("Config.toml")?;
      println!("Configuration file is valid.");
    }
    Some(Commands::Generate(args)) => {
      println!("Command '{}' generated in category '{}'.", args.name, args.category);
    }
    None => client::start().await,
  }

  Ok(())
}
