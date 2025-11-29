use crate::ip_getter::IpGetter;
use tracing::error;
use tracing_subscriber::filter::EnvFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::prelude::__tracing_subscriber_SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

mod config_manager;
mod ip_getter;
mod proxy_struct;
mod proxy_tester;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
        .init();
    println!("Hello, world!");
    match IpGetter::get(None, None).await {
        Ok(_result) => {}
        Err(_) => error!("the get ip didn't worked"),
    };
}
