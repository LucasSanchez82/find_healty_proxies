use reqwest::{Client, Proxy};
use std::time::Duration;
use tracing::{debug, error, info};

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

    info!("Testing proxy: {}", proxy_url);

    // Create a proxy configuration
    let proxy = Proxy::all(&proxy_url)?;

    // Build client with timeout and proxy
    let client = Client::builder()
        .proxy(proxy)
        .timeout(Duration::from_secs(10)) // 10 second timeout
        .danger_accept_invalid_certs(true) // Some proxies have self-signed certs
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
