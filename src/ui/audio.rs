use crate::audio::{start_audio_test, AudioTestType, AudioTesting};
use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui;
use std::sync::Arc;

pub fn render_audio_devices(
    ui: &mut egui::Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.group(|ui| {
        ui.set_max_width(500.0);
        ui.label(
            egui::RichText::new("Audio Input Devices")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        if info.audio_devices.is_empty() {
            ui.label(
                egui::RichText::new("No audio input devices detected").size(config.font_sizes.body),
            );
            ui.label(
                egui::RichText::new(
                    "Note: Install 'alsa-utils' package for audio device detection",
                )
                .size(config.font_sizes.small),
            );
        } else {
            for device in &info.audio_devices {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Card {}, Device {}: {}",
                            device.card, device.device, device.name
                        ))
                        .size(config.font_sizes.body),
                    );

                    let is_testing = audio_testing
                        .as_ref()
                        .map(|t| {
                            t.device.card == device.card
                                && t.device.device == device.device
                                && t.test_type == AudioTestType::Input
                        })
                        .unwrap_or(false);

                    if is_testing {
                        if let Some(ref testing) = audio_testing {
                            let level = *testing.audio_level.lock().unwrap();
                            let stop_signal = Arc::clone(&testing.stop_signal);

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label("🎤 Recording:");
                                    if ui.button("⏹ Stop").clicked() {
                                        *stop_signal.lock().unwrap() = true;
                                        *audio_testing = None;
                                    }
                                });

                                // Audio level meter
                                ui.add(
                                    egui::ProgressBar::new(level)
                                        .text(format!("Level: {:.0}%", level * 100.0))
                                        .fill(if level > 0.8 {
                                            egui::Color32::from_rgb(255, 100, 100)
                                        } else if level > 0.5 {
                                            egui::Color32::from_rgb(100, 255, 100)
                                        } else {
                                            egui::Color32::from_rgb(100, 150, 255)
                                        }),
                                );
                                ui.label(
                                    egui::RichText::new("Speak into the microphone")
                                        .size(config.font_sizes.small),
                                );
                            });
                        }
                    } else {
                        if ui.button("🎤 Test").clicked() {
                            start_audio_test(device.clone(), audio_testing);
                        }
                    }
                });
            }
        }
    });
}
