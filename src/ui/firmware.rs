use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_firmware(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);

        ui.label(
            egui::RichText::new("Firmware")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );

        ui.label(
            egui::RichText::new(format!("Manufacturer: {}", info.firmware.manufacturer))
                .size(config.font_sizes.body),
        );

        ui.label(
            egui::RichText::new(format!("Product: {}", info.firmware.product_name))
                .size(config.font_sizes.body),
        );

        ui.label(
            egui::RichText::new(format!("Version: {}", info.firmware.product_version))
                .size(config.font_sizes.body),
        );

        ui.add_space(config.spacing.item_spacing);

        ui.label(
            egui::RichText::new(format!("Thelio IO: {}", info.firmware.thelio_io_device))
                .size(config.font_sizes.body),
        );

        if !info.firmware.warnings.is_empty() {
            ui.add_space(config.spacing.item_spacing);
            for warning in &info.firmware.warnings {
                ui.label(
                    egui::RichText::new(format!("⚠️  {}", warning))
                        .size(config.font_sizes.body)
                        .color(parse_color(&config.theme.warning_color)),
                );
            }
        }
    });
}
