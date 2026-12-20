use poise::serenity_prelude::{FullEvent, Ready};
use tracing::info;

pub fn handle(event: &FullEvent) {
    if let FullEvent::Ready { data_about_bot } = event {
        log_ready(data_about_bot);
    }
}

pub fn log_ready(ready: &Ready) {
    info!(username = %ready.user.name, user_id = %ready.user.id, "bot is online");
}
