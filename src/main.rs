use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

pub mod actions;
pub mod app;
pub mod components;
pub mod error;
pub mod message;
pub mod model;
pub mod view;

fn main() -> iced::Result {
    tracing_subscriber::registry()
        .with(EnvFilter::new("file_explorer=debug,error"))
        .with(tracing_subscriber::fmt::layer())
        .init();
    log::info!("logging enabled");

    app::run()
}
