mod audio_devices;
mod audio_output_devices;
mod firmware;
mod gpu;
mod memory;
mod storage;
mod types;
mod wifi;

pub use types::*;

use sysinfo::System;

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TemperatureReading {
    pub id: String,
    pub sensor_name: String,
    pub temperature: f32,
    pub critical: Option<f32>,
    pub high: Option<f32>,
}

pub fn gather_system_info() -> SystemInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    // OS Information
    let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
    let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_string());
    let kernel_version = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());

    // CPU Information
    let cpu_model = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let cpu_cores = sys.cpus().len().to_string();

    // Memory Information
    let total_memory_bytes = sys.total_memory();
    let total_memory_gb = format!(
        "{:.2}",
        total_memory_bytes as f64 / 1024.0 / 1024.0 / 1024.0
    );

    // Get detailed memory info using dmidecode
    let dmidecode_output = get_dmidecode_output();
    let (memory_modules, memory_warning) = memory::get_memory_details(&dmidecode_output);

    // GPU Information
    let gpus = gpu::get_gpu_info();

    // WiFi Information
    let wifi_status = wifi::get_wifi_info();

    // Storage Information
    let storage_devices = storage::get_storage_info();

    // Audio Information
    let audio_devices = audio_devices::get_audio_devices();
    let audio_output_devices = audio_output_devices::get_audio_output_devices();

    // Firmware Information
    let firmware = firmware::get_firmware_info(&dmidecode_output);

    SystemInfo {
        os_name,
        os_version,
        kernel_version,
        cpu_model,
        cpu_cores,
        total_memory_gb,
        memory_modules,
        memory_warning,
        gpus,
        wifi_status,
        storage_devices,
        audio_devices,
        audio_output_devices,
        firmware,
    }
}

fn get_dmidecode_output() -> String {
    use std::process::Command;

    if let Ok(output) = Command::new("pkexec").args(&["dmidecode"]).output() {
        if output.status.success() {
            return String::from_utf8_lossy(&output.stdout).to_string();
        }
    } else if let Ok(output) = Command::new("sudo").args(&["-n", "dmidecode"]).output() {
        if output.status.success() {
            return String::from_utf8_lossy(&output.stdout).to_string();
        }
    }
    String::new()
}
