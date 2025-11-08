use std::result::Result::Ok;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::debug;
use tracing::error;
use tracing::info;

use crate::proxy_struct::ProxyRoot;
use crate::proxy_tester::test_proxy_nested;
pub struct IpGetter();

impl IpGetter {
    pub async fn get() -> anyhow::Result<()> {
        match tokio::fs::read("output.json").await {
            Ok(file) => {
                info!("Status code OK");
                let file_str = String::from_utf8_lossy(&file);
                let json_file: ProxyRoot = serde_json::from_str(&file_str).expect("expect file");

                let total_proxies = json_file.proxies.len();
                info!("Testing {} proxies", total_proxies);

                // Pre-allocate vectors with estimated capacity (reduces reallocations)
                let proxies_vec = Arc::new(Mutex::new(Vec::with_capacity(total_proxies / 10)));
                let output_lines = Arc::new(Mutex::new(Vec::with_capacity(total_proxies / 10)));

                // Use semaphore to limit concurrency
                use tokio::sync::Semaphore;
                let semaphore = Arc::new(Semaphore::new(200));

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
                            proxies_vec_clone.lock().await.push(proxie.proxy.clone());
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
                tokio::fs::write(
                    "output_healthy.json",
                    serde_json::to_string(&*proxies)?,
                ).await?;

                info!("Found {} healthy proxies out of {}", proxies.len(), total_proxies);
            }

            Err(_) => {
                error!("an error appear during read of output.json");
                let response = reqwest::get("https://api.proxyscrape.com/v4/free-proxy-list/get?request=get_proxies&proxy_format=protocolipport&format=json").await?;
                info!("{:#?}", response);
                if response.status().is_success() {
                    info!("Status code OK");
                    let body: serde_json::Value =
                        response.json().await.expect("The body throw an Error");
                    tokio::spawn(tokio::fs::write("output.json", body.to_string()));
                    info!("File writed at output.json")
                } else {
                    error!("Status code error")
                };
            }
        }

        Ok(())
    }
}
