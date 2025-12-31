use crate::system_info::types::MemoryModule;

pub fn get_memory_details(dmidecode_output: &str) -> (Vec<MemoryModule>, Option<String>) {
    let mut modules = Vec::new();
    let mut warning = None;

    if !dmidecode_output.is_empty() {
        modules = parse_dmidecode_output(dmidecode_output);
    } else {
        warning = Some(
            "Unable to get detailed memory information (requires root or dmidecode not found)"
                .to_string(),
        );
    }

    (modules, warning)
}

fn parse_dmidecode_output(output: &str) -> Vec<MemoryModule> {
    let mut modules = Vec::new();
    let mut current_module: Option<MemoryModule> = None;
    let mut in_memory_device = false;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Memory Device") {
            if let Some(module) = current_module.take() {
                if !module.size.contains("No Module") && !module.size.is_empty() {
                    modules.push(module);
                }
            }
            in_memory_device = true;
            current_module = Some(MemoryModule {
                slot: String::new(),
                part_number: String::new(),
                size: String::new(),
                speed: String::new(),
                speed_warning: None,
            });
        }

        if in_memory_device {
            if let Some(ref mut module) = current_module {
                if trimmed.starts_with("Locator:") && !trimmed.starts_with("Bank Locator:") {
                    module.slot = trimmed.trim_start_matches("Locator:").trim().to_string();
                } else if trimmed.starts_with("Part Number:") {
                    module.part_number = trimmed
                        .trim_start_matches("Part Number:")
                        .trim()
                        .to_string();
                } else if trimmed.starts_with("Size:") {
                    module.size = trimmed.trim_start_matches("Size:").trim().to_string();
                } else if trimmed.starts_with("Configured Memory Speed:") {
                    let speed_str = trimmed
                        .trim_start_matches("Configured Memory Speed:")
                        .trim()
                        .to_string();
                    module.speed = speed_str.clone();

                    // Check if speed is below 5600 MT/s
                    if let Some(speed_value) = speed_str.split_whitespace().next() {
                        if let Ok(speed_num) = speed_value.parse::<u32>() {
                            if speed_num < 5600 {
                                module.speed_warning = Some(format!(
                                    "Memory speed ({} MT/s) is below 5600 MT/s",
                                    speed_num
                                ));
                            }
                        }
                    }
                }
            }

            if trimmed.is_empty() {
                in_memory_device = false;
            }
        }
    }

    // Don't forget the last module
    if let Some(module) = current_module {
        if !module.size.contains("No Module") && !module.size.is_empty() {
            modules.push(module);
        }
    }

    modules
}
