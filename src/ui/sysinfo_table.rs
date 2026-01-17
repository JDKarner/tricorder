//! Sectioned table view for System Info tab.
//!
//! Provides a cleaner, more organized view of system information using tables.

use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui::{self, Color32, RichText, Ui};
use egui_extras::{Column, TableBuilder};

/// Render the system info as a sectioned table view
pub fn render_system_info_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let available_height = ui.available_height();

    egui::ScrollArea::vertical()
        .max_height(available_height)
        .show(ui, |ui| {
            // System Overview Section
            render_section_header(ui, "System Overview", config);
            render_system_overview_table(ui, info, config);

            ui.add_space(config.spacing.section_spacing);

            // Hardware Section
            render_section_header(ui, "Hardware", config);
            render_hardware_table(ui, info, config);

            ui.add_space(config.spacing.section_spacing);

            // Memory Modules Section
            if !info.memory_modules.is_empty() {
                render_section_header(ui, "Memory Modules", config);
                render_memory_table(ui, info, config);
                ui.add_space(config.spacing.section_spacing);
            }

            // Storage Section
            if !info.storage_devices.is_empty() {
                render_section_header(ui, "Storage Devices", config);
                render_storage_table(ui, info, config);
                ui.add_space(config.spacing.section_spacing);
            }

            // Network Section
            render_section_header(ui, "Network", config);
            render_network_table(ui, info, config);

            ui.add_space(config.spacing.section_spacing);

            // Firmware Section
            render_section_header(ui, "Firmware", config);
            render_firmware_table(ui, info, config);

            // Warnings Section (if any)
            let has_warnings = info.memory_warning.is_some()
                || !info.firmware.warnings.is_empty()
                || info.wifi_status.detected;

            if has_warnings {
                ui.add_space(config.spacing.section_spacing);
                render_section_header(ui, "⚠ Warnings", config);
                render_warnings_section(ui, info, config);
            }
        });
}

/// Render a section header
fn render_section_header(ui: &mut Ui, title: &str, config: &Config) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(title)
            .size(config.font_sizes.subheading)
            .color(parse_color(&config.theme.heading_color))
            .strong(),
    );
    ui.separator();
}

/// Render the system overview table (OS, CPU basics)
fn render_system_overview_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(150.0))
        .column(Column::remainder())
        .body(|mut body| {
            // OS rows
            table_row(&mut body, row_height, "Operating System", &info.os_name, config);
            table_row(&mut body, row_height, "OS Version", &info.os_version, config);
            table_row(&mut body, row_height, "Kernel", &info.kernel_version, config);
        });
}

/// Render the hardware table (CPU, GPU, Memory capacity)
fn render_hardware_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(150.0))
        .column(Column::remainder())
        .body(|mut body| {
            // CPU
            table_row(&mut body, row_height, "CPU Model", &info.cpu_model, config);
            table_row(&mut body, row_height, "CPU Cores", &info.cpu_cores, config);

            // Memory
            table_row(
                &mut body,
                row_height,
                "Total Memory",
                &format!("{} GB", info.total_memory_gb),
                config,
            );

            // GPUs
            if info.gpus.is_empty() {
                table_row(&mut body, row_height, "GPU", "No GPUs detected", config);
            } else {
                for (i, gpu) in info.gpus.iter().enumerate() {
                    let label = if info.gpus.len() == 1 {
                        "GPU".to_string()
                    } else {
                        format!("GPU {}", i + 1)
                    };
                    table_row(&mut body, row_height, &label, gpu, config);
                }
            }
        });
}

/// Render the memory modules table
fn render_memory_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(120.0)) // Slot
        .column(Column::exact(180.0)) // Part Number
        .column(Column::exact(80.0))  // Size
        .column(Column::exact(100.0)) // Speed
        .column(Column::remainder())  // Warning
        .header(row_height, |mut header| {
            header.col(|ui| {
                ui.strong("Slot");
            });
            header.col(|ui| {
                ui.strong("Part Number");
            });
            header.col(|ui| {
                ui.strong("Size");
            });
            header.col(|ui| {
                ui.strong("Speed");
            });
            header.col(|ui| {
                ui.strong("Status");
            });
        })
        .body(|mut body| {
            for module in &info.memory_modules {
                body.row(row_height, |mut row| {
                    row.col(|ui| {
                        ui.label(&module.slot);
                    });
                    row.col(|ui| {
                        ui.label(&module.part_number);
                    });
                    row.col(|ui| {
                        ui.label(&module.size);
                    });
                    row.col(|ui| {
                        ui.label(&module.speed);
                    });
                    row.col(|ui| {
                        if let Some(warning) = &module.speed_warning {
                            ui.label(
                                RichText::new(format!("⚠ {}", warning))
                                    .color(parse_color(&config.theme.warning_color))
                                    .small(),
                            );
                        } else {
                            ui.label(
                                RichText::new("✓ OK")
                                    .color(parse_color(&config.theme.success_color)),
                            );
                        }
                    });
                });
            }
        });
}

/// Render the storage devices table
fn render_storage_table(ui: &mut Ui, info: &SystemInfo, _config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(80.0))  // Device
        .column(Column::exact(250.0)) // Model
        .column(Column::exact(100.0)) // Size
        .column(Column::remainder())  // Partitions
        .header(row_height, |mut header| {
            header.col(|ui| {
                ui.strong("Device");
            });
            header.col(|ui| {
                ui.strong("Model");
            });
            header.col(|ui| {
                ui.strong("Size");
            });
            header.col(|ui| {
                ui.strong("Partitions");
            });
        })
        .body(|mut body| {
            for device in &info.storage_devices {
                body.row(row_height, |mut row| {
                    row.col(|ui| {
                        ui.label(&device.name);
                    });
                    row.col(|ui| {
                        ui.label(&device.model);
                    });
                    row.col(|ui| {
                        ui.label(&device.size);
                    });
                    row.col(|ui| {
                        if device.partitions.is_empty() {
                            ui.label("-");
                        } else {
                            ui.label(device.partitions.join(", "));
                        }
                    });
                });
            }
        });
}

/// Render the network table (WiFi status)
fn render_network_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(150.0))
        .column(Column::remainder())
        .body(|mut body| {
            if info.wifi_status.detected {
                table_row_colored(
                    &mut body,
                    row_height,
                    "WiFi Status",
                    "⚠ DETECTED",
                    parse_color(&config.theme.warning_color),
                    config,
                );

                for device in &info.wifi_status.devices {
                    table_row(&mut body, row_height, "  Interface", &device.interface, config);
                    table_row(&mut body, row_height, "  Hardware", &device.hardware, config);
                    table_row(&mut body, row_height, "  Driver", &device.driver, config);
                    if !device.mac_address.is_empty() {
                        table_row(&mut body, row_height, "  MAC Address", &device.mac_address, config);
                    }
                }
            } else {
                table_row_colored(
                    &mut body,
                    row_height,
                    "WiFi Status",
                    "✓ Not Detected",
                    parse_color(&config.theme.success_color),
                    config,
                );
            }
        });
}

/// Render the firmware table
fn render_firmware_table(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let row_height = 24.0;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::exact(150.0))
        .column(Column::remainder())
        .body(|mut body| {
            table_row(&mut body, row_height, "Manufacturer", &info.firmware.manufacturer, config);
            table_row(&mut body, row_height, "Product Name", &info.firmware.product_name, config);
            table_row(&mut body, row_height, "Version", &info.firmware.product_version, config);
            table_row(&mut body, row_height, "Thelio IO", &info.firmware.thelio_io_device, config);
        });
}

/// Render warnings section
fn render_warnings_section(ui: &mut Ui, info: &SystemInfo, config: &Config) {
    let warning_color = parse_color(&config.theme.warning_color);

    ui.vertical(|ui| {
        // Memory warning
        if let Some(warning) = &info.memory_warning {
            ui.label(
                RichText::new(format!("• Memory: {}", warning))
                    .color(warning_color),
            );
        }

        // WiFi warning
        if info.wifi_status.detected {
            ui.label(
                RichText::new(format!("• {}", info.wifi_status.warning))
                    .color(warning_color),
            );
        }

        // Firmware warnings
        for warning in &info.firmware.warnings {
            ui.label(
                RichText::new(format!("• Firmware: {}", warning))
                    .color(warning_color),
            );
        }
    });
}

/// Helper to render a simple key-value table row
fn table_row(
    body: &mut egui_extras::TableBody,
    height: f32,
    label: &str,
    value: &str,
    _config: &Config,
) {
    body.row(height, |mut row| {
        row.col(|ui| {
            ui.label(RichText::new(label).strong());
        });
        row.col(|ui| {
            ui.label(value);
        });
    });
}

/// Helper to render a key-value table row with colored value
fn table_row_colored(
    body: &mut egui_extras::TableBody,
    height: f32,
    label: &str,
    value: &str,
    color: Color32,
    _config: &Config,
) {
    body.row(height, |mut row| {
        row.col(|ui| {
            ui.label(RichText::new(label).strong());
        });
        row.col(|ui| {
            ui.label(RichText::new(value).color(color));
        });
    });
}
