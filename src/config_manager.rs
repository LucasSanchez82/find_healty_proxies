use anyhow::Ok;
use dotenvy::dotenv;
use std::env::var;

struct ConfigManager {
    timeout_seconds: u8,
    semaphore: u16,
}

impl ConfigManager {
    fn instance() -> ConfigManager {
        dotenv().unwrap();
        let timeout_seconds: u8 = str::parse(var("TIMEOUT").unwrap().as_str()).unwrap_or(5);
        let semaphore: u16 = str::parse(var(" SEMAPHORE").unwrap().as_str()).unwrap_or(200);

        ConfigManager {
            timeout_seconds,
            semaphore,
        }
    }
}
