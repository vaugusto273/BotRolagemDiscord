use anyhow::{Context as _, Result};
use poise::serenity_prelude::GuildId;
use std::env;

pub struct Config {
    pub discord_token: String,
    pub guild_id: Option<GuildId>,
    pub command_prefix: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let discord_token =
            env::var("DISCORD_TOKEN").context("DISCORD_TOKEN must be set in the environment")?;
        let guild_id = env::var("DISCORD_GUILD_ID")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(|value| {
                value
                    .parse::<u64>()
                    .map(GuildId::new)
                    .context("DISCORD_GUILD_ID must be a valid numeric guild ID")
            })
            .transpose()?;
        let command_prefix = env::var("COMMAND_PREFIX").unwrap_or_else(|_| "!".to_owned());

        Ok(Self {
            discord_token,
            guild_id,
            command_prefix,
        })
    }
}
