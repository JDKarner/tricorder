use crate::audio::{start_audio_output_test, AudioTestType, AudioTesting};
use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;

pub fn render_audio_output(
    ui: &mut egui::Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.group(|ui| {
        ui.set_max_width(500.0);
        ui.label(
            egui::RichText::new("Audio Output Devices")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );

        if info.audio_output_devices.is_empty() {
            ui.label("No output devices detected");
        } else {
            for device in &info.audio_output_devices {
                ui.horizontal(|ui| {
                    ui.label(format!("🔊 {}", device.name));

                    let is_playing = audio_testing
                        .as_ref()
                        .map(|t| {
                            t.device.card == device.card
                                && t.device.device == device.device
                                && t.test_type == AudioTestType::Output
                        })
                        .unwrap_or(false);

                    if is_playing {
                        if ui.button("⏹ Stop").clicked() {
                            if let Some(ref testing) = audio_testing {
                                *testing.stop_signal.lock().unwrap() = true;
                            }
                            *audio_testing = None;
                        }
                        // Fixed .italics() and added color for feedback
                        ui.label(
                            egui::RichText::new("Playing Test Tone...")
                                .italics()
                                .color(egui::Color32::GREEN),
                        );
                    } else {
                        if ui.button("▶ Play Test Sound").clicked() {
                            start_audio_output_test(device.clone(), audio_testing);
                        }
                    }
                });
            }
        }
    });
}
