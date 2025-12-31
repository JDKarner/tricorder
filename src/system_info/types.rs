use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub cpu_model: String,
    pub cpu_cores: String,
    pub total_memory_gb: String,
    pub memory_modules: Vec<MemoryModule>,
    pub memory_warning: Option<String>,
    pub gpus: Vec<String>,
    pub wifi_status: WifiStatus,
    pub storage_devices: Vec<StorageDevice>,
    pub audio_devices: Vec<AudioDevice>,
    pub audio_output_devices: Vec<AudioDevice>,
    pub firmware: FirmwareInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareInfo {
    pub manufacturer: String,
    pub product_name: String,
    pub product_version: String,
    pub thelio_io_device: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryModule {
    pub slot: String,
    pub part_number: String,
    pub size: String,
    pub speed: String,
    pub speed_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WifiStatus {
    pub detected: bool,
    pub devices: Vec<WifiDevice>,
    pub warning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WifiDevice {
    pub interface: String,
    pub hardware: String,
    pub driver: String,
    pub mac_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDevice {
    pub name: String,
    pub model: String,
    pub size: String,
    pub partitions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevice {
    pub card: u32,
    pub device: u32,
    pub name: String,
}

impl Default for SystemInfo {
    fn default() -> Self {
        Self {
            os_name: String::from("Gathering..."),
            os_version: String::from("..."),
            kernel_version: String::from("..."),
            cpu_model: String::from("Gathering..."),
            cpu_cores: String::from("..."),
            total_memory_gb: String::from("..."),
            memory_modules: Vec::new(),
            memory_warning: None,
            gpus: Vec::new(),
            wifi_status: WifiStatus {
                detected: false,
                devices: Vec::new(),
                warning: String::from("Scanning..."),
            },
            storage_devices: Vec::new(),
            audio_devices: Vec::new(),
            audio_output_devices: Vec::new(),
            firmware: FirmwareInfo {
                manufacturer: String::from("Gathering..."),
                product_name: String::from("..."),
                product_version: String::from("..."),
                thelio_io_device: String::from("Scanning..."),
                warnings: Vec::new(),
            },
        }
    }
}
