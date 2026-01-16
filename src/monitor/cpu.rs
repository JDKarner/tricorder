//! CPU monitoring for power and memory usage.

use log::{debug, warn};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::System;

#[cfg(feature = "rapl")]
use rapl_energy::Rapl;

#[derive(Debug, Clone, Default)]
pub struct CpuStats {
    pub memory_used_gb: f32,
    pub memory_total_gb: f32,
    pub power_usage_w: Option<f32>,
}

pub struct CpuMonitor {
    stats: Arc<Mutex<CpuStats>>,
    sys: System,
    power_sensors: Vec<PathBuf>,
    #[cfg(feature = "rapl")]
    last_rapl_reading: Option<(u64, Instant)>,
}
/*
impl CpuMonitor {
    pub fn new(stats: Arc<Mutex<CpuStats>>) -> Self {
        let mut sys = System::new_all();
        sys.refresh_memory();
        let power_sensors = Self::discover_power_sensors();
        debug!("Discovered {} CPU power sensors", power_sensors.len());

        #[cfg(feature = "rapl")]
        let mut last_rapl_reading = None;

         #[cfg(feature = "rapl")]
        if power_sensors.is_empty() {
            if let Some(r) = Rapl::now(false) {
                debug!("Initialized RAPL for CPU power monitoring");
                let total_energy = r.packages.iter().map(|p| p.total_energy).sum();
                last_rapl_reading = Some((total_energy, Instant::now()));
            } else {
                warn!("Failed to initialize RAPL");
            }
        }
    }

    pub fn update(&mut self) {
        self.sys.refresh_memory();
        let memory_used_gb = self.sys.used_memory() as f32 / 1_000_000_000.0;
        let memory_total_gb = self.sys.total_memory() as f32 / 1_000_000_000.0;

        let mut power_usage_w = None;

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
        } else {
            #[cfg(feature = "rapl")]
            if let Some(new_rapl) = Rapl::now(false) {
                if let Some((last_energy, last_time)) = self.last_rapl_reading {
                    let now = Instant::now();
                    let current_energy = new_rapl.packages.iter().map(|p| p.total_energy).sum();
                    let energy_delta_uj = current_energy.saturating_sub(last_energy);
                    let time_delta = now.duration_since(last_time);

                    if !time_delta.is_zero() {
                        let power_uw = energy_delta_uj as f64 / time_delta.as_secs_f64();
                        power_usage_w = Some((power_uw / 1_000_000.0) as f32);
                    }
                }
                let current_energy = new_rapl.packages.iter().map(|p| p.total_energy).sum();
                self.last_rapl_reading = Some((current_energy, Instant::now()));
            }
        }

        if let Ok(mut stats) = self.stats.lock() {
            stats.memory_used_gb = memory_used_gb;
            stats.memory_total_gb = memory_total_gb;
            stats.power_usage_w = power_usage_w;
        }
    }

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
                // Look for CPU power sensors
                if name.trim() == "coretemp"
                    || name.trim() == "k10temp"
                    || name.trim().starts_with("zenpower")
                {
                    if let Ok(dir_entries) = fs::read_dir(&hwmon_dir) {
                        for file_entry in dir_entries.flatten() {
                            let file_name = file_entry.file_name().to_string_lossy().to_string();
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

fn read_power_file(path: &Path) -> Option<f32> {
    let content = fs::read_to_string(path).ok()?;
    // Power is in microwatts, convert to watts
    let microwatts: f32 = content.trim().parse().ok()?;
    Some(microwatts / 1_000_000.0)
}
*/
