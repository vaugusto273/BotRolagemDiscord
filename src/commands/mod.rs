mod info;
mod ping;

pub fn all() -> Vec<poise::Command<crate::data::Data, crate::error::Error>> {
    vec![ping::ping(), info::info()]
}
