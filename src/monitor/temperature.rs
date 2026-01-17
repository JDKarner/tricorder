//! Temperature monitoring via sysfs and hwmon
//!
//! This module reads temperature sensors from:
//! - /sys/class/thermal/thermal_zone*/
//! - /sys/class/hwmon/hwmon*/

use crate::system_info::TemperatureReading;
use log::{debug, trace, warn};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Temperature monitor that reads from Linux sysfs
pub struct TemperatureMonitor {
    /// Shared temperature readings
    readings: Arc<Mutex<Vec<TemperatureReading>>>,
    /// Discovered sensor paths
    sensors: Vec<SensorInfo>,
}

/// Information about a temperature sensor
#[derive(Debug, Clone)]
struct SensorInfo {
    /// Human-readable name
    name: String,
    /// Path to temperature file (in millidegrees Celsius)
    temp_path: PathBuf,
    /// Path to critical temperature file (optional)
    crit_path: Option<PathBuf>,
    /// Path to high temperature file (optional)
    high_path: Option<PathBuf>,
    /// Sensor type
    #[allow(dead_code)]
    sensor_type: SensorType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SensorType {
    ThermalZone,
    Hwmon,
}

impl TemperatureMonitor {
    /// Create a new temperature monitor
    pub fn new(readings: Arc<Mutex<Vec<TemperatureReading>>>) -> Self {
        let mut monitor = Self {
            readings,
            sensors: Vec::new(),
        };
        monitor.discover_sensors();
        monitor
    }

    /// Discover all available temperature sensors
    fn discover_sensors(&mut self) {
        self.sensors.clear();

        // Discover thermal zones
        self.discover_thermal_zones();

        // Discover hwmon sensors
        self.discover_hwmon_sensors();

        debug!("Discovered {} temperature sensors", self.sensors.len());
        for sensor in &self.sensors {
            debug!("  - {}: {:?}", sensor.name, sensor.temp_path);
        }
    }

    /// Discover thermal zone sensors in /sys/class/thermal/
    fn discover_thermal_zones(&mut self) {
        let thermal_path = Path::new("/sys/class/thermal");
        if !thermal_path.exists() {
            return;
        }

        let entries = match fs::read_dir(thermal_path) {
            Ok(e) => e,
            Err(e) => {
                warn!("Failed to read thermal directory: {}", e);
                return;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if !name.starts_with("thermal_zone") {
                continue;
            }

            let temp_path = path.join("temp");
            if !temp_path.exists() {
                continue;
            }

            // Try to get a descriptive name
            let type_path = path.join("type");
            let sensor_name = if type_path.exists() {
                fs::read_to_string(&type_path)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|_| name.clone())
            } else {
                name.clone()
            };

            // Look for trip points for critical/high temps
            let crit_path = find_trip_point(&path, "critical");
            let high_path =
                find_trip_point(&path, "hot").or_else(|| find_trip_point(&path, "high"));

            self.sensors.push(SensorInfo {
                name: sensor_name,
                temp_path,
                crit_path,
                high_path,
                sensor_type: SensorType::ThermalZone,
            });
        }
    }

    /// Discover hwmon sensors in /sys/class/hwmon/
    fn discover_hwmon_sensors(&mut self) {
        let hwmon_path = Path::new("/sys/class/hwmon");
        if !hwmon_path.exists() {
            return;
        }

        let entries = match fs::read_dir(hwmon_path) {
            Ok(e) => e,
            Err(e) => {
                warn!("Failed to read hwmon directory: {}", e);
                return;
            }
        };

        for entry in entries.flatten() {
            let hwmon_dir = entry.path();

            // Get device name
            let device_name = get_hwmon_name(&hwmon_dir);

            // Look for temp*_input files
            if let Ok(dir_entries) = fs::read_dir(&hwmon_dir) {
                for file_entry in dir_entries.flatten() {
                    let file_name = file_entry.file_name().to_string_lossy().to_string();

                    if file_name.starts_with("temp") && file_name.ends_with("_input") {
                        let temp_path = file_entry.path();

                        // Extract the sensor number (e.g., "temp1_input" -> "1")
                        let prefix = file_name
                            .trim_start_matches("temp")
                            .trim_end_matches("_input");

                        // Try to get a label for this specific sensor
                        let label_path = hwmon_dir.join(format!("temp{}_label", prefix));
                        let sensor_label = if label_path.exists() {
                            fs::read_to_string(&label_path)
                                .map(|s| s.trim().to_string())
                                .ok()
                        } else {
                            None
                        };

                        // Build sensor name
                        let sensor_name = match (&device_name, &sensor_label) {
                            (Some(dev), Some(label)) => format!("{} - {}", dev, label),
                            (Some(dev), None) => format!("{} temp{}", dev, prefix),
                            (None, Some(label)) => label.clone(),
                            (None, None) => format!("hwmon temp{}", prefix),
                        };

                        // Look for critical and high temperature files
                        let crit_path = hwmon_dir.join(format!("temp{}_crit", prefix));
                        let max_path = hwmon_dir.join(format!("temp{}_max", prefix));

                        self.sensors.push(SensorInfo {
                            name: sensor_name,
                            temp_path,
                            crit_path: if crit_path.exists() {
                                Some(crit_path)
                            } else {
                                None
                            },
                            high_path: if max_path.exists() {
                                Some(max_path)
                            } else {
                                None
                            },
                            sensor_type: SensorType::Hwmon,
                        });
                    }
                }
            }
        }
    }

    /// Update temperature readings from all sensors
    pub fn update(&mut self) {
        let mut new_readings = Vec::with_capacity(self.sensors.len());

        for sensor in &self.sensors {
            if let Some(reading) = self.read_sensor(sensor) {
                new_readings.push(reading);
            }
        }

        // Sort by name for consistent display
        new_readings.sort_by(|a, b| a.sensor_name.cmp(&b.sensor_name));

        if let Ok(mut readings) = self.readings.lock() {
            *readings = new_readings;
        }
    }

    /// Read a single sensor
    fn read_sensor(&self, sensor: &SensorInfo) -> Option<TemperatureReading> {
        let temp = read_temp_file(&sensor.temp_path)?;
        let critical = sensor.crit_path.as_ref().and_then(|p| read_temp_file(p));
        let high = sensor.high_path.as_ref().and_then(|p| read_temp_file(p));

        trace!(
            "Read {}: {:.1}°C (crit: {:?}, high: {:?})",
            sensor.name,
            temp,
            critical,
            high
        );

        Some(TemperatureReading {
            id: sensor.temp_path.to_string_lossy().into_owned(),
            sensor_name: sensor.name.clone(),
            temperature: temp,
            critical,
            high,
        })
    }

    /// Get current temperature readings
    pub fn get_readings(&self) -> Vec<TemperatureReading> {
        if let Ok(readings) = self.readings.lock() {
            readings.clone()
        } else {
            Vec::new()
        }
    }

    /// Get the hottest current temperature
    #[allow(dead_code)]
    pub fn max_temperature(&self) -> Option<f32> {
        if let Ok(readings) = self.readings.lock() {
            readings
                .iter()
                .map(|r| r.temperature)
                .fold(None, |max, t| Some(max.map_or(t, |m: f32| m.max(t))))
        } else {
            None
        }
    }

    /// Check if any sensor is at or above critical temperature
    #[allow(dead_code)]
    pub fn any_critical(&self) -> bool {
        if let Ok(readings) = self.readings.lock() {
            readings
                .iter()
                .any(|r| r.critical.map_or(false, |crit| r.temperature >= crit))
        } else {
            false
        }
    }

    /// Check if any sensor is at or above high temperature
    #[allow(dead_code)]
    pub fn any_high(&self) -> bool {
        if let Ok(readings) = self.readings.lock() {
            readings
                .iter()
                .any(|r| r.high.map_or(false, |high| r.temperature >= high))
        } else {
            false
        }
    }

    /// Re-scan for sensors (useful if hardware changes)
    #[allow(dead_code)]
    pub fn rescan(&mut self) {
        self.discover_sensors();
        self.update();
    }

    /// Get number of discovered sensors
    #[allow(dead_code)]
    pub fn sensor_count(&self) -> usize {
        self.sensors.len()
    }
}

/// Read a temperature file and convert from millidegrees to degrees Celsius
fn read_temp_file(path: &Path) -> Option<f32> {
    let content = fs::read_to_string(path).ok()?;
    let millidegrees: i64 = content.trim().parse().ok()?;
    Some(millidegrees as f32 / 1000.0)
}

/// Get the name of an hwmon device
fn get_hwmon_name(hwmon_dir: &Path) -> Option<String> {
    // Try 'name' file first
    let name_path = hwmon_dir.join("name");
    if name_path.exists() {
        if let Ok(name) = fs::read_to_string(&name_path) {
            let name = name.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }

    // Try reading from device symlink
    let device_path = hwmon_dir.join("device");
    if device_path.is_symlink() {
        if let Ok(target) = fs::read_link(&device_path) {
            if let Some(name) = target.file_name() {
                return Some(name.to_string_lossy().to_string());
            }
        }
    }

    None
}

/// Find a trip point file with a specific type
fn find_trip_point(thermal_zone: &Path, trip_type: &str) -> Option<PathBuf> {
    // Look for trip_point_*_type files
    if let Ok(entries) = fs::read_dir(thermal_zone) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("trip_point_") && name.ends_with("_type") {
                let type_path = entry.path();
                if let Ok(content) = fs::read_to_string(&type_path) {
                    if content.trim() == trip_type {
                        // Found matching trip type, get the temperature file
                        let temp_file = name.replace("_type", "_temp");
                        let temp_path = thermal_zone.join(temp_file);
                        if temp_path.exists() {
                            return Some(temp_path);
                        }
                    }
                }
            }
        }
    }
    None
}
