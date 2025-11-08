use reqwest::{Client, Proxy};
use std::sync::OnceLock;
use std::time::Duration;
use tracing::{debug, error};

use crate::config_manager::ConfigManager;

pub async fn test_proxy_health(protocol: &str, ip: &str, port: i64) -> anyhow::Result<bool> {
    // Build the proxy URL based on protocol
    let proxy_url = match protocol.to_lowercase().as_str() {
        "http" | "https" => format!("http://{}:{}", ip, port),
        "socks4" => format!("socks4://{}:{}", ip, port),
        "socks5" => format!("socks5://{}:{}", ip, port),
        _ => {
            error!("Unknown protocol: {}", protocol);
            return Ok(false);
        }
    };

    debug!("Testing proxy: {}", proxy_url);

    // Create a proxy configuration
    let proxy = Proxy::all(&proxy_url)?;
    let conf = ConfigManager::instance();
    // Build client with timeout and proxy
    let client = Client::builder()
        .proxy(proxy)
        .timeout(Duration::from_secs(conf.timeout_seconds as u64)) // Reduced to 3s for faster failure detection
        .connect_timeout(Duration::from_secs(conf.connect_timeout_seconds as u64)) // Separate connect timeout
        .pool_max_idle_per_host(0) // Disable connection pooling for proxies
        .danger_accept_invalid_certs(true)
        .build()?;

    // Test the proxy by making a request to a test endpoint
    match client.get("http://httpbin.org/ip").send().await {
        Ok(response) => {
            if response.status().is_success() {
                debug!("✓ Proxy {} is healthy", proxy_url);
                Ok(true)
            } else {
                error!(
                    "✗ Proxy {} returned status: {}",
                    proxy_url,
                    response.status()
                );
                Ok(false)
            }
        }
        Err(e) => {
            error!("✗ Proxy {} failed: {}", proxy_url, e);
            Ok(false)
        }
    }
}

// Helper function to test a ProxyNested struct
pub async fn test_proxy_nested(proxy: &crate::proxy_struct::ProxyNested) -> anyhow::Result<bool> {
    test_proxy_health(&proxy.protocol, &proxy.ip, proxy.port).await
}
