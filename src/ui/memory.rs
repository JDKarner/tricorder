use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_memory(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);
        ui.label(
            egui::RichText::new("Memory Information")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.label(
            egui::RichText::new(format!("Total Capacity: {} GB", info.total_memory_gb))
                .size(config.font_sizes.body),
        );

        if !info.memory_modules.is_empty() {
            ui.add_space(config.spacing.item_spacing);
            ui.label(egui::RichText::new("Memory Modules:").size(config.font_sizes.body));
            egui::ScrollArea::vertical()
                .id_source("memory_modules_scroll_area")
                .max_height(300.0)
                .show(ui, |ui| {
                    for module in &info.memory_modules {
                        ui.group(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Slot: {}", module.slot))
                                    .size(config.font_sizes.body),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Part Number: {}",
                                    module.part_number
                                ))
                                .size(config.font_sizes.body),
                            );
                            ui.label(
                                egui::RichText::new(format!("Size: {}", module.size))
                                    .size(config.font_sizes.body),
                            );
                            ui.label(
                                egui::RichText::new(format!("Speed: {}", module.speed))
                                    .size(config.font_sizes.body),
                            );
                            if let Some(warning) = &module.speed_warning {
                                ui.label(
                                    egui::RichText::new(format!("⚠️  {}", warning))
                                        .size(config.font_sizes.body)
                                        .color(parse_color(&config.theme.warning_color)),
                                );
                            }
                        });
                    }
                });
        }

        if let Some(warning) = &info.memory_warning {
            ui.add_space(config.spacing.item_spacing);
            ui.label(
                egui::RichText::new(format!("⚠️  {}", warning))
                    .size(config.font_sizes.body)
                    .color(parse_color(&config.theme.warning_color)),
            );
        }
    });
}
