use poise::FrameworkError;
use tracing::{error, warn};

use crate::data::Data;

pub type Error = anyhow::Error;

pub async fn handle(framework_error: FrameworkError<'_, Data, Error>) {
    match framework_error {
        FrameworkError::Command { error, ctx, .. } => {
            error!(
                command = %ctx.command().name,
                error = %error,
                "command execution failed"
            );
            if let Err(send_error) = ctx
                .send(
                    poise::CreateReply::default()
                        .content("Ocorreu um erro ao executar este comando.")
                        .ephemeral(true),
                )
                .await
            {
                warn!(error = %send_error, "failed to send ephemeral command error");
            }
        }
        other => {
            error!("Poise framework reported an error");
            if let Err(handler_error) = poise::builtins::on_error(other).await {
                warn!(error = %handler_error, "failed to handle Poise framework error");
            }
        }
    }
}
