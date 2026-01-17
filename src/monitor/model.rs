//! Data models for the monitoring tab.

use crate::monitor::{Fan, GpuInfo, CpuStats};
use crate::system_info::TemperatureReading;
use std::collections::BTreeMap;
use std::time::Duration;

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

/// Holds all the state for the monitoring tab.
#[derive(Debug, Clone, Default)]
pub struct MonitorState {
    pub gpus: Vec<GpuInfo>,
    pub fans: Vec<Fan>,
    pub temperatures: Vec<TemperatureReading>,
    pub cpu: CpuStats,
    #[allow(dead_code)]
    pub historical_gpu_util: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_mem: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_temp: BTreeMap<String, MinMaxAvg>,
    pub historical_gpu_power: BTreeMap<String, MinMaxAvg>,
    pub historical_fan_rpm: BTreeMap<String, MinMaxAvg>,
    pub historical_temp: BTreeMap<String, MinMaxAvg>,
    pub historical_cpu_mem: MinMaxAvg,
    pub historical_cpu_power: MinMaxAvg,
    pub historical_cpu_clock: BTreeMap<String, MinMaxAvg>,
    #[allow(dead_code)]
    pub update_interval: Duration,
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
    }

    /// Reset all historical min/max/avg data
    pub fn reset_historical(&mut self) {
        self.historical_gpu_util.clear();
        self.historical_gpu_mem.clear();
        self.historical_gpu_temp.clear();
        self.historical_gpu_power.clear();
        self.historical_fan_rpm.clear();
        self.historical_temp.clear();
        self.historical_cpu_mem = MinMaxAvg::default();
        self.historical_cpu_power = MinMaxAvg::default();
        self.historical_cpu_clock.clear();
    }
}
