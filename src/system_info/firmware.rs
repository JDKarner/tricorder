use crate::system_info::types::FirmwareInfo;
use std::process::Command;

pub fn get_firmware_info(dmidecode_output: &str) -> FirmwareInfo {
    let mut firmware_info = FirmwareInfo {
        manufacturer: String::new(),
        product_name: String::new(),
        product_version: String::new(),
        thelio_io_device: String::new(),
        warnings: Vec::new(),
    };

    if !dmidecode_output.is_empty() {
        parse_system_info(dmidecode_output, &mut firmware_info);
    }

    // Check for Thelio IO device
    if let Ok(output) = Command::new("lsusb").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = stdout.lines().find(|l| l.contains("Thelio IO")) {
                firmware_info.thelio_io_device = line.to_string();
            } else {
                firmware_info
                    .warnings
                    .push("Thelio IO device not found.".to_string());
            }
        }
    }

    if firmware_info.manufacturer != "System76" {
        firmware_info
            .warnings
            .push("This is not a System76 product.".to_string());
    }

    firmware_info
}

fn parse_system_info(output: &str, firmware_info: &mut FirmwareInfo) {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Manufacturer:") {
            let manufacturer = trimmed.trim_start_matches("Manufacturer:").trim();
            if !manufacturer.is_empty() {
                firmware_info.manufacturer = manufacturer.to_string();
            }
        } else if trimmed.starts_with("Product Name:") {
            let product = trimmed.trim_start_matches("Product Name:").trim();
            if !product.is_empty() {
                firmware_info.product_name = product.to_string();
            }
        } else if trimmed.starts_with("Version:") {
            let version = trimmed.trim_start_matches("Version:").trim();
            if !version.is_empty() {
                firmware_info.product_version = version.to_string();
            }
        }
    }
}
