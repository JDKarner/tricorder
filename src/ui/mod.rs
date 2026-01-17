mod audio;
mod audio_output;
mod firmware;
mod hardware;
mod logs;
mod memory;
mod monitor;
mod system;
mod utilities;

pub use logs::{render_logs_tab, LogsState};
pub use monitor::render_monitor_tab;
pub use utilities::{render_pixel_test_overlay, render_utilities_tab, PixelTestState};


use crate::audio::AudioTesting;
use crate::config::Config;
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_system_info(
    ui: &mut egui::Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    // Two-column layout for top section
    ui.columns(2, |columns| {
        // Left column: OS
        system::render_os(&mut columns[0], info, config);

        // Right column: CPU
        system::render_cpu(&mut columns[1], info, config);
    });

    ui.add_space(config.spacing.section_spacing);

    // Two-column layout for main content
    ui.columns(2, |columns| {
        // Left column: Memory, Firmware, Audio (Input & Output)
        columns[0].vertical(|ui| {
            ui.set_min_width(500.0);
            memory::render_memory(ui, info, config);
            ui.add_space(config.spacing.section_spacing);
            firmware::render_firmware(ui, info, config);

            ui.add_space(config.spacing.section_spacing);

            // --- Audio Sections ---
            // Existing Input Devices
            audio::render_audio_devices(ui, info, audio_testing, config);

            ui.add_space(config.spacing.item_spacing);
        });

        // Right column: GPU, WiFi, Storage
        columns[1].vertical(|ui| {
            hardware::render_gpu(ui, info, config);
            ui.add_space(config.spacing.item_spacing);
            hardware::render_wifi(ui, info, config);
            ui.add_space(config.spacing.item_spacing);
            hardware::render_storage(ui, info, config);
            // NEW: Output Devices
            audio_output::render_audio_output(ui, info, audio_testing, config);
        });
    });
}
