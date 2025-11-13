use std::result::Result::Ok;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::Semaphore;
use tracing::debug;
use tracing::error;
use tracing::info;

use crate::config_manager::ConfigManager;
use crate::proxy_struct::ProxyNested;
use crate::proxy_struct::ProxyRoot;
use crate::proxy_tester::test_proxy_nested;
pub struct IpGetter();

impl IpGetter {
    pub async fn process_json(
        file: String,
        healthy_file_option: Option<String>,
    ) -> anyhow::Result<()> {
        let conf = ConfigManager::instance();
        info!("Status code OK");
        let mut json_file: ProxyRoot = serde_json::from_str(&file).expect("expect file");
        let healthy_file_string = healthy_file_option.unwrap_or(String::new());
        let healthy_file: Vec<ProxyNested> =
            serde_json::from_str(&healthy_file_string).unwrap_or(Vec::new());

        json_file.proxies.extend_from_slice(&healthy_file);
        let total_proxies = json_file.proxies.len();
        info!("Testing {} proxies", total_proxies);

        // Pre-allocate vectors with estimated capacity (reduces reallocations)
        let proxies_vec = Arc::new(Mutex::new(Vec::with_capacity(
            total_proxies / conf.estimated_quality as usize,
        )));
        let output_lines = Arc::new(Mutex::new(Vec::with_capacity(
            total_proxies / conf.estimated_quality as usize,
        )));

        let semaphore = Arc::new(Semaphore::new(conf.semaphore as usize));

        // Pre-allocate task handles vector
        let mut handles = Vec::with_capacity(total_proxies);

        for proxie in json_file.proxies {
            let line = format!(
                "find a proxy with  : {} [{}]\n",
                proxie.proxy, proxie.ip_data.isp
            );
            debug!("{}", line);

            // Clone the Arc for each task
            let proxies_vec_clone = Arc::clone(&proxies_vec);
            let output_lines_clone = Arc::clone(&output_lines);
            let semaphore_clone = Arc::clone(&semaphore);

            // Spawn each task with owned values
            let handle = tokio::spawn(async move {
                // Acquire semaphore permit to limit concurrency
                let _permit = semaphore_clone.acquire().await.unwrap();

                if test_proxy_nested(&proxie).await.unwrap_or(false) {
                    info!("✓ Proxy {} is healthy", proxie.proxy);

                    // Lock and update shared state
                    proxies_vec_clone.lock().await.push(proxie.clone());
                    output_lines_clone.lock().await.push(line);
                }
            });

            handles.push(handle);
        }

        // Wait for all tasks to complete
        for handle in handles {
            let _ = handle.await;
        }

        // Write all results at once (batch write)
        let output_text = output_lines.lock().await.join("");
        tokio::fs::write("output_healthy.txt", output_text).await?;

        // Write the final JSON results
        let proxies = proxies_vec.lock().await;
        tokio::fs::write("output_healthy.json", serde_json::to_string(&*proxies)?).await?;

        info!(
            "Found {} healthy proxies out of {}",
            proxies.len(),
            total_proxies
        );
        Ok(())
    }
    pub async fn get(
        retest_on_error: Option<bool>,
        json_file: Option<String>,
    ) -> anyhow::Result<()> {
        let should_retest = retest_on_error.unwrap_or(true);
        let output_healthy_bytes = tokio::fs::read("output_healthy.json")
            .await
            .unwrap_or(Vec::new());
        let output_healthy_text = String::from_utf8_lossy(&output_healthy_bytes);
        let output_healthy: Vec<ProxyNested> = serde_json::from_str(&output_healthy_text)?;

        if let Some(file) = json_file {
            IpGetter::process_json(file, None).await?
        } else {
            match tokio::fs::read("output.json").await {
                Ok(file) => {
                    IpGetter::process_json(
                        String::from_utf8_lossy(&file).to_string(),
                        Some(serde_json::to_string(&output_healthy).unwrap_or(String::new())),
                    )
                    .await?
                }

                Err(_) => {
                    error!("an error appear during read of output.json");
                    let response = reqwest::get("https://api.proxyscrape.com/v4/free-proxy-list/get?request=get_proxies&proxy_format=protocolipport&format=json").await?;
                    info!("{:#?}", response);
                    if response.status().is_success() {
                        info!("Status code OK");
                        let body: serde_json::Value =
                            response.json().await.expect("The body throw an Error");
                        let body_str = body.to_string();
                        tokio::fs::write("output.json", &body_str).await?;
                        info!("File writed at output.json");
                        if should_retest {
                            Box::pin(IpGetter::get(Some(false), Some(body_str))).await?;
                        }
                    } else {
                        error!("Status code error")
                    };
                }
            }
        }

        Ok(())
    }
}
