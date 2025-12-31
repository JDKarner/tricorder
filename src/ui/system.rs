use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_os(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);
        ui.label(
            egui::RichText::new("Operating System")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.label(egui::RichText::new(format!("OS: {}", info.os_name)).size(config.font_sizes.body));
        ui.label(
            egui::RichText::new(format!("Version: {}", info.os_version))
                .size(config.font_sizes.body),
        );
        ui.label(
            egui::RichText::new(format!("Kernel: {}", info.kernel_version))
                .size(config.font_sizes.body),
        );
    });
}

pub fn render_cpu(ui: &mut egui::Ui, info: &SystemInfo, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(500.0);
        ui.label(
            egui::RichText::new("CPU Information")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.label(
            egui::RichText::new(format!("Model: {}", info.cpu_model)).size(config.font_sizes.body),
        );
        ui.label(
            egui::RichText::new(format!("Cores: {}", info.cpu_cores)).size(config.font_sizes.body),
        );
    });
}
