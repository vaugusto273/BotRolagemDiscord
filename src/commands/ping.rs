use crate::{data::Data, error::Error};
use poise::Context;

#[poise::command(slash_command, prefix_command)]
pub async fn ping(_ctx: Context<'_, Data, Error>) -> Result<(), Error> {
    Ok(())
}
