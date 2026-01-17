//! WiFi network configuration for predefined network connections.

use serde::Deserialize;

/// Configuration for a predefined WiFi network
#[derive(Debug, Clone, Deserialize)]
pub struct WifiNetworkConfig {
    /// Network SSID (name)
    pub ssid: String,
    /// Network password (WPA/WPA2)
    #[serde(default)]
    pub password: String,
    /// Whether this is a hidden network
    #[serde(default)]
    pub hidden: bool,
}

/// WiFi configuration section
#[derive(Debug, Clone, Deserialize, Default)]
pub struct WifiConfig {
    /// List of predefined networks
    #[serde(default)]
    pub networks: Vec<WifiNetworkConfig>,
}
