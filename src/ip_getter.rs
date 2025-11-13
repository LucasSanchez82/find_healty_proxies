use std::result::Result::Ok;
use std::sync::Arc;

use tokio::sync::{Mutex, Semaphore};
use tracing::{debug, error, info};

use crate::config_manager::ConfigManager;
use crate::proxy_struct::{ProxyNested, ProxyRoot};
use crate::proxy_tester::test_proxy_nested;

const PROXY_API_URL: &str = "https://api.proxyscrape.com/v4/free-proxy-list/get?request=get_proxies&proxy_format=protocolipport&format=json";
const OUTPUT_JSON_FILE: &str = "output.json";
const OUTPUT_HEALTHY_JSON_FILE: &str = "output_healthy.json";
const OUTPUT_HEALTHY_TXT_FILE: &str = "output_healthy.txt";
pub struct IpGetter();

impl IpGetter {
    pub async fn process_json(
        json_content: String,
        healthy_file_content: Option<String>,
    ) -> anyhow::Result<()> {
        let config = ConfigManager::instance();

        // Parse the main proxy list
        let mut proxy_list: ProxyRoot = serde_json::from_str(&json_content)
            .expect("Failed to parse proxy JSON file");

        // Parse and merge existing healthy proxies if provided
        if let Some(healthy_content) = healthy_file_content {
            let healthy_proxies: Vec<ProxyNested> =
                serde_json::from_str(&healthy_content).unwrap_or_default();
            proxy_list.proxies.extend_from_slice(&healthy_proxies);
        }

        let total_proxies = proxy_list.proxies.len();
        info!("Testing {} proxies", total_proxies);

        // Pre-allocate vectors with estimated capacity to reduce reallocations
        let estimated_capacity = total_proxies / config.estimated_quality as usize;
        let healthy_proxies = Arc::new(Mutex::new(Vec::with_capacity(estimated_capacity)));
        let output_lines = Arc::new(Mutex::new(Vec::with_capacity(estimated_capacity)));

        // Limit concurrent proxy tests with semaphore
        let semaphore = Arc::new(Semaphore::new(config.semaphore as usize));

        // Spawn concurrent tasks to test each proxy
        let mut task_handles = Vec::with_capacity(total_proxies);

        for proxy in proxy_list.proxies {
            let log_line = format!(
                "Found proxy: {} [{}]\n",
                proxy.proxy, proxy.ip_data.isp
            );
            debug!("{}", log_line);

            // Clone Arc references for each task
            let healthy_proxies_clone = Arc::clone(&healthy_proxies);
            let output_lines_clone = Arc::clone(&output_lines);
            let semaphore_clone = Arc::clone(&semaphore);

            // Spawn task to test proxy
            let handle = tokio::spawn(async move {
                // Acquire permit to limit concurrency
                let _permit = semaphore_clone.acquire().await.unwrap();

                if test_proxy_nested(&proxy).await.unwrap_or(false) {
                    info!("✓ Proxy {} is healthy", proxy.proxy);

                    // Store healthy proxy and log line
                    healthy_proxies_clone.lock().await.push(proxy.clone());
                    output_lines_clone.lock().await.push(log_line);
                }
            });

            task_handles.push(handle);
        }

        // Wait for all proxy tests to complete
        for handle in task_handles {
            let _ = handle.await;
        }

        // Write text output file
        let output_text = output_lines.lock().await.join("");
        tokio::fs::write(OUTPUT_HEALTHY_TXT_FILE, output_text).await?;

        // Write JSON output file
        let healthy_proxy_list = healthy_proxies.lock().await;
        let json_output = serde_json::to_string(&*healthy_proxy_list)?;
        tokio::fs::write(OUTPUT_HEALTHY_JSON_FILE, json_output).await?;

        info!(
            "Found {} healthy proxies out of {}",
            healthy_proxy_list.len(),
            total_proxies
        );
        Ok(())
    }
    pub async fn get(
        retest_on_error: Option<bool>,
        json_file_content: Option<String>,
    ) -> anyhow::Result<()> {
        let should_retest = retest_on_error.unwrap_or(true);

        // Load existing healthy proxies if available
        let existing_healthy_proxies = Self::load_existing_healthy_proxies().await?;

        // If json content provided directly, process it
        if let Some(json_content) = json_file_content {
            return IpGetter::process_json(json_content, None).await;
        }

        // Try to read local output.json file
        match tokio::fs::read(OUTPUT_JSON_FILE).await {
            Ok(file_bytes) => {
                let json_content = String::from_utf8_lossy(&file_bytes).to_string();
                let healthy_json = serde_json::to_string(&existing_healthy_proxies)
                    .unwrap_or_default();
                IpGetter::process_json(json_content, Some(healthy_json)).await?;
            }
            Err(_) => {
                // File doesn't exist, fetch from API
                error!("Failed to read {}. Fetching from API...", OUTPUT_JSON_FILE);
                Self::fetch_and_process_from_api(should_retest, existing_healthy_proxies).await?;
            }
        }

        Ok(())
    }

    /// Load existing healthy proxies from file
    async fn load_existing_healthy_proxies() -> anyhow::Result<Vec<ProxyNested>> {
        let file_bytes = tokio::fs::read(OUTPUT_HEALTHY_JSON_FILE)
            .await
            .unwrap_or_default();
        let json_text = String::from_utf8_lossy(&file_bytes);
        let proxies = serde_json::from_str(&json_text).unwrap_or_default();
        Ok(proxies)
    }

    /// Fetch proxy list from API and process it
    async fn fetch_and_process_from_api(
        should_retest: bool,
        _existing_healthy_proxies: Vec<ProxyNested>,
    ) -> anyhow::Result<()> {
        info!("Fetching proxy list from API...");
        let response = reqwest::get(PROXY_API_URL).await?;

        if !response.status().is_success() {
            error!("API request failed with status: {}", response.status());
            return Ok(());
        }

        info!("Successfully fetched proxy list from API");
        let body: serde_json::Value = response
            .json()
            .await
            .expect("Failed to parse API response as JSON");

        let body_str = body.to_string();

        // Save raw response to file
        tokio::fs::write(OUTPUT_JSON_FILE, &body_str).await?;
        info!("Saved proxy list to {}", OUTPUT_JSON_FILE);

        // Retest with fetched data if requested
        if should_retest {
            Box::pin(IpGetter::get(Some(false), Some(body_str))).await?;
        }

        Ok(())
    }
}
