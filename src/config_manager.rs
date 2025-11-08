use dotenvy::dotenv;
use std::env::var;
use std::sync::OnceLock;

pub struct ConfigManager {
    pub timeout_seconds: u8,
    pub connect_timeout_seconds: u8,
    pub semaphore: u16,
    pub estimated_quality: u8,
}

// Global singleton instance
static CONFIG: OnceLock<ConfigManager> = OnceLock::new();

impl ConfigManager {
    /// Get the singleton instance of ConfigManager
    pub fn instance() -> &'static ConfigManager {
        CONFIG.get_or_init(|| {
            // Load .env file only once
            dotenv().ok();

            let timeout_seconds: u8 = var("TIMEOUT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5);

            let connect_timeout_seconds: u8 = var("CONNECT_TIMEOUT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2);

            let semaphore: u16 = var("SEMAPHORE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(200);

            let estimated_quality: u8 = var("ESTIMATED_QUALITY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10);

            ConfigManager {
                connect_timeout_seconds,
                timeout_seconds,
                semaphore,
                estimated_quality,
            }
        })
    }
}
