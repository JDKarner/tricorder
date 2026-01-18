//! PCIe device link monitoring
//!
//! Monitors PCIe devices and their link status (current vs max link width/speed)
//! by reading from /sys/bus/pci/devices/

use log::{debug, warn};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Information about a single PCIe device's link status
#[derive(Debug, Clone)]
pub struct PcieDeviceInfo {
    /// PCI address (e.g., "0000:01:00.0")
    #[allow(dead_code)]
    pub address: String,
    /// Human-readable label (e.g., "NVIDIA GeForce RTX 4090" or "/dev/nvme0")
    pub label: String,
    /// Device class (e.g., "GPU", "NVMe", "Network")
    pub device_class: String,
    /// Current link width (e.g., 16 for x16)
    pub current_link_width: Option<u8>,
    /// Maximum link width (e.g., 16 for x16)
    pub max_link_width: Option<u8>,
    /// Current link speed (e.g., "16.0 GT/s")
    pub current_link_speed: Option<String>,
    /// Maximum link speed (e.g., "16.0 GT/s")
    pub max_link_speed: Option<String>,
}

impl PcieDeviceInfo {
    /// Check if the device is running at degraded link width
    pub fn is_width_degraded(&self) -> bool {
        match (self.current_link_width, self.max_link_width) {
            (Some(current), Some(max)) => current < max,
            _ => false,
        }
    }

    /// Check if the device is running at degraded link speed
    pub fn is_speed_degraded(&self) -> bool {
        match (&self.current_link_speed, &self.max_link_speed) {
            (Some(current), Some(max)) => {
                // Parse GT/s values for comparison
                let current_val = parse_link_speed(current);
                let max_val = parse_link_speed(max);
                match (current_val, max_val) {
                    (Some(c), Some(m)) => c < m,
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Get a formatted string showing link status
    #[allow(dead_code)]
    pub fn link_status_string(&self) -> String {
        let width = match (self.current_link_width, self.max_link_width) {
            (Some(c), Some(m)) => format!("x{}/x{}", c, m),
            (Some(c), None) => format!("x{}", c),
            _ => "N/A".to_string(),
        };

        let speed = match (&self.current_link_speed, &self.max_link_speed) {
            (Some(c), Some(m)) => format!("{}/{}", c, m),
            (Some(c), None) => c.clone(),
            _ => "N/A".to_string(),
        };

        format!("{} @ {}", width, speed)
    }
}

/// Parse link speed string to extract GT/s value
fn parse_link_speed(speed: &str) -> Option<f32> {
    // Format is typically "16.0 GT/s" or "8 GT/s"
    speed
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f32>().ok())
}

/// Monitors PCIe device link status
pub struct PcieMonitor {
    /// Cache of GPU PCI addresses to names
    gpu_address_map: HashMap<String, String>,
    /// Cache of NVMe PCI addresses to device names
    nvme_address_map: HashMap<String, String>,
}

impl PcieMonitor {
    /// Create a new PCIe monitor
    pub fn new() -> Self {
        let mut monitor = Self {
            gpu_address_map: HashMap::new(),
            nvme_address_map: HashMap::new(),
        };
        monitor.build_device_maps();
        monitor
    }

    /// Build maps of PCI addresses to device names
    fn build_device_maps(&mut self) {
        self.build_gpu_map();
        self.build_nvme_map();
    }

    /// Build GPU address map using lspci
    fn build_gpu_map(&mut self) {
        // First try nvidia-smi for NVIDIA GPUs
        if let Ok(output) = std::process::Command::new("nvidia-smi")
            .args(["--query-gpu=pci.bus_id,name", "--format=csv,noheader"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                    if parts.len() >= 2 {
                        // nvidia-smi returns format like "00000000:12:00.0"
                        // Normalize to sysfs format "0000:12:00.0"
                        let address = normalize_pci_address(parts[0]);
                        let name = parts[1].to_string();
                        self.gpu_address_map.insert(address, name);
                    }
                }
            }
        }

        // Use lspci for all GPUs (including AMD/Intel)
        if let Ok(output) = std::process::Command::new("lspci")
            .args(["-D", "-nn"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.contains("VGA compatible controller")
                        || line.contains("3D controller")
                        || line.contains("Display controller")
                    {
                        // Format: "0000:01:00.0 VGA compatible controller: NVIDIA Corporation..."
                        if let Some(address) = line.split_whitespace().next() {
                            let address = address.to_lowercase();
                            // Don't overwrite nvidia-smi names (they're cleaner)
                            if !self.gpu_address_map.contains_key(&address) {
                                if let Some(name) = line.split(": ").nth(1) {
                                    // Remove the [vendor:device] suffix
                                    let name = name.split('[').next().unwrap_or(name).trim();
                                    self.gpu_address_map.insert(address, name.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }

        debug!("GPU address map: {:?}", self.gpu_address_map);
    }

    /// Build NVMe address map by reading /sys/class/nvme
    fn build_nvme_map(&mut self) {
        let nvme_class_path = Path::new("/sys/class/nvme");
        if !nvme_class_path.exists() {
            return;
        }

        if let Ok(entries) = fs::read_dir(nvme_class_path) {
            for entry in entries.flatten() {
                let nvme_name = entry.file_name().to_string_lossy().to_string();
                // Read the PCI address from the device symlink
                let device_path = entry.path().join("device");
                if let Ok(link) = fs::read_link(&device_path) {
                    // Link target is like "../../../0000:01:00.0"
                    if let Some(address) = link.file_name() {
                        let address = address.to_string_lossy().to_lowercase();
                        self.nvme_address_map
                            .insert(address, format!("/dev/{}", nvme_name));
                    }
                }
            }
        }

        debug!("NVMe address map: {:?}", self.nvme_address_map);
    }

    /// Get all PCIe devices with link information
    pub fn get_devices(&self) -> Vec<PcieDeviceInfo> {
        let mut devices = Vec::new();

        // Scan all GPU addresses
        for (address, name) in &self.gpu_address_map {
            if let Some(info) = self.read_device_info(address, name, "GPU") {
                devices.push(info);
            }
        }

        // Scan all NVMe addresses
        for (address, name) in &self.nvme_address_map {
            if let Some(info) = self.read_device_info(address, name, "NVMe") {
                devices.push(info);
            }
        }

        // Sort by device class then by label
        devices.sort_by(|a, b| {
            a.device_class
                .cmp(&b.device_class)
                .then(a.label.cmp(&b.label))
        });

        devices
    }

    /// Read link information for a specific PCI device
    fn read_device_info(
        &self,
        address: &str,
        label: &str,
        device_class: &str,
    ) -> Option<PcieDeviceInfo> {
        let device_path = Path::new("/sys/bus/pci/devices").join(address);

        if !device_path.exists() {
            warn!("PCI device path does not exist: {:?}", device_path);
            return None;
        }

        let current_link_width = read_link_width(&device_path.join("current_link_width"));
        let max_link_width = read_link_width(&device_path.join("max_link_width"));
        let current_link_speed = read_link_speed(&device_path.join("current_link_speed"));
        let max_link_speed = read_link_speed(&device_path.join("max_link_speed"));

        Some(PcieDeviceInfo {
            address: address.to_string(),
            label: label.to_string(),
            device_class: device_class.to_string(),
            current_link_width,
            max_link_width,
            current_link_speed,
            max_link_speed,
        })
    }

    /// Refresh the device maps (useful if devices are hot-plugged)
    #[allow(dead_code)]
    pub fn refresh(&mut self) {
        self.gpu_address_map.clear();
        self.nvme_address_map.clear();
        self.build_device_maps();
    }
}

impl Default for PcieMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Read link width from sysfs file
fn read_link_width(path: &Path) -> Option<u8> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
}

/// Read link speed from sysfs file
fn read_link_speed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// Normalize PCI address to standard sysfs format (0000:XX:XX.X)
fn normalize_pci_address(address: &str) -> String {
    let addr = address.to_lowercase();
    // Handle nvidia-smi format "00000000:12:00.0" -> "0000:12:00.0"
    if addr.starts_with("00000000:") {
        format!("0000:{}", &addr[9..])
    } else if !addr.starts_with("0000:") && addr.contains(':') {
        // Handle format without domain like "12:00.0" -> "0000:12:00.0"
        format!("0000:{}", addr)
    } else {
        addr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_pci_address() {
        // nvidia-smi format
        assert_eq!(normalize_pci_address("00000000:12:00.0"), "0000:12:00.0");
        // Already normalized
        assert_eq!(normalize_pci_address("0000:12:00.0"), "0000:12:00.0");
        // Short format without domain
        assert_eq!(normalize_pci_address("12:00.0"), "0000:12:00.0");
        // Uppercase should be lowercased
        assert_eq!(normalize_pci_address("0000:1A:00.0"), "0000:1a:00.0");
    }

    #[test]
    fn test_parse_link_speed() {
        assert_eq!(parse_link_speed("16.0 GT/s"), Some(16.0));
        assert_eq!(parse_link_speed("8 GT/s"), Some(8.0));
        assert_eq!(parse_link_speed("2.5 GT/s"), Some(2.5));
        assert_eq!(parse_link_speed("invalid"), None);
    }

    #[test]
    fn test_is_width_degraded() {
        let device = PcieDeviceInfo {
            address: "0000:01:00.0".to_string(),
            label: "Test GPU".to_string(),
            device_class: "GPU".to_string(),
            current_link_width: Some(8),
            max_link_width: Some(16),
            current_link_speed: None,
            max_link_speed: None,
        };
        assert!(device.is_width_degraded());

        let device2 = PcieDeviceInfo {
            current_link_width: Some(16),
            max_link_width: Some(16),
            ..device.clone()
        };
        assert!(!device2.is_width_degraded());
    }

    #[test]
    fn test_is_speed_degraded() {
        let device = PcieDeviceInfo {
            address: "0000:01:00.0".to_string(),
            label: "Test GPU".to_string(),
            device_class: "GPU".to_string(),
            current_link_width: None,
            max_link_width: None,
            current_link_speed: Some("8.0 GT/s".to_string()),
            max_link_speed: Some("16.0 GT/s".to_string()),
        };
        assert!(device.is_speed_degraded());

        let device2 = PcieDeviceInfo {
            current_link_speed: Some("16.0 GT/s".to_string()),
            max_link_speed: Some("16.0 GT/s".to_string()),
            ..device.clone()
        };
        assert!(!device2.is_speed_degraded());
    }

    #[test]
    fn test_link_status_string() {
        let device = PcieDeviceInfo {
            address: "0000:01:00.0".to_string(),
            label: "Test GPU".to_string(),
            device_class: "GPU".to_string(),
            current_link_width: Some(16),
            max_link_width: Some(16),
            current_link_speed: Some("16.0 GT/s".to_string()),
            max_link_speed: Some("16.0 GT/s".to_string()),
        };
        assert_eq!(device.link_status_string(), "x16/x16 @ 16.0 GT/s/16.0 GT/s");
    }
}
