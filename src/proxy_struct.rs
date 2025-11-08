use serde_derive::Deserialize;
use serde_derive::Serialize;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyRoot {
    pub limit: i64,
    pub nextpage: bool,
    pub proxies: Vec<ProxyNested>,
    #[serde(rename = "shown_records")]
    pub shown_records: i64,
    pub skip: i64,
    #[serde(rename = "total_records")]
    pub total_records: i64,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyNested {
    pub alive: bool,
    #[serde(rename = "alive_since")]
    pub alive_since: f64,
    pub anonymity: String,
    #[serde(rename = "average_timeout")]
    pub average_timeout: f64,
    #[serde(rename = "first_seen")]
    pub first_seen: f64,
    pub ip: String,
    #[serde(rename = "ip_data")]
    pub ip_data: IpData,
    #[serde(rename = "ip_data_last_update")]
    pub ip_data_last_update: i64,
    #[serde(rename = "last_seen")]
    pub last_seen: f64,
    pub port: i64,
    pub protocol: String,
    pub proxy: String,
    pub ssl: bool,
    pub timeout: f64,
    #[serde(rename = "times_alive")]
    pub times_alive: i64,
    #[serde(rename = "times_dead")]
    pub times_dead: i64,
    pub uptime: f64,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpData {
    #[serde(rename = "as")]
    pub as_field: String,
    pub asname: String,
    pub city: String,
    pub continent: String,
    pub continent_code: String,
    pub country: String,
    pub country_code: String,
    pub district: String,
    pub hosting: bool,
    pub isp: String,
    pub lat: f64,
    pub lon: f64,
    pub mobile: bool,
    pub org: String,
    pub proxy: bool,
    pub region_name: String,
    pub status: String,
    pub timezone: String,
    pub zip: String,
}
