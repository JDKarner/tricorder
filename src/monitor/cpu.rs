//! CPU monitoring for power, memory, and clock speed.

use log::{debug, warn};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{CpuRefreshKind, RefreshKind, System};

/// Per-core CPU information
#[derive(Debug, Clone, Default)]
pub struct CpuCoreStats {
    /// Core identifier (e.g., "cpu0", "cpu1")
    pub name: String,
    /// Current clock speed in MHz
    pub clock_speed_mhz: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CpuStats {
    pub memory_used_gb: f32,
    pub memory_total_gb: f32,
    pub power_usage_w: Option<f32>,
    /// Per-core clock speeds
    pub cores: Vec<CpuCoreStats>,
}

/// Stores a RAPL energy reading with its timestamp
struct RaplReading {
    /// Total energy in microjoules across all packages
    energy_uj: u64,
    /// When this reading was taken
    timestamp: Instant,
}

/// Information about a RAPL package domain
struct RaplPackage {
    /// Path to the energy_uj file
    energy_path: PathBuf,
    /// Maximum energy value before wraparound (from max_energy_range_uj)
    max_energy: u64,
}

pub struct CpuMonitor {
    stats: Arc<Mutex<CpuStats>>,
    sys: System,
    /// Hwmon power sensor paths (fallback for systems without RAPL access)
    power_sensors: Vec<PathBuf>,
    /// RAPL package domains for direct energy reading
    rapl_packages: Vec<RaplPackage>,
    /// Previous RAPL reading for power calculation
    last_rapl_reading: Option<RaplReading>,
}

impl CpuMonitor {
    pub fn new(stats: Arc<Mutex<CpuStats>>) -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_memory(sysinfo::MemoryRefreshKind::everything())
                .with_cpu(CpuRefreshKind::everything()),
        );
        sys.refresh_memory();
        sys.refresh_cpu_all();

        // First try to discover hwmon power sensors
        let power_sensors = Self::discover_power_sensors();
        debug!("Discovered {} CPU power sensors from hwmon", power_sensors.len());

        // Also discover RAPL packages for direct energy reading
        let rapl_packages = Self::discover_rapl_packages();
        debug!("Discovered {} RAPL packages", rapl_packages.len());

        // Take an initial RAPL reading if available
        let last_rapl_reading = if !rapl_packages.is_empty() {
            Self::read_rapl_energy(&rapl_packages).map(|energy_uj| RaplReading {
                energy_uj,
                timestamp: Instant::now(),
            })
        } else {
            None
        };

        Self {
            stats,
            sys,
            power_sensors,
            rapl_packages,
            last_rapl_reading,
        }
    }

    pub fn update(&mut self) {
        self.sys.refresh_memory();
        self.sys.refresh_cpu_all();

        let memory_used_gb = self.sys.used_memory() as f32 / 1_000_000_000.0;
        let memory_total_gb = self.sys.total_memory() as f32 / 1_000_000_000.0;

        // Read per-core CPU clock speeds
        let cores: Vec<CpuCoreStats> = self
            .sys
            .cpus()
            .iter()
            .enumerate()
            .map(|(i, cpu)| CpuCoreStats {
                name: format!("CPU{}", i),
                clock_speed_mhz: cpu.frequency() as f32,
            })
            .collect();

        let mut power_usage_w = None;

        // Try hwmon power sensors first (these give instantaneous power readings)
        if !self.power_sensors.is_empty() {
            let mut power_total = 0.0;
            let mut sensors_read = 0;
            for sensor_path in &self.power_sensors {
                if let Some(power) = read_power_file(sensor_path) {
                    power_total += power;
                    sensors_read += 1;
                }
            }
            if sensors_read > 0 {
                power_usage_w = Some(power_total);
            }
        }

        // Fall back to RAPL energy-based power calculation
        if power_usage_w.is_none() && !self.rapl_packages.is_empty() {
            if let Some(current_energy) = Self::read_rapl_energy(&self.rapl_packages) {
                let now = Instant::now();

                if let Some(ref last) = self.last_rapl_reading {
                    let time_delta = now.duration_since(last.timestamp);

                    if !time_delta.is_zero() {
                        // Handle potential wraparound in energy counter
                        let energy_delta = if current_energy >= last.energy_uj {
                            current_energy - last.energy_uj
                        } else {
                            // Counter wrapped around - estimate using max_energy_range
                            let max_energy: u64 = self.rapl_packages
                                .iter()
                                .map(|p| p.max_energy)
                                .sum();
                            max_energy.saturating_sub(last.energy_uj) + current_energy
                        };

                        // Convert microjoules to watts: P = E / t
                        // energy_delta is in μJ, time is in seconds
                        // P (W) = E (μJ) / t (s) / 1_000_000
                        let power_uw = energy_delta as f64 / time_delta.as_secs_f64();
                        power_usage_w = Some((power_uw / 1_000_000.0) as f32);
                    }
                }

                // Update last reading
                self.last_rapl_reading = Some(RaplReading {
                    energy_uj: current_energy,
                    timestamp: now,
                });
            }
        }

        if let Ok(mut stats) = self.stats.lock() {
            stats.memory_used_gb = memory_used_gb;
            stats.memory_total_gb = memory_total_gb;
            stats.power_usage_w = power_usage_w;
            stats.cores = cores;
        }
    }

    /// Discover RAPL package domains from /sys/class/powercap/
    fn discover_rapl_packages() -> Vec<RaplPackage> {
        let mut packages = Vec::new();
        let powercap_path = Path::new("/sys/class/powercap");

        if !powercap_path.exists() {
            return packages;
        }

        let entries = match fs::read_dir(powercap_path) {
            Ok(e) => e,
            Err(e) => {
                warn!("Failed to read powercap directory: {}", e);
                return packages;
            }
        };

        for entry in entries.flatten() {
            let dir_name = entry.file_name().to_string_lossy().to_string();

            // Look for intel-rapl:N or intel-rapl-mmio:N (top-level packages only)
            // Skip subdomains like intel-rapl:0:0
            if (dir_name.starts_with("intel-rapl:") || dir_name.starts_with("intel-rapl-mmio:"))
                && dir_name.matches(':').count() == 1
            {
                let package_path = entry.path();
                let energy_path = package_path.join("energy_uj");
                let max_energy_path = package_path.join("max_energy_range_uj");

                // Check if we can read the energy file
                if energy_path.exists() {
                    // Try to read max_energy_range_uj, default to u64::MAX if not available
                    let max_energy = fs::read_to_string(&max_energy_path)
                        .ok()
                        .and_then(|s| s.trim().parse().ok())
                        .unwrap_or(u64::MAX);

                    // Verify we can actually read the energy value
                    if fs::read_to_string(&energy_path).is_ok() {
                        debug!("Found RAPL package: {} (max_energy: {})", dir_name, max_energy);
                        packages.push(RaplPackage {
                            energy_path,
                            max_energy,
                        });
                    }
                }
            }
        }

        packages
    }

    /// Read the total energy consumption from all RAPL packages
    fn read_rapl_energy(packages: &[RaplPackage]) -> Option<u64> {
        let mut total_energy = 0u64;
        let mut any_read = false;

        for package in packages {
            if let Ok(content) = fs::read_to_string(&package.energy_path) {
                if let Ok(energy) = content.trim().parse::<u64>() {
                    total_energy = total_energy.saturating_add(energy);
                    any_read = true;
                }
            }
        }

        if any_read {
            Some(total_energy)
        } else {
            None
        }
    }

    /// Discover hwmon power sensors for CPU
    fn discover_power_sensors() -> Vec<PathBuf> {
        let mut sensors = Vec::new();
        let hwmon_path = Path::new("/sys/class/hwmon");

        if !hwmon_path.exists() {
            return sensors;
        }

        let entries = match fs::read_dir(hwmon_path) {
            Ok(e) => e,
            Err(e) => {
                warn!("Failed to read hwmon directory: {}", e);
                return sensors;
            }
        };

        for entry in entries.flatten() {
            let hwmon_dir = entry.path();
            let name_path = hwmon_dir.join("name");

            if let Ok(name) = fs::read_to_string(&name_path) {
                let name = name.trim();
                // Look for CPU-related power sensors
                // - coretemp: Intel CPU temperature (sometimes has power)
                // - k10temp: AMD CPU temperature
                // - zenpower: AMD Zen CPU power/temperature
                // - amdgpu: AMD GPU (might show CPU power on APUs)
                if name == "coretemp"
                    || name == "k10temp"
                    || name.starts_with("zenpower")
                {
                    if let Ok(dir_entries) = fs::read_dir(&hwmon_dir) {
                        for file_entry in dir_entries.flatten() {
                            let file_name = file_entry.file_name().to_string_lossy().to_string();
                            // Power sensors are named powerN_input (value in microwatts)
                            if file_name.starts_with("power") && file_name.ends_with("_input") {
                                sensors.push(file_entry.path());
                            }
                        }
                    }
                }
            }
        }

        sensors
    }

    pub fn get_stats(&self) -> CpuStats {
        if let Ok(stats) = self.stats.lock() {
            stats.clone()
        } else {
            CpuStats::default()
        }
    }
}

/// Read power value from an hwmon power_input file
/// The value is in microwatts, converted to watts
fn read_power_file(path: &Path) -> Option<f32> {
    let content = fs::read_to_string(path).ok()?;
    let microwatts: f32 = content.trim().parse().ok()?;
    Some(microwatts / 1_000_000.0)
}
