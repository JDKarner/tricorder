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
            if let Some(line) = stdout.lines().find(|l| l.contains("System76 Thelio Io 2")) {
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
    let mut in_system_section = false;
    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed == "System Information" {
            in_system_section = true;
            continue;
        }

        if in_system_section {
            if trimmed.starts_with("Manufacturer:") {
                firmware_info.manufacturer = trimmed
                    .trim_start_matches("Manufacturer:")
                    .trim()
                    .to_string();
            } else if trimmed.starts_with("Product Name:") {
                firmware_info.product_name = trimmed
                    .trim_start_matches("Product Name:")
                    .trim()
                    .to_string();
            } else if trimmed.starts_with("Version:") {
                firmware_info.product_version =
                    trimmed.trim_start_matches("Version:").trim().to_string();
            } else if trimmed.is_empty() {
                break; // Exit after the system section
            }
        }
    }
}
