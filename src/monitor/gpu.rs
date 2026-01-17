//! NVIDIA GPU monitoring using nvidia-smi
//!
//! Monitors GPU model, memory usage, temperature, and power consumption.

use log::{debug, warn};
use std::process::Command;
use std::sync::{Arc, Mutex};

/// Information about a single NVIDIA GPU
#[derive(Debug, Clone)]
pub struct GpuInfo {
    #[allow(dead_code)]
    pub index: usize,
    pub name: String,
    pub memory_used_mb: u32,
    #[allow(dead_code)]
    pub memory_total_mb: u32,
    pub temperature_c: f32,
    pub power_draw_w: f32,
}

impl GpuInfo {
    /// Calculate memory usage percentage
    #[allow(dead_code)]
    pub fn memory_usage_percent(&self) -> f32 {
        if self.memory_total_mb == 0 {
            0.0
        } else {
            (self.memory_used_mb as f32 / self.memory_total_mb as f32) * 100.0
        }
    }
}

/// Monitors NVIDIA GPUs using nvidia-smi
pub struct GpuMonitor {
    pub gpus: Arc<Mutex<Vec<GpuInfo>>>,
    nvidia_smi_available: bool,
}

impl GpuMonitor {
    /// Create a new GPU monitor
    pub fn new(gpus: Arc<Mutex<Vec<GpuInfo>>>) -> Self {
        let nvidia_smi_available = Self::check_nvidia_smi();

        if nvidia_smi_available {
            debug!("nvidia-smi found, GPU monitoring enabled");
        } else {
            debug!("nvidia-smi not found, GPU monitoring disabled");
        }

        Self {
            gpus,
            nvidia_smi_available,
        }
    }

    /// Check if nvidia-smi is available
    fn check_nvidia_smi() -> bool {
        Command::new("nvidia-smi")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Check if NVIDIA GPUs are available
    #[allow(dead_code)]
    pub fn is_available(&self) -> bool {
        self.nvidia_smi_available
    }

    /// Update GPU information
    pub fn update(&self) {
        if !self.nvidia_smi_available {
            return;
        }

        match self.query_gpus() {
            Ok(gpu_list) => {
                if let Ok(mut gpus) = self.gpus.lock() {
                    *gpus = gpu_list;
                }
            }
            Err(e) => {
                warn!("Failed to query GPU information: {}", e);
            }
        }
    }

    /// Query GPU information from nvidia-smi
    fn query_gpus(&self) -> Result<Vec<GpuInfo>, String> {
        let output = Command::new("nvidia-smi")
            .arg("--query-gpu=index,name,memory.used,memory.total,temperature.gpu,power.draw")
            .arg("--format=csv,noheader,nounits")
            .output()
            .map_err(|e| format!("Failed to execute nvidia-smi: {}", e))?;

        if !output.status.success() {
            return Err("nvidia-smi command failed".to_string());
        }

        let output_str = String::from_utf8_lossy(&output.stdout);
        let mut gpus = Vec::new();

        for line in output_str.lines() {
            if line.trim().is_empty() {
                continue;
            }

            match self.parse_gpu_line(line) {
                Ok(gpu_info) => gpus.push(gpu_info),
                Err(e) => {
                    warn!("Failed to parse GPU line '{}': {}", line, e);
                }
            }
        }

        Ok(gpus)
    }

    /// Parse a single line of nvidia-smi output
    fn parse_gpu_line(&self, line: &str) -> Result<GpuInfo, String> {
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();

        if parts.len() < 6 {
            return Err(format!("Expected 6 fields, got {}", parts.len()));
        }

        let index = parts[0]
            .parse::<usize>()
            .map_err(|e| format!("Invalid index: {}", e))?;

        let name = parts[1].to_string();

        let memory_used_mb = parts[2]
            .parse::<u32>()
            .map_err(|e| format!("Invalid memory used: {}", e))?;

        let memory_total_mb = parts[3]
            .parse::<u32>()
            .map_err(|e| format!("Invalid memory total: {}", e))?;

        let temperature_c = parts[4]
            .parse::<f32>()
            .map_err(|e| format!("Invalid temperature: {}", e))?;

        let power_draw_w = parts[5]
            .parse::<f32>()
            .map_err(|e| format!("Invalid power draw: {}", e))?;

        Ok(GpuInfo {
            index,
            name,
            memory_used_mb,
            memory_total_mb,
            temperature_c,
            power_draw_w,
        })
    }

    /// Get the number of GPUs detected
    #[allow(dead_code)]
    pub fn gpu_count(&self) -> usize {
        if let Ok(gpus) = self.gpus.lock() {
            gpus.len()
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_gpu_line() {
        let gpus = Arc::new(Mutex::new(Vec::new()));
        let monitor = GpuMonitor::new(gpus);

        let line = "0, NVIDIA GeForce RTX 3080, 2048, 10240, 65, 250.5";
        let result = monitor.parse_gpu_line(line);

        assert!(result.is_ok());
        let gpu = result.unwrap();
        assert_eq!(gpu.index, 0);
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 3080");
        assert_eq!(gpu.memory_used_mb, 2048);
        assert_eq!(gpu.memory_total_mb, 10240);
        assert_eq!(gpu.temperature_c, 65.0);
        assert_eq!(gpu.power_draw_w, 250.5);
    }

    #[test]
    fn test_memory_usage_percent() {
        let gpu = GpuInfo {
            index: 0,
            name: "Test GPU".to_string(),
            memory_used_mb: 2048,
            memory_total_mb: 10240,
            temperature_c: 65.0,
            power_draw_w: 250.0,
        };

        let percent = gpu.memory_usage_percent();
        assert!((percent - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_memory_usage_percent_zero_total() {
        let gpu = GpuInfo {
            index: 0,
            name: "Test GPU".to_string(),
            memory_used_mb: 2048,
            memory_total_mb: 0,
            temperature_c: 65.0,
            power_draw_w: 250.0,
        };

        let percent = gpu.memory_usage_percent();
        assert_eq!(percent, 0.0);
    }
}
