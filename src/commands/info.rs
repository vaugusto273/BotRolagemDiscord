use crate::{data::Data, error::Error};
use poise::Context;

#[poise::command(slash_command, prefix_command)]
pub async fn info(ctx: Context<'_, Data, Error>) -> Result<(), Error> {
    let _shared_config = &ctx.data().config;
    Ok(())
}
