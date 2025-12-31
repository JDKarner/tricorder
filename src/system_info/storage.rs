use crate::system_info::types::StorageDevice;
use std::process::Command;
use sysinfo::Disks;

pub fn get_storage_info() -> Vec<StorageDevice> {
    let mut devices = Vec::new();

    // Use lsblk for detailed info - get ALL block devices of type 'disk'
    if let Ok(output) = Command::new("lsblk")
        .args(&["-d", "-n", "-o", "NAME,SIZE,MODEL,TYPE"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                // Split by whitespace
                let parts: Vec<&str> = line.split_whitespace().collect();

                // Check if the last element is "disk"
                if let Some(&device_type) = parts.last() {
                    if device_type == "disk" {
                        if parts.len() >= 3 {
                            let device_name = parts[0];

                            // Skip virtual devices (zram, loop, ram)
                            if device_name.starts_with("zram")
                                || device_name.starts_with("loop")
                                || device_name.starts_with("ram")
                            {
                                continue;
                            }

                            let name = format!("/dev/{}", device_name);
                            let size = parts[1].to_string();

                            // Model is everything between size and type
                            let model = if parts.len() > 3 {
                                parts[2..parts.len() - 1].join(" ")
                            } else {
                                "Unknown".to_string()
                            };

                            // Get partitions
                            let partitions = get_partitions(device_name);

                            devices.push(StorageDevice {
                                name,
                                model,
                                size,
                                partitions,
                            });
                        }
                    }
                }
            }
        }
    }

    // Fallback to sysinfo if lsblk fails or returns nothing
    if devices.is_empty() {
        let disks = Disks::new_with_refreshed_list();
        for disk in &disks {
            devices.push(StorageDevice {
                name: disk.name().to_string_lossy().to_string(),
                model: "Unknown".to_string(),
                size: format!(
                    "{:.2} GB",
                    disk.total_space() as f64 / 1024.0 / 1024.0 / 1024.0
                ),
                partitions: Vec::new(),
            });
        }
    }

    devices
}

fn get_partitions(disk_name: &str) -> Vec<String> {
    let mut partitions = Vec::new();

    if let Ok(output) = Command::new("lsblk")
        .args(&[
            "-n",
            "-o",
            "NAME,SIZE,FSTYPE,MOUNTPOINT",
            &format!("/dev/{}", disk_name),
        ])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for (i, line) in stdout.lines().enumerate() {
                if i == 0 {
                    continue; // Skip the disk line itself
                }
                let cleaned = line.trim_start_matches(|c| {
                    c == '├' || c == '─' || c == '└' || c == '│' || c == ' '
                });
                if !cleaned.is_empty() {
                    partitions.push(cleaned.to_string());
                }
            }
        }
    }

    partitions
}
