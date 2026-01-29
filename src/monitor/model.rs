//! Data models for the monitoring tab.

use crate::monitor::{Fan, GpuInfo, CpuStats, DiskStats, PcieDeviceInfo};
use crate::system_info::TemperatureReading;
use chrono::{DateTime, Local};
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, Instant};

/// Polling rate for sensor data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PollingRate {
    /// Fast polling at 100ms (0.1 seconds)
    Fast,
    /// Regular polling at 1000ms (1 second)
    #[default]
    Regular,
}

impl PollingRate {
    /// Get the duration for this polling rate
    pub fn as_duration(&self) -> Duration {
        match self {
            PollingRate::Fast => Duration::from_millis(100),
            PollingRate::Regular => Duration::from_millis(1000),
        }
    }

    /// Get the interval in milliseconds
    #[allow(dead_code)]
    pub fn as_millis(&self) -> u64 {
        match self {
            PollingRate::Fast => 100,
            PollingRate::Regular => 1000,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MinMaxAvg {
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    count: u64,
}

impl MinMaxAvg {
    pub fn new(value: f32) -> Self {
        Self {
            min: value,
            max: value,
            avg: value,
            count: 1,
        }
    }

    pub fn update(&mut self, value: f32) {
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.avg = (self.avg * self.count as f32 + value) / (self.count + 1) as f32;
        self.count += 1;
    }
}

/// A single log entry containing timestamp and metric values
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Timestamp in ISO 8601 format
    pub timestamp: DateTime<Local>,
    /// Map of metric key to value
    pub values: BTreeMap<String, f32>,
}

impl LogEntry {
    pub fn new() -> Self {
        Self {
            timestamp: Local::now(),
            values: BTreeMap::new(),
        }
    }

    /// Format timestamp as ISO 8601
    pub fn timestamp_iso8601(&self) -> String {
        self.timestamp.format("%Y-%m-%dT%H:%M:%S%:z").to_string()
    }
}

impl Default for LogEntry {
    fn default() -> Self {
        Self::new()
    }
}

/// Holds all the state for the monitoring tab.
#[derive(Debug, Clone, Default)]
pub struct MonitorState {
    pub gpus: Vec<GpuInfo>,
    pub fans: Vec<Fan>,
    pub temperatures: Vec<TemperatureReading>,
    pub cpu: CpuStats,
    pub disks: Vec<DiskStats>,
    pub pcie_devices: Vec<PcieDeviceInfo>,
    #[allow(dead_code)]
    pub historical_gpu_util: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_mem: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_temp: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_power: BTreeMap<String, MinMaxAvg>,
    /// Cumulative GPU energy consumption in kWh since app started (per GPU)
    pub gpu_energy_kwh: BTreeMap<String, f32>,
    /// Last time we updated GPU energy calculation (per GPU)
    pub last_gpu_energy_update: BTreeMap<String, Instant>,
    pub historical_fan_rpm: BTreeMap<String, MinMaxAvg>,
    pub historical_temp: BTreeMap<String, MinMaxAvg>,
    pub historical_cpu_mem: MinMaxAvg,
    pub historical_cpu_power: MinMaxAvg,
    /// Cumulative CPU energy consumption in kWh since app started
    pub cpu_energy_kwh: f32,
    /// Last time we updated energy calculation
    #[allow(dead_code)]
    pub last_energy_update: Option<Instant>,
    pub historical_cpu_clock: BTreeMap<String, MinMaxAvg>,
    /// Historical disk read throughput (per device)
    pub historical_disk_read: BTreeMap<String, MinMaxAvg>,
    /// Historical disk write throughput (per device)
    pub historical_disk_write: BTreeMap<String, MinMaxAvg>,
    #[allow(dead_code)]
    pub update_interval: Duration,

    /// Current polling rate setting
    pub polling_rate: PollingRate,

    // Logging state
    /// Whether temperature logging is currently active
    pub logging_active: bool,
    /// Set of row keys that are selected for logging
    pub logged_rows: HashSet<String>,
    /// Collected log entries
    pub log_entries: Vec<LogEntry>,
    /// Index of the last clicked row for shift-select functionality
    pub last_clicked_row_index: Option<usize>,
}

impl MonitorState {
    pub fn new(update_interval_ms: u64) -> Self {
        Self {
            update_interval: Duration::from_millis(update_interval_ms),
            ..Default::default()
        }
    }

    pub fn update_historical_data(&mut self) {
        // CPU
        self.historical_cpu_mem.update(self.cpu.memory_used_gb);
        if let Some(power) = self.cpu.power_usage_w {
            self.historical_cpu_power.update(power);

            // Calculate cumulative energy consumption
            let now = Instant::now();
            if let Some(last_update) = self.last_energy_update {
                let elapsed_hours = now.duration_since(last_update).as_secs_f32() / 3600.0;
                // Energy (kWh) = Power (W) * Time (h) / 1000
                self.cpu_energy_kwh += (power * elapsed_hours) / 1000.0;
            }
            self.last_energy_update = Some(now);
        }

        // Per-core clock speeds
        for core in &self.cpu.cores {
            self.historical_cpu_clock
                .entry(core.name.clone())
                .and_modify(|e| e.update(core.clock_speed_mhz))
                .or_insert(MinMaxAvg::new(core.clock_speed_mhz));
        }

        // GPUs
        for gpu in &self.gpus {
            let name = gpu.name.clone();
            self.historical_gpu_mem
                .entry(name.clone())
                .and_modify(|e| e.update(gpu.memory_used_mb as f32))
                .or_insert(MinMaxAvg::new(gpu.memory_used_mb as f32));
            self.historical_gpu_temp
                .entry(name.clone())
                .and_modify(|e| e.update(gpu.temperature_c))
                .or_insert(MinMaxAvg::new(gpu.temperature_c));
            self.historical_gpu_power
                .entry(name.clone())
                .and_modify(|e| e.update(gpu.power_draw_w))
                .or_insert(MinMaxAvg::new(gpu.power_draw_w));

            // Calculate cumulative GPU energy consumption
            let now = Instant::now();
            if let Some(last_update) = self.last_gpu_energy_update.get(&name) {
                let elapsed_hours = now.duration_since(*last_update).as_secs_f32() / 3600.0;
                // Energy (kWh) = Power (W) * Time (h) / 1000
                *self.gpu_energy_kwh.entry(name.clone()).or_insert(0.0) +=
                    (gpu.power_draw_w * elapsed_hours) / 1000.0;
            } else {
                self.gpu_energy_kwh.entry(name.clone()).or_insert(0.0);
            }
            self.last_gpu_energy_update.insert(name, now);
        }

        // Fans
        for fan in &self.fans {
            if let Some(rpm) = fan.rpm {
                // Use fan.id as the unique key since label may be shared (e.g., chip name)
                self.historical_fan_rpm
                    .entry(fan.id.clone())
                    .and_modify(|e| e.update(rpm as f32))
                    .or_insert(MinMaxAvg::new(rpm as f32));
            }
        }

        // Temperatures
        for temp in &self.temperatures {
            let name = temp.sensor_name.clone();
            self.historical_temp
                .entry(name)
                .and_modify(|e| e.update(temp.temperature))
                .or_insert(MinMaxAvg::new(temp.temperature));
        }

        // Disks
        for disk in &self.disks {
            let name = disk.name.clone();
            self.historical_disk_read
                .entry(name.clone())
                .and_modify(|e| e.update(disk.read_throughput_mb_s))
                .or_insert(MinMaxAvg::new(disk.read_throughput_mb_s));
            self.historical_disk_write
                .entry(name)
                .and_modify(|e| e.update(disk.write_throughput_mb_s))
                .or_insert(MinMaxAvg::new(disk.write_throughput_mb_s));
        }

        // If logging is active, record a log entry
        if self.logging_active && !self.logged_rows.is_empty() {
            self.record_log_entry();
        }
    }

    /// Record a log entry with current values for selected rows
    fn record_log_entry(&mut self) {
        let mut entry = LogEntry::new();

        // Temperature readings
        for temp in &self.temperatures {
            let key = format!("{}|Temperature", temp.sensor_name);
            if self.logged_rows.contains(&key) {
                entry.values.insert(key, temp.temperature);
            }
        }

        // CPU Memory
        let cpu_mem_key = "CPU|Memory".to_string();
        if self.logged_rows.contains(&cpu_mem_key) {
            entry.values.insert(cpu_mem_key, self.cpu.memory_used_gb);
        }

        // CPU Power
        let cpu_power_key = "CPU|Power".to_string();
        if self.logged_rows.contains(&cpu_power_key) {
            if let Some(power) = self.cpu.power_usage_w {
                entry.values.insert(cpu_power_key, power);
            }
        }

        // CPU Clock (per-core)
        for core in &self.cpu.cores {
            let key = format!("{}|Clock", core.name);
            if self.logged_rows.contains(&key) {
                entry.values.insert(key, core.clock_speed_mhz);
            }
        }

        // GPU metrics
        for gpu in &self.gpus {
            let mem_key = format!("{}|Memory", gpu.name);
            if self.logged_rows.contains(&mem_key) {
                entry.values.insert(mem_key, gpu.memory_used_mb as f32);
            }

            let temp_key = format!("{}|Temperature", gpu.name);
            if self.logged_rows.contains(&temp_key) {
                entry.values.insert(temp_key, gpu.temperature_c);
            }

            let power_key = format!("{}|Power", gpu.name);
            if self.logged_rows.contains(&power_key) {
                entry.values.insert(power_key, gpu.power_draw_w);
            }
        }

        // Fan RPM
        for (i, fan) in self.fans.iter().enumerate() {
            let key = format!("Fan {:02}|RPM", i + 1);
            if self.logged_rows.contains(&key) {
                if let Some(rpm) = fan.rpm {
                    entry.values.insert(key, rpm as f32);
                }
            }
        }

        // Disk I/O throughput
        for disk in &self.disks {
            let read_key = format!("{}|Read", disk.name);
            if self.logged_rows.contains(&read_key) {
                entry.values.insert(read_key, disk.read_throughput_mb_s);
            }

            let write_key = format!("{}|Write", disk.name);
            if self.logged_rows.contains(&write_key) {
                entry.values.insert(write_key, disk.write_throughput_mb_s);
            }
        }

        // Only add entry if we have values
        if !entry.values.is_empty() {
            self.log_entries.push(entry);
        }
    }

    /// Start logging - clears previous log entries
    pub fn start_logging(&mut self) {
        self.log_entries.clear();
        self.logging_active = true;
    }

    /// Stop logging
    pub fn stop_logging(&mut self) {
        self.logging_active = false;
    }

    /// Toggle a row's inclusion in logging
    pub fn toggle_logged_row(&mut self, key: &str) {
        if self.logged_rows.contains(key) {
            self.logged_rows.remove(key);
        } else {
            self.logged_rows.insert(key.to_string());
        }
    }

    /// Check if a row is selected for logging
    pub fn is_row_logged(&self, key: &str) -> bool {
        self.logged_rows.contains(key)
    }

    /// Handle row click with shift-select support
    /// Returns true if the row state was toggled
    pub fn handle_row_click(&mut self, row_index: usize, row_key: &str, all_row_keys: &[String], shift_held: bool) {
        if shift_held {
            if let Some(last_index) = self.last_clicked_row_index {
                // Determine the range
                let start = last_index.min(row_index);
                let end = last_index.max(row_index);

                // Determine the target state based on the clicked row's current state
                // If the clicked row is not logged, we'll select all in range
                // If the clicked row is logged, we'll deselect all in range
                let target_state = !self.logged_rows.contains(row_key);

                // Apply to all rows in range
                for idx in start..=end {
                    if idx < all_row_keys.len() {
                        let key = &all_row_keys[idx];
                        if target_state {
                            self.logged_rows.insert(key.clone());
                        } else {
                            self.logged_rows.remove(key);
                        }
                    }
                }
            } else {
                // No previous click, just toggle this one
                self.toggle_logged_row(row_key);
            }
        } else {
            // Regular click - just toggle
            self.toggle_logged_row(row_key);
        }

        // Update last clicked index
        self.last_clicked_row_index = Some(row_index);
    }

    /// Build a list of all row keys in display order
    pub fn build_row_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();

        // Temperature rows
        for temp in &self.temperatures {
            keys.push(format!("{}|Temperature", temp.sensor_name));
        }

        // CPU Memory
        keys.push("CPU|Memory".to_string());

        // CPU Power
        keys.push("CPU|Power".to_string());

        // CPU Energy consumption (kWh)
        keys.push("CPU|Energy".to_string());

        // CPU Clock (per-core)
        for core in &self.cpu.cores {
            keys.push(format!("{}|Clock", core.name));
        }

        // GPU metrics
        for gpu in &self.gpus {
            keys.push(format!("{}|Memory", gpu.name));
            keys.push(format!("{}|Temperature", gpu.name));
            keys.push(format!("{}|Power", gpu.name));
            keys.push(format!("{}|Energy", gpu.name));
        }

        // Disk I/O
        for disk in &self.disks {
            keys.push(format!("{}|Read", disk.name));
            keys.push(format!("{}|Write", disk.name));
        }

        // Fan RPM
        for (i, _fan) in self.fans.iter().enumerate() {
            keys.push(format!("Fan {:02}|RPM", i + 1));
        }

        keys
    }

    /// Export log entries to CSV format
    pub fn export_csv(&self) -> String {
        if self.log_entries.is_empty() {
            return String::new();
        }

        // Collect all unique column names from all entries
        let mut columns: Vec<String> = self.log_entries
            .iter()
            .flat_map(|e| e.values.keys().cloned())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        columns.sort();

        let mut csv = String::new();

        // Header row
        csv.push_str("Timestamp");
        for col in &columns {
            csv.push(',');
            // Escape column name if it contains special characters
            csv.push_str(&escape_csv_field(col));
        }
        csv.push('\n');

        // Data rows
        for entry in &self.log_entries {
            csv.push_str(&entry.timestamp_iso8601());
            for col in &columns {
                csv.push(',');
                if let Some(value) = entry.values.get(col) {
                    csv.push_str(&format!("{:.2}", value));
                }
            }
            csv.push('\n');
        }

        csv
    }

    /// Reset all historical min/max/avg data
    pub fn reset_historical(&mut self) {
        self.historical_gpu_util.clear();
        self.historical_gpu_mem.clear();
        self.historical_gpu_temp.clear();
        self.historical_gpu_power.clear();
        self.gpu_energy_kwh.clear();
        self.last_gpu_energy_update.clear();
        self.historical_fan_rpm.clear();
        self.historical_temp.clear();
        self.historical_cpu_mem = MinMaxAvg::default();
        self.historical_cpu_power = MinMaxAvg::default();
        self.cpu_energy_kwh = 0.0;
        self.last_energy_update = None;
        self.historical_cpu_clock.clear();
        self.historical_disk_read.clear();
        self.historical_disk_write.clear();
    }
}

/// Escape a field for CSV format
fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}
