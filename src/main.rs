mod commands;
mod config;
mod data;
mod error;
mod events;

use anyhow::{Context as _, Result};
use poise::serenity_prelude as serenity;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Arc::new(config::Config::from_env()?);
    let options = poise::FrameworkOptions {
        commands: commands::all(),
        prefix_options: poise::PrefixFrameworkOptions {
            prefix: Some(config.command_prefix.clone().into()),
            ..Default::default()
        },
        on_error: |framework_error| Box::pin(error::handle(framework_error)),
        event_handler: |_framework, event| {
            Box::pin(async move {
                events::handle(event);
                Ok(())
            })
        },
        ..Default::default()
    };

    let setup_config = Arc::clone(&config);
    let framework = poise::Framework::builder()
        .options(options)
        .setup(move |ctx, _ready, framework| {
            let config = Arc::clone(&setup_config);
            Box::pin(async move {
                // Set DISCORD_GUILD_ID for quick development updates; otherwise register globally.
                if let Some(guild_id) = config.guild_id {
                    poise::builtins::register_in_guild(
                        &ctx.http,
                        &framework.options().commands,
                        guild_id,
                    )
                    .await
                    .context("failed to register guild commands")?;
                } else {
                    poise::builtins::register_globally(&ctx.http, &framework.options().commands)
                        .await
                        .context("failed to register global commands")?;
                }

                Ok(data::Data { config })
            })
        })
        .build();

    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::MESSAGE_CONTENT;
    serenity::ClientBuilder::new(&config.discord_token, intents)
        .framework(framework)
        .await
        .context("failed to create Discord client")?
        .start()
        .await
        .context("Discord client stopped with an error")
}
