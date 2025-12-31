use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_gpu(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);
        ui.label(
            egui::RichText::new("GPU Information")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        if info.gpus.is_empty() {
            ui.label(egui::RichText::new("No GPUs detected").size(config.font_sizes.body));
        } else {
            for gpu in &info.gpus {
                ui.label(egui::RichText::new(format!("• {}", gpu)).size(config.font_sizes.body));
            }
        }
    });
}

pub fn render_wifi(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);
        ui.label(
            egui::RichText::new("WiFi Status")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );

        if info.wifi_status.detected {
            ui.label(
                egui::RichText::new("⚠️  WiFi Hardware DETECTED")
                    .size(config.font_sizes.body)
                    .color(parse_color(&config.theme.warning_color)),
            );
            ui.add_space(config.spacing.item_spacing);

            for device in &info.wifi_status.devices {
                ui.group(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Interface: {}", device.interface))
                            .size(config.font_sizes.body),
                    );
                    ui.label(
                        egui::RichText::new(format!("Hardware: {}", device.hardware))
                            .size(config.font_sizes.body),
                    );
                    ui.label(
                        egui::RichText::new(format!("Driver: {}", device.driver))
                            .size(config.font_sizes.body),
                    );
                    if !device.mac_address.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("MAC: {}", device.mac_address))
                                .size(config.font_sizes.body),
                        );
                    }
                });
            }
        } else {
            ui.label(
                egui::RichText::new("✓ No WiFi detected")
                    .size(config.font_sizes.body)
                    .color(parse_color(&config.theme.success_color)),
            );
        }

        ui.add_space(config.spacing.item_spacing);
        ui.label(
            egui::RichText::new(format!("⚠️  {}", info.wifi_status.warning))
                .size(config.font_sizes.body)
                .color(parse_color(&config.theme.warning_color)),
        );
    });
}

pub fn render_storage(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.00);
        ui.label(
            egui::RichText::new("Storage Devices")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        if info.storage_devices.is_empty() {
            ui.label(
                egui::RichText::new("No storage devices detected").size(config.font_sizes.body),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_source("storage_devices_scroll_area")
                .max_height(450.0)
                .show(ui, |ui| {
                    for device in &info.storage_devices {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                // Left column: Device Info
                                ui.vertical(|ui| {
                                    ui.set_width(200.0);
                                    ui.label(
                                        egui::RichText::new(format!("Device: {}", device.name))
                                            .size(config.font_sizes.body),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("Model: {}", device.model))
                                            .size(config.font_sizes.body),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("Size: {}", device.size))
                                            .size(config.font_sizes.body),
                                    );
                                });

                                // Right column: Partitions
                                if !device.partitions.is_empty() {
                                    ui.separator();
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("Partitions:")
                                                .size(config.font_sizes.body),
                                        );
                                        for partition in &device.partitions {
                                            ui.label(
                                                egui::RichText::new(format!("  • {}", partition))
                                                    .size(config.font_sizes.small),
                                            );
                                        }
                                    });
                                }
                            });
                        });
                    }
                });
        }
    });
}
