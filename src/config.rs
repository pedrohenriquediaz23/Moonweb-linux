use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    num::ParseIntError,
    str::FromStr,
    time::Duration,
};

use log::LevelFilter;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::api::bindings::RtcIceServer;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub data_storage: StorageConfig,
    #[serde(default)]
    pub webrtc: WebRtcConfig,
    #[serde(default)]
    pub web_server: WebServerConfig,
    #[serde(default)]
    pub moonlight: MoonlightConfig,
    #[serde(default)]
    pub log: LogConfig,
}

// -- Log

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    pub level_filter: LevelFilter,
    pub file_path: Option<String>,
    #[serde(default = "default_dev_venator")]
    pub dev_venator: bool,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level_filter: default_level_filter(),
            file_path: None,
            dev_venator: default_dev_venator(),
        }
    }
}

fn default_level_filter() -> LevelFilter {
    LevelFilter::Info
}

fn default_dev_venator() -> bool {
    false
}

// -- Data Storage
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "camelCase")]
pub enum StorageConfig {
    Json {
        path: String,
        session_expiration_check_interval: Duration,
    },
}

impl Default for StorageConfig {
    fn default() -> Self {
        StorageConfig::Json {
            path: "server/data.json".to_string(),
            session_expiration_check_interval: default_session_expiration_check_interval(),
        }
    }
}

fn default_session_expiration_check_interval() -> Duration {
    Duration::from_mins(5)
}

// -- WebRTC Config

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebRtcConfig {
    #[serde(default = "default_ice_servers")]
    pub ice_servers: Vec<RtcIceServer>,
    #[serde(default)]
    pub ice_server_script: Option<String>,
    #[serde(default)]
    pub port_range: Option<PortRange>,
    #[serde(default)]
    pub nat_1to1: Option<WebRtcNat1To1Mapping>,
    #[serde(default = "default_include_loopback_candidates")]
    pub include_loopback_candidates: bool,
}

impl Default for WebRtcConfig {
    fn default() -> Self {
        Self {
            ice_servers: default_ice_servers(),
            ice_server_script: None,
            port_range: None,
            nat_1to1: None,
            include_loopback_candidates: default_include_loopback_candidates(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebRtcNat1To1Mapping {
    pub ips: Vec<String>,
    pub ice_candidate_type: WebRtcNat1To1IceCandidateType,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum WebRtcNat1To1IceCandidateType {
    #[serde(rename = "srflx")]
    Srflx,
    #[serde(rename = "host")]
    Host,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortRange {
    pub min: u16,
    pub max: u16,
}

#[derive(Debug, Error)]
pub enum PortRangeFromStrError {
    #[error("the port range must be of format \"MIN:MAX\"")]
    Split,
    #[error("couldn't parse number: {0}")]
    ParseNumber(#[from] ParseIntError),
}

impl FromStr for PortRange {
    type Err = PortRangeFromStrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (min, max) = s.split_once(":").ok_or(PortRangeFromStrError::Split)?;
        Ok(PortRange {
            min: min.parse().map_err(PortRangeFromStrError::ParseNumber)?,
            max: max.parse().map_err(PortRangeFromStrError::ParseNumber)?,
        })
    }
}

fn default_ice_servers() -> Vec<RtcIceServer> {
    vec![RtcIceServer {
        is_default: true,
        urls: vec![
            // Google
            "stun:stun.l.google.com:19302".to_string(),
            "stun:stun1.l.google.com:3478".to_string(),
        ],
        ..Default::default()
    }]
}
fn default_include_loopback_candidates() -> bool {
    true
}

// -- Web Server Config

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebServerConfig {
    #[serde(default = "default_bind_address")]
    pub bind_address: SocketAddr,
    pub certificate: Option<ConfigSsl>,
    #[serde(default)]
    pub url_path_prefix: String,
    #[serde(default = "default_session_cookie_secure")]
    pub session_cookie_secure: bool,
    #[serde(default = "default_session_cookie_expiration")]
    pub session_cookie_expiration: Duration,
    pub first_login_create_admin: bool,
    pub first_login_assign_global_hosts: bool,
    pub forwarded_header: Option<ForwardedHeaders>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSsl {
    pub private_key_pem: String,
    pub certificate_pem: String,
}

impl Default for WebServerConfig {
    fn default() -> Self {
        Self {
            bind_address: default_bind_address(),
            certificate: None,
            url_path_prefix: "".to_string(),
            session_cookie_secure: default_session_cookie_secure(),
            session_cookie_expiration: default_session_cookie_expiration(),
            first_login_create_admin: true,
            first_login_assign_global_hosts: true,
            forwarded_header: None,
        }
    }
}

fn default_bind_address() -> SocketAddr {
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080))
}
fn default_session_cookie_secure() -> bool {
    false
}
fn default_session_cookie_expiration() -> Duration {
    const DAY_SECONDS: u64 = 24 * 60 * 60;

    Duration::from_secs(DAY_SECONDS)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForwardedHeaders {
    pub username_header: String,
    #[serde(default = "default_forwarded_headers_auto_create_user")]
    pub auto_create_missing_user: bool,
    #[serde(default = "default_forwarded_headers_ignore_case")]
    pub ignore_case: bool,
}

impl Default for ForwardedHeaders {
    fn default() -> Self {
        Self {
            username_header: "X-Forwarded-User".to_string(),
            auto_create_missing_user: default_forwarded_headers_auto_create_user(),
            ignore_case: default_forwarded_headers_ignore_case(),
        }
    }
}

fn default_forwarded_headers_auto_create_user() -> bool {
    true
}

fn default_forwarded_headers_ignore_case() -> bool {
    false
}

// -- Moonlight

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoonlightConfig {
    #[serde(default = "default_moonlight_http_port")]
    pub default_http_port: u16,
    #[serde(default = "default_pair_device_name")]
    pub pair_device_name: String,
    /// If set, the pairing pin is submitted to the Sunshine web api automatically
    /// instead of having to be typed in manually.
    #[serde(default)]
    pub auto_pair: Option<AutoPairConfig>,
    /// Pin api overrides for specific hosts. When the host id matches an entry
    /// here, that entry is used instead of [MoonlightConfig::auto_pair].
    #[serde(default)]
    pub auto_pair_hosts: Vec<AutoPairHostConfig>,
    /// Additional pin apis that receive the pin for every host, alongside
    /// [MoonlightConfig::auto_pair]. Configured through `SUNSHINE_PIN_API_URL_3`
    /// and `SUNSHINE_PIN_API_URL_4`.
    #[serde(default)]
    pub auto_pair_extra: Vec<AutoPairConfig>,
}

impl Default for MoonlightConfig {
    fn default() -> Self {
        Self {
            default_http_port: default_moonlight_http_port(),
            pair_device_name: default_pair_device_name(),
            auto_pair: None,
            auto_pair_hosts: Vec::new(),
            auto_pair_extra: Vec::new(),
        }
    }
}

impl MoonlightConfig {
    /// Every pin api that should receive the pin for a host: the global
    /// [MoonlightConfig::auto_pair] (when set) plus every host specific
    /// [AutoPairHostConfig] matching by id or by name.
    ///
    /// The pin is submitted to all of them because it is not known which Sunshine
    /// instance holds the pending pair session. Matching by name keeps working when
    /// the host id changes (for example after a new version of the host regenerated
    /// its random mac address).
    pub fn auto_pairs_for(&self, host_id: u32, host_name: &str) -> Vec<&AutoPairConfig> {
        let mut configs: Vec<&AutoPairConfig> = Vec::new();

        if let Some(global) = self.auto_pair.as_ref() {
            configs.push(global);
        }

        for extra in &self.auto_pair_extra {
            configs.push(extra);
        }

        for entry in &self.auto_pair_hosts {
            let matches = entry.host_ids.contains(&host_id)
                || entry
                    .host_names
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(host_name));

            if matches {
                configs.push(&entry.config);
            }
        }

        // Skip duplicated api urls so the same pin is not submitted twice.
        let mut seen: Vec<String> = Vec::new();
        configs.retain(|config| {
            let url = config.api_url.trim_end_matches('/').to_string();
            if seen.contains(&url) {
                false
            } else {
                seen.push(url);
                true
            }
        });

        configs
    }
}

/// Automatically releases a Sunshine host by submitting the pairing pin to its web api.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoPairConfig {
    /// Base url of the Sunshine web ui, for example `https://pin.grupofusioncloud.site`.
    /// The pin is posted to `{api_url}/api/pin`.
    pub api_url: String,
    /// Basic auth username of the Sunshine web ui.
    pub username: String,
    /// Basic auth password of the Sunshine web ui.
    pub password: String,
    /// Device name submitted together with the pin. Defaults to [MoonlightConfig::pair_device_name].
    #[serde(default)]
    pub device_name: Option<String>,
}

/// A pin api used only for specific hosts, overriding [MoonlightConfig::auto_pair].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoPairHostConfig {
    /// Host ids this configuration applies to.
    #[serde(default)]
    pub host_ids: Vec<u32>,
    /// Host names this configuration applies to (case insensitive). Preferred over
    /// [AutoPairHostConfig::host_ids] because the name survives a host id change.
    #[serde(default)]
    pub host_names: Vec<String>,
    #[serde(flatten)]
    pub config: AutoPairConfig,
}

fn default_moonlight_http_port() -> u16 {
    47989
}

fn default_pair_device_name() -> String {
    "roth".to_string()
}
