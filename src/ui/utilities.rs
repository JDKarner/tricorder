//! UI for the Utilities tab.
//!
//! Contains various utility tools including a dead pixel test and audio testing.

use crate::audio::{start_audio_test, start_audio_output_test, AudioTestType, AudioTesting};
use crate::config::{parse_color, Config};
use crate::system_info::SystemInfo;
use eframe::egui::{self, Color32, Key, Ui, ViewportCommand};
use std::sync::Arc;

/// Colors to cycle through in the pixel test
const PIXEL_TEST_COLORS: &[Color32] = &[
    Color32::RED,
    Color32::GREEN,
    Color32::BLUE,
    Color32::WHITE,
    Color32::BLACK,
];

/// State for the pixel test
#[derive(Debug, Clone, Default)]
pub struct PixelTestState {
    /// Whether the pixel test is currently active
    pub active: bool,
    /// Current color index in the cycle
    pub color_index: usize,
}

impl PixelTestState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start the pixel test
    pub fn start(&mut self) {
        self.active = true;
        self.color_index = 0;
    }

    /// Advance to the next color, returns false if test is complete
    pub fn advance(&mut self) -> bool {
        self.color_index += 1;
        if self.color_index >= PIXEL_TEST_COLORS.len() {
            self.active = false;
            self.color_index = 0;
            false
        } else {
            true
        }
    }

    /// Stop the test
    pub fn stop(&mut self) {
        self.active = false;
        self.color_index = 0;
    }

    /// Get the current color
    pub fn current_color(&self) -> Color32 {
        PIXEL_TEST_COLORS
            .get(self.color_index)
            .copied()
            .unwrap_or(Color32::BLACK)
    }
}

/// Render the utilities tab
pub fn render_utilities_tab(
    ui: &mut Ui,
    pixel_test: &mut PixelTestState,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.heading("Utilities");
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(10.0);

        // Display Tools Section
        render_display_tools(ui, pixel_test, config);

        ui.add_space(config.spacing.section_spacing);

        // Audio Input Devices Section
        render_audio_input_devices(ui, info, audio_testing, config);

        ui.add_space(config.spacing.section_spacing);

        // Audio Output Devices Section
        render_audio_output_devices(ui, info, audio_testing, config);
    });
}

/// Render display tools section (pixel test)
fn render_display_tools(ui: &mut Ui, pixel_test: &mut PixelTestState, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("Display Tools")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.add_space(5.0);

        ui.horizontal(|ui| {
            if ui.button("🖥 Pixel Test").clicked() {
                pixel_test.start();
            }
            ui.label("Test for dead pixels by cycling through solid colors");
        });

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("Colors: Red → Green → Blue → White → Black")
                .small()
                .color(Color32::GRAY),
        );
        ui.label(
            egui::RichText::new("Click, Space, or Enter to advance • Escape to cancel")
                .small()
                .color(Color32::GRAY),
        );
    });
}

/// Render audio input devices section
fn render_audio_input_devices(
    ui: &mut Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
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
                .size(config.font_sizes.small)
                .color(Color32::GRAY),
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
                                        .size(config.font_sizes.small)
                                        .color(Color32::GRAY),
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

/// Render audio output devices section
fn render_audio_output_devices(
    ui: &mut Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("Audio Output Devices")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );

        if info.audio_output_devices.is_empty() {
            ui.label(
                egui::RichText::new("No audio output devices detected").size(config.font_sizes.body),
            );
        } else {
            for device in &info.audio_output_devices {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("🔊 {}", device.name))
                            .size(config.font_sizes.body),
                    );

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

/// Render the fullscreen pixel test overlay
/// Returns true if the test is still active, false if it should close
pub fn render_pixel_test_overlay(ctx: &egui::Context, pixel_test: &mut PixelTestState) -> bool {
    if !pixel_test.active {
        return false;
    }

    // Enter fullscreen mode
    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));

    // Check for input to advance
    let mut should_advance = false;
    let mut should_cancel = false;

    // Check for keyboard input
    ctx.input(|i| {
        if i.key_pressed(Key::Space) || i.key_pressed(Key::Enter) {
            should_advance = true;
        }
        if i.key_pressed(Key::Escape) {
            should_cancel = true;
        }
    });

    // Render fullscreen solid color overlay
    let screen_rect = ctx.screen_rect();
    let color = pixel_test.current_color();

    egui::Area::new(egui::Id::new("pixel_test_overlay"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let response = ui.allocate_response(
                screen_rect.size(),
                egui::Sense::click(),
            );

            // Check for click
            if response.clicked() {
                should_advance = true;
            }

            // Draw the solid color background - no text, just pure color
            ui.painter().rect_filled(screen_rect, 0.0, color);
        });

    // Handle cancel
    if should_cancel {
        pixel_test.stop();
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        return false;
    }

    // Advance if triggered
    if should_advance {
        if !pixel_test.advance() {
            // Test complete, exit fullscreen
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            return false;
        }
    }

    pixel_test.active
}
