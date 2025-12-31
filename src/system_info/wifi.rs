use crate::system_info::types::{WifiDevice, WifiStatus};
use std::process::Command;

pub fn get_wifi_info() -> WifiStatus {
    let mut devices = Vec::new();
    let mut detected = false;

    // Method 1: Check using iw dev (most reliable for active interfaces)
    if let Ok(output) = Command::new("iw").args(&["dev"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let interfaces: Vec<&str> = stdout
                .lines()
                .filter(|line| line.trim().starts_with("Interface"))
                .map(|line| line.trim().trim_start_matches("Interface").trim())
                .collect();

            for interface in interfaces {
                detected = true;
                let mut device = WifiDevice {
                    interface: interface.to_string(),
                    hardware: String::new(),
                    driver: String::new(),
                    mac_address: String::new(),
                };

                // Get device info
                if let Ok(info_output) = Command::new("iw")
                    .args(&["dev", interface, "info"])
                    .output()
                {
                    if info_output.status.success() {
                        let info_stdout = String::from_utf8_lossy(&info_output.stdout);
                        for line in info_stdout.lines() {
                            if line.trim().starts_with("addr") {
                                device.mac_address =
                                    line.split_whitespace().nth(1).unwrap_or("").to_string();
                            }
                        }
                    }
                }

                // Get driver and hardware info from sysfs and lspci
                let sysfs_path = format!("/sys/class/net/{}/device/driver", interface);
                if let Ok(output) = Command::new("readlink").args(&["-f", &sysfs_path]).output() {
                    if output.status.success() {
                        let path = String::from_utf8_lossy(&output.stdout);
                        if let Some(driver_name) = path.trim().split('/').last() {
                            device.driver = driver_name.to_string();
                        }
                    }
                }

                // Get PCI device info
                let device_path = format!("/sys/class/net/{}/device", interface);
                if let Ok(output) = Command::new("readlink")
                    .args(&["-f", &device_path])
                    .output()
                {
                    if output.status.success() {
                        let path = String::from_utf8_lossy(&output.stdout);
                        if let Some(pci_addr) = path.trim().split('/').last() {
                            if let Ok(lspci_output) =
                                Command::new("lspci").args(&["-s", pci_addr]).output()
                            {
                                if lspci_output.status.success() {
                                    let lspci_stdout =
                                        String::from_utf8_lossy(&lspci_output.stdout);
                                    if let Some(hw_info) = lspci_stdout.split(": ").nth(1) {
                                        device.hardware = hw_info.trim().to_string();
                                    }
                                }
                            }
                        }
                    }
                }

                devices.push(device);
            }
        }
    }

    // Method 2: Check using lspci for wireless hardware (even if no interface active)
    if !detected {
        if let Ok(output) = Command::new("lspci").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    let lower = line.to_lowercase();
                    if (lower.contains("network controller") && lower.contains("wireless"))
                        || (lower.contains("wireless") && lower.contains("network"))
                    {
                        detected = true;
                        if let Some(hw_info) = line.split(": ").nth(1) {
                            devices.push(WifiDevice {
                                interface: "Not active".to_string(),
                                hardware: hw_info.trim().to_string(),
                                driver: "Unknown".to_string(),
                                mac_address: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Method 3: Check for wireless network devices in /sys/class/net
    if !detected {
        if let Ok(output) = Command::new("sh")
            .args(&["-c", "ls /sys/class/net/"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for interface in stdout.lines() {
                    let wireless_path = format!("/sys/class/net/{}/wireless", interface);
                    if let Ok(metadata) = std::fs::metadata(&wireless_path) {
                        if metadata.is_dir() {
                            detected = true;
                            devices.push(WifiDevice {
                                interface: interface.to_string(),
                                hardware: "Wireless device".to_string(),
                                driver: "Unknown".to_string(),
                                mac_address: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }

    let warning = if detected {
        "VERIFICATION REQUIRED: WiFi hardware detected on this system. Confirm with order if WiFi should be present.".to_string()
    } else {
        "VERIFICATION REQUIRED: No WiFi hardware found. Confirm with order if WiFi should be absent.".to_string()
    };

    WifiStatus {
        detected,
        devices,
        warning,
    }
}
