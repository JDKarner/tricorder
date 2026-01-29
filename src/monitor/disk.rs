//! Disk I/O monitoring for read/write throughput.
//!
//! Monitors disk devices and their read/write throughput in MB/s.

use log::debug;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Information about a single disk device's I/O stats
#[derive(Debug, Clone, Default)]
pub struct DiskStats {
    /// Device name (e.g., "nvme0n1", "sda")
    pub name: String,
    /// Current read throughput in MB/s
    pub read_throughput_mb_s: f32,
    /// Current write throughput in MB/s
    pub write_throughput_mb_s: f32,
}

/// Previous reading for calculating throughput
struct DiskReading {
    /// Sectors read (from /sys/block/*/stat)
    sectors_read: u64,
    /// Sectors written (from /sys/block/*/stat)
    sectors_written: u64,
    /// When this reading was taken
    timestamp: Instant,
}

/// Monitors disk I/O throughput
pub struct DiskMonitor {
    pub stats: Arc<Mutex<Vec<DiskStats>>>,
    /// Previous readings for each device (for calculating throughput)
    last_readings: HashMap<String, DiskReading>,
    /// Sector size in bytes (typically 512)
    sector_size: u64,
}

impl DiskMonitor {
    /// Create a new disk monitor
    pub fn new(stats: Arc<Mutex<Vec<DiskStats>>>) -> Self {
        let devices = Self::discover_block_devices();
        debug!("Discovered {} block devices for I/O monitoring", devices.len());

        Self {
            stats,
            last_readings: HashMap::new(),
            sector_size: 512, // Standard sector size
        }
    }

    /// Discover block devices from /sys/block/
    fn discover_block_devices() -> Vec<String> {
        let mut devices = Vec::new();
        let block_path = Path::new("/sys/block");

        if !block_path.exists() {
            return devices;
        }

        let entries = match fs::read_dir(block_path) {
            Ok(e) => e,
            Err(_) => return devices,
        };

        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();

            // Filter to only include real block devices (nvme*, sd*, vd*, hd*)
            // Skip loop devices, ram devices, etc.
            if name.starts_with("nvme")
                || name.starts_with("sd")
                || name.starts_with("vd")
                || name.starts_with("hd")
            {
                // Skip partitions (e.g., nvme0n1p1, sda1)
                // NVMe drives: nvme0n1 is the device, nvme0n1p1 is a partition
                // SATA/SAS drives: sda is the device, sda1 is a partition
                let is_partition = if name.starts_with("nvme") {
                    // For NVMe, check if it contains 'p' followed by a digit after 'n1'
                    name.contains("p") && name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false)
                        && name.matches('p').count() > 0
                        && name.rfind('p').map(|i| name[i+1..].chars().all(|c| c.is_ascii_digit())).unwrap_or(false)
                } else {
                    // For sd/vd/hd, check if it ends with a digit
                    name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false)
                };

                if !is_partition {
                    devices.push(name);
                }
            }
        }

        devices.sort();
        devices
    }

    /// Update disk I/O statistics
    pub fn update(&mut self) {
        let devices = Self::discover_block_devices();
        let mut stats = Vec::new();
        let now = Instant::now();

        for device in devices {
            if let Some((sectors_read, sectors_written)) = self.read_device_stats(&device) {
                let mut read_throughput = 0.0;
                let mut write_throughput = 0.0;

                if let Some(last) = self.last_readings.get(&device) {
                    let elapsed = now.duration_since(last.timestamp).as_secs_f32();

                    if elapsed > 0.0 {
                        // Calculate sectors difference
                        let read_diff = sectors_read.saturating_sub(last.sectors_read);
                        let write_diff = sectors_written.saturating_sub(last.sectors_written);

                        // Convert to MB/s: (sectors * sector_size) / elapsed / 1_000_000
                        read_throughput =
                            (read_diff as f32 * self.sector_size as f32) / elapsed / 1_000_000.0;
                        write_throughput =
                            (write_diff as f32 * self.sector_size as f32) / elapsed / 1_000_000.0;

                    }
                }

                // Update last reading
                self.last_readings.insert(
                    device.clone(),
                    DiskReading {
                        sectors_read,
                        sectors_written,
                        timestamp: now,
                    },
                );

                stats.push(DiskStats {
                    name: device,
                    read_throughput_mb_s: read_throughput,
                    write_throughput_mb_s: write_throughput,
                });
            }
        }

        if let Ok(mut disk_stats) = self.stats.lock() {
            *disk_stats = stats;
        }
    }

    /// Read device statistics from /sys/block/<device>/stat
    /// Returns (sectors_read, sectors_written)
    fn read_device_stats(&self, device: &str) -> Option<(u64, u64)> {
        let stat_path = format!("/sys/block/{}/stat", device);
        let content = fs::read_to_string(&stat_path).ok()?;

        // The stat file format (from Documentation/block/stat.rst):
        // Field 1: reads completed successfully
        // Field 2: reads merged
        // Field 3: sectors read
        // Field 4: time spent reading (ms)
        // Field 5: writes completed successfully
        // Field 6: writes merged
        // Field 7: sectors written
        // ... more fields

        let fields: Vec<&str> = content.split_whitespace().collect();

        if fields.len() >= 7 {
            let sectors_read = fields[2].parse::<u64>().ok()?;
            let sectors_written = fields[6].parse::<u64>().ok()?;
            Some((sectors_read, sectors_written))
        } else {
            None
        }
    }

    /// Get current disk statistics
    pub fn get_stats(&self) -> Vec<DiskStats> {
        if let Ok(stats) = self.stats.lock() {
            stats.clone()
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_discover_filters_partitions() {
        // This test verifies the partition filtering logic
        let test_cases = vec![
            ("nvme0n1", false),    // NVMe device - not a partition
            ("nvme0n1p1", true),   // NVMe partition
            ("nvme0n1p2", true),   // NVMe partition
            ("sda", false),        // SATA device - not a partition
            ("sda1", true),        // SATA partition
            ("sda2", true),        // SATA partition
            ("vda", false),        // Virtual device - not a partition
            ("vda1", true),        // Virtual partition
        ];

        for (name, expected_is_partition) in test_cases {
            let is_partition = if name.starts_with("nvme") {
                name.contains("p")
                    && name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false)
                    && name.rfind('p').map(|i| name[i + 1..].chars().all(|c| c.is_ascii_digit())).unwrap_or(false)
            } else {
                name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false)
            };

            assert_eq!(
                is_partition, expected_is_partition,
                "Device '{}' partition detection failed",
                name
            );
        }
    }
}
