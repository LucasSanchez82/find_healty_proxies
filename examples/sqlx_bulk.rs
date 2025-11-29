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
        ProxyNested {
            alive: true,
            alive_since: 1732920000.0,
            anonymity: "elite".to_string(),
            average_timeout: 180.0,
            first_seen: 1732600000.0,
            ip: "203.0.113.42".to_string(),
            ip_data: IpData {
                as_field: "AS8075".to_string(),
                asname: "MICROSOFT-CORP-MSN-AS-BLOCK".to_string(),
                city: "Redmond".to_string(),
                continent: "North America".to_string(),
                continent_code: "NA".to_string(),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                district: "".to_string(),
                hosting: true,
                isp: "Microsoft Corporation".to_string(),
                lat: 47.6740,
                lon: -122.1215,
                mobile: false,
                org: "Microsoft Corporation".to_string(),
                proxy: false,
                region_name: "Washington".to_string(),
                status: "success".to_string(),
                timezone: "America/Los_Angeles".to_string(),
                zip: "98052".to_string(),
            },
            ip_data_last_update: 1732920000,
            last_seen: 1732920000.0,
            port: 1080,
            protocol: "socks5".to_string(),
            proxy: "203.0.113.42:1080".to_string(),
            ssl: true,
            timeout: 150.0,
            times_alive: 300,
            times_dead: 2,
            uptime: 99.3,
        },
        ProxyNested {
            alive: true,
            alive_since: 1732910000.0,
            anonymity: "anonymous".to_string(),
            average_timeout: 420.0,
            first_seen: 1732750000.0,
            ip: "198.51.100.99".to_string(),
            ip_data: IpData {
                as_field: "AS20940".to_string(),
                asname: "AKAMAI-ASN1".to_string(),
                city: "Cambridge".to_string(),
                continent: "North America".to_string(),
                continent_code: "NA".to_string(),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                district: "".to_string(),
                hosting: true,
                isp: "Akamai Technologies".to_string(),
                lat: 42.3736,
                lon: -71.1097,
                mobile: false,
                org: "Akamai Technologies, Inc.".to_string(),
                proxy: false,
                region_name: "Massachusetts".to_string(),
                status: "success".to_string(),
                timezone: "America/New_York".to_string(),
                zip: "02142".to_string(),
            },
            ip_data_last_update: 1732910000,
            last_seen: 1732910000.0,
            port: 8000,
            protocol: "http".to_string(),
            proxy: "198.51.100.99:8000".to_string(),
            ssl: false,
            timeout: 400.0,
            times_alive: 120,
            times_dead: 15,
            uptime: 88.9,
        },
    ];

    println!("Inserting {} proxies using BULK INSERT (optimized)...\n", proxies.len());
    let start = std::time::Instant::now();

    // Use a single transaction for all inserts
    let mut tx = db.begin().await?;

    // Build the bulk INSERT query for proxies
    // This approach uses UNNEST to insert multiple rows in a single query
    let mut alive_vals = Vec::new();
    let mut alive_since_vals = Vec::new();
    let mut anonymity_vals = Vec::new();
    let mut average_timeout_vals = Vec::new();
    let mut first_seen_vals = Vec::new();
    let mut ip_vals = Vec::new();
    let mut ip_data_last_update_vals = Vec::new();
    let mut last_seen_vals = Vec::new();
    let mut port_vals = Vec::new();
    let mut protocol_vals = Vec::new();
    let mut proxy_vals = Vec::new();
    let mut ssl_vals = Vec::new();
    let mut timeout_vals = Vec::new();
    let mut times_alive_vals = Vec::new();
    let mut times_dead_vals = Vec::new();
    let mut uptime_vals = Vec::new();

    for proxy in &proxies {
        alive_vals.push(proxy.alive);

        let alive_since = OffsetDateTime::from_unix_timestamp(proxy.alive_since as i64)
            .ok()
            .map(|dt| PrimitiveDateTime::new(dt.date(), dt.time()));
        alive_since_vals.push(alive_since);

        anonymity_vals.push(proxy.anonymity.clone());
        average_timeout_vals.push(proxy.average_timeout as i32);

        let first_seen = OffsetDateTime::from_unix_timestamp(proxy.first_seen as i64)
            .ok()
            .map(|dt| PrimitiveDateTime::new(dt.date(), dt.time()));
        first_seen_vals.push(first_seen);

        ip_vals.push(proxy.ip.clone());
        ip_data_last_update_vals.push(proxy.ip_data_last_update as i32);
        last_seen_vals.push(proxy.last_seen as i32);
        port_vals.push(proxy.port as i32);
        protocol_vals.push(proxy.protocol.clone());
        proxy_vals.push(proxy.proxy.clone());
        ssl_vals.push(proxy.ssl);
        timeout_vals.push(proxy.timeout as i32);
        times_alive_vals.push(proxy.times_alive as i32);
        times_dead_vals.push(proxy.times_dead as i32);
        uptime_vals.push(proxy.uptime as i32);
    }

    // Insert all proxies in a single query using UNNEST and RETURNING all IDs
    let proxy_ids: Vec<i32> = sqlx::query_scalar(
        r#"
INSERT INTO proxy (
    alive, alive_since, anonymity, average_timeout, first_seen,
    ip, ip_data_last_update, last_seen, port, protocol,
    proxy, ssl, timeout, times_alive, times_dead, uptime
)
SELECT * FROM UNNEST(
    $1::boolean[],
    $2::timestamp[],
    $3::varchar[],
    $4::integer[],
    $5::timestamp[],
    $6::varchar[],
    $7::integer[],
    $8::integer[],
    $9::integer[],
    $10::varchar[],
    $11::varchar[],
    $12::boolean[],
    $13::integer[],
    $14::integer[],
    $15::integer[],
    $16::integer[]
)
RETURNING id
        "#,
    )
    .bind(&alive_vals)
    .bind(&alive_since_vals)
    .bind(&anonymity_vals)
    .bind(&average_timeout_vals)
    .bind(&first_seen_vals)
    .bind(&ip_vals)
    .bind(&ip_data_last_update_vals)
    .bind(&last_seen_vals)
    .bind(&port_vals)
    .bind(&protocol_vals)
    .bind(&proxy_vals)
    .bind(&ssl_vals)
    .bind(&timeout_vals)
    .bind(&times_alive_vals)
    .bind(&times_dead_vals)
    .bind(&uptime_vals)
    .fetch_all(&mut *tx)
    .await
    .context("Failed to bulk insert proxies")?;

    println!("✓ Inserted {} proxies in a single query", proxy_ids.len());

    // Now build the bulk INSERT for ip_data
    let mut id_proxy_vals = Vec::new();
    let mut as_vals = Vec::new();
    let mut asname_vals = Vec::new();
    let mut city_vals = Vec::new();
    let mut continent_vals = Vec::new();
    let mut continent_code_vals = Vec::new();
    let mut country_vals = Vec::new();
    let mut country_code_vals = Vec::new();
    let mut district_vals = Vec::new();
    let mut hosting_vals = Vec::new();
    let mut isp_vals = Vec::new();
    let mut lat_vals = Vec::new();
    let mut lon_vals = Vec::new();
    let mut mobile_vals = Vec::new();
    let mut org_vals = Vec::new();
    let mut proxy_bool_vals = Vec::new();
    let mut region_name_vals = Vec::new();
    let mut status_vals = Vec::new();
    let mut timezone_vals = Vec::new();
    let mut zip_vals = Vec::new();

    for (idx, proxy) in proxies.iter().enumerate() {
        id_proxy_vals.push(proxy_ids[idx]);
        as_vals.push(proxy.ip_data.as_field.clone());
        asname_vals.push(proxy.ip_data.asname.clone());
        city_vals.push(proxy.ip_data.city.clone());
        continent_vals.push(proxy.ip_data.continent.clone());
        continent_code_vals.push(proxy.ip_data.continent_code.clone());
        country_vals.push(proxy.ip_data.country.clone());
        country_code_vals.push(proxy.ip_data.country_code.clone());
        district_vals.push(proxy.ip_data.district.clone());
        hosting_vals.push(proxy.ip_data.hosting);
        isp_vals.push(proxy.ip_data.isp.clone());
        lat_vals.push(proxy.ip_data.lat.to_string());
        lon_vals.push(proxy.ip_data.lon.to_string());
        mobile_vals.push(proxy.ip_data.mobile);
        org_vals.push(proxy.ip_data.org.clone());
        proxy_bool_vals.push(proxy.ip_data.proxy);
        region_name_vals.push(proxy.ip_data.region_name.clone());
        status_vals.push(proxy.ip_data.status.clone());
        timezone_vals.push(proxy.ip_data.timezone.clone());
        zip_vals.push(proxy.ip_data.zip.clone());
    }

    // Insert all ip_data in a single query
    sqlx::query(
        r#"
INSERT INTO ip_data (
    id_proxy, "as", asname, city, continent, "continentCode",
    country, "countryCode", district, hosting, isp, lat, lon,
    mobile, org, proxy, "regionName", status, timezone, zip
)
SELECT * FROM UNNEST(
    $1::integer[],
    $2::varchar[],
    $3::varchar[],
    $4::varchar[],
    $5::varchar[],
    $6::varchar[],
    $7::varchar[],
    $8::varchar[],
    $9::varchar[],
    $10::boolean[],
    $11::varchar[],
    $12::varchar[],
    $13::varchar[],
    $14::boolean[],
    $15::varchar[],
    $16::boolean[],
    $17::varchar[],
    $18::varchar[],
    $19::varchar[],
    $20::varchar[]
)
        "#,
    )
    .bind(&id_proxy_vals)
    .bind(&as_vals)
    .bind(&asname_vals)
    .bind(&city_vals)
    .bind(&continent_vals)
    .bind(&continent_code_vals)
    .bind(&country_vals)
    .bind(&country_code_vals)
    .bind(&district_vals)
    .bind(&hosting_vals)
    .bind(&isp_vals)
    .bind(&lat_vals)
    .bind(&lon_vals)
    .bind(&mobile_vals)
    .bind(&org_vals)
    .bind(&proxy_bool_vals)
    .bind(&region_name_vals)
    .bind(&status_vals)
    .bind(&timezone_vals)
    .bind(&zip_vals)
    .execute(&mut *tx)
    .await
    .context("Failed to bulk insert IP data")?;

    println!("✓ Inserted {} ip_data records in a single query", proxy_ids.len());

    // Commit the transaction
    tx.commit().await?;

    let elapsed = start.elapsed();
    println!("\n✓ Total time: {:?}", elapsed);
    println!("✓ Queries executed: 2 (1 for proxies, 1 for ip_data)");
    println!("✓ Database round-trips: 3 (BEGIN + 2 INSERTs + COMMIT)");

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
