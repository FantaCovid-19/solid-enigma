# Discord - Rust Bot Template

> [!WARNING]
> This project is experimental, is still in development, and was created solely to learn Rust. Do not use it in production.

A Discord bot template written in Rust with Serenity. It includes a modular structure, TOML-based configuration, logging, and translations with `rust-i18n`.

## Requirements

- Rust and Cargo with support for the 2024 edition.
- An application and a bot created in the [Discord Developer Portal](https://discord.com/developers/applications).

For prefix commands, enable **Message Content Intent** in the Developer Portal. Invite the bot with the `bot` and `applications.commands` scopes.

## Settings

Create a `.env` file in the root:

```dotenv
DISCORD_TOKEN=your_bot_token
RUST_LOG=info
```

Do not share the token or commit it to the repository.

In `config/Config.toml`, configure the prefix and the default language:

```toml
[bot]
prefix = "!"
default_locale = "en-US"
```

The translations are located in `locales/`, organized by locale. The value of `default_locale` must match one of the available locales.

## Execute

From the project root:

```powershell
cargo run
```

## Example commands

- `/ping`
- `!ping`

Ping shows the gateway's latency.

## Project structure

```text
src/
  adapters/        # Discord and Serenity integration
  application/     # Discord-independent types and logic
  infrastructure/  # Configuration and logging
  bootstrap.rs     # Component initialization
  main.rs          # Entry point
config/            # TOML files
locales/           # Translations
```
