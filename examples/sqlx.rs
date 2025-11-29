use anyhow::{Context, Ok, Result};
use scrapp_proxy::proxy_struct::{IpData, ProxyNested};
use sqlx::postgres::PgPoolOptions;
use time::{OffsetDateTime, PrimitiveDateTime};

#[tokio::main]
async fn main() -> Result<()> {
    let database_url = dotenvy::var("DATABASE_URL").context("DATABASE_URL must be set")?;

    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&database_url)
        .await
        .context(format!("failed to connect to : {}", &database_url))?;

    sqlx::migrate!().run(&db).await?;

    // Create sample proxies with full IP data
    let proxies = vec![
        ProxyNested {
            alive: true,
            alive_since: 1732896000.0,
            anonymity: "elite".to_string(),
            average_timeout: 250.0,
            first_seen: 1732800000.0,
            ip: "192.168.1.100".to_string(),
            ip_data: IpData {
                as_field: "AS15169".to_string(),
                asname: "GOOGLE".to_string(),
                city: "Mountain View".to_string(),
                continent: "North America".to_string(),
                continent_code: "NA".to_string(),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                district: "".to_string(),
                hosting: true,
                isp: "Google LLC".to_string(),
                lat: 37.4056,
                lon: -122.0775,
                mobile: false,
                org: "Google LLC".to_string(),
                proxy: false,
                region_name: "California".to_string(),
                status: "success".to_string(),
                timezone: "America/Los_Angeles".to_string(),
                zip: "94043".to_string(),
            },
            ip_data_last_update: 1732896000,
            last_seen: 1732896000.0,
            port: 8080,
            protocol: "http".to_string(),
            proxy: "192.168.1.100:8080".to_string(),
            ssl: false,
            timeout: 200.0,
            times_alive: 150,
            times_dead: 5,
            uptime: 96.7,
        },
        ProxyNested {
            alive: true,
            alive_since: 1732890000.0,
            anonymity: "anonymous".to_string(),
            average_timeout: 350.0,
            first_seen: 1732700000.0,
            ip: "10.0.0.50".to_string(),
            ip_data: IpData {
                as_field: "AS16509".to_string(),
                asname: "AMAZON-02".to_string(),
                city: "Seattle".to_string(),
                continent: "North America".to_string(),
                continent_code: "NA".to_string(),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                district: "".to_string(),
                hosting: true,
                isp: "Amazon.com, Inc.".to_string(),
                lat: 47.6062,
                lon: -122.3321,
                mobile: false,
                org: "Amazon Technologies Inc.".to_string(),
                proxy: false,
                region_name: "Washington".to_string(),
                status: "success".to_string(),
                timezone: "America/Los_Angeles".to_string(),
                zip: "98109".to_string(),
            },
            ip_data_last_update: 1732890000,
            last_seen: 1732890000.0,
            port: 3128,
            protocol: "https".to_string(),
            proxy: "10.0.0.50:3128".to_string(),
            ssl: true,
            timeout: 300.0,
            times_alive: 200,
            times_dead: 10,
            uptime: 95.2,
        },
        ProxyNested {
            alive: false,
            alive_since: 1732500000.0,
            anonymity: "transparent".to_string(),
            average_timeout: 500.0,
            first_seen: 1732400000.0,
            ip: "172.16.0.25".to_string(),
            ip_data: IpData {
                as_field: "AS13335".to_string(),
                asname: "CLOUDFLARENET".to_string(),
                city: "San Francisco".to_string(),
                continent: "North America".to_string(),
                continent_code: "NA".to_string(),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                district: "".to_string(),
                hosting: true,
                isp: "Cloudflare, Inc.".to_string(),
                lat: 37.7749,
                lon: -122.4194,
                mobile: false,
                org: "Cloudflare, Inc.".to_string(),
                proxy: false,
                region_name: "California".to_string(),
                status: "success".to_string(),
                timezone: "America/Los_Angeles".to_string(),
                zip: "94107".to_string(),
            },
            ip_data_last_update: 1732500000,
            last_seen: 1732850000.0,
            port: 8888,
            protocol: "http".to_string(),
            proxy: "172.16.0.25:8888".to_string(),
            ssl: false,
            timeout: 450.0,
            times_alive: 80,
            times_dead: 30,
            uptime: 72.7,
        },
    ];

    // Insert each proxy with its IP data using a transaction
    for proxy in proxies {
        let mut tx = db.begin().await?;

        // Convert Unix timestamps to PrimitiveDateTime
        let alive_since = OffsetDateTime::from_unix_timestamp(proxy.alive_since as i64)
            .ok()
            .map(|dt| PrimitiveDateTime::new(dt.date(), dt.time()));
        let first_seen = OffsetDateTime::from_unix_timestamp(proxy.first_seen as i64)
            .ok()
            .map(|dt| PrimitiveDateTime::new(dt.date(), dt.time()));

        // Insert proxy and get the generated ID
        let proxy_id = sqlx::query_scalar!(
            r#"
INSERT INTO proxy (
    alive, alive_since, anonymity, average_timeout, first_seen,
    ip, ip_data_last_update, last_seen, port, protocol,
    proxy, ssl, timeout, times_alive, times_dead, uptime
)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
RETURNING id
            "#,
            proxy.alive,
            alive_since,
            proxy.anonymity,
            proxy.average_timeout as i32,
            first_seen,
            proxy.ip,
            proxy.ip_data_last_update as i32,
            proxy.last_seen as i32,
            proxy.port as i32,
            proxy.protocol,
            proxy.proxy,
            proxy.ssl,
            proxy.timeout as i32,
            proxy.times_alive as i32,
            proxy.times_dead as i32,
            proxy.uptime as i32
        )
        .fetch_one(&mut *tx)
        .await
        .context("Failed to insert proxy")?;

        // Insert associated IP data
        sqlx::query!(
            r#"
INSERT INTO ip_data (
    id_proxy, "as", asname, city, continent, "continentCode",
    country, "countryCode", district, hosting, isp, lat, lon,
    mobile, org, proxy, "regionName", status, timezone, zip
)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
            "#,
            proxy_id,
            proxy.ip_data.as_field,
            proxy.ip_data.asname,
            proxy.ip_data.city,
            proxy.ip_data.continent,
            proxy.ip_data.continent_code,
            proxy.ip_data.country,
            proxy.ip_data.country_code,
            proxy.ip_data.district,
            proxy.ip_data.hosting,
            proxy.ip_data.isp,
            proxy.ip_data.lat.to_string(),
            proxy.ip_data.lon.to_string(),
            proxy.ip_data.mobile,
            proxy.ip_data.org,
            proxy.ip_data.proxy,
            proxy.ip_data.region_name,
            proxy.ip_data.status,
            proxy.ip_data.timezone,
            proxy.ip_data.zip
        )
        .execute(&mut *tx)
        .await
        .context("Failed to insert IP data")?;

        tx.commit().await?;
        println!("Inserted proxy {} with ID {}", proxy.ip, proxy_id);
    }

    // Fetch and display all proxies with their IP data
    let results = sqlx::query!(
        r#"
SELECT
    p.id, p.ip, p.port, p.protocol, p.ssl, p.alive,
    i.city, i.country, i."countryCode", i.isp, i.org
FROM proxy p
LEFT JOIN ip_data i ON p.id = i.id_proxy
ORDER BY p.id
        "#
    )
    .fetch_all(&db)
    .await
    .context("Failed to fetch proxies")?;

    println!("\n=== All proxies in database ===");
    for row in results {
        println!(
            "ID: {}, {}:{} ({}) - {} - City: {}, Country: {} ({}), ISP: {}",
            row.id,
            row.ip.unwrap_or_default(),
            row.port.unwrap_or(0),
            row.protocol.unwrap_or_default(),
            if row.alive.unwrap_or(false) {
                "ALIVE"
            } else {
                "DEAD"
            },
            row.city.unwrap_or_default(),
            row.country.unwrap_or_default(),
            row.countryCode.clone().unwrap_or_default(),
            row.isp.unwrap_or_default()
        );
    }

    Ok(())
}
