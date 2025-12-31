#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod system_info;
mod ui;

use audio::AudioTesting;
use config::{apply_full_theme, load_config, Config};
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::thread;
use system_info::{gather_system_info, SystemInfo};
use ui::render_system_info;

struct TricorderApp {
    system_info: Arc<Mutex<SystemInfo>>,
    is_loading: Arc<Mutex<bool>>,
    show_json: bool,
    audio_testing: Option<AudioTesting>,
    config: Config,
}

impl Default for TricorderApp {
    fn default() -> Self {
        let system_info = Arc::new(Mutex::new(SystemInfo::default()));
        let is_loading = Arc::new(Mutex::new(true));
        let config = load_config();

        // Start gathering system information in background thread
        let system_info_clone = Arc::clone(&system_info);
        let is_loading_clone = Arc::clone(&is_loading);
        thread::spawn(move || {
            let info = gather_system_info();
            *system_info_clone.lock().unwrap() = info;
            *is_loading_clone.lock().unwrap() = false;
        });

        Self {
            system_info,
            is_loading,
            show_json: false,
            audio_testing: None,
            config,
        }
    }
}

impl eframe::App for TricorderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply theme
        apply_full_theme(ctx, &self.config);

        // Request repaint while loading or testing audio
        if *self.is_loading.lock().unwrap() || self.audio_testing.is_some() {
            ctx.request_repaint();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🖖 Tricorder - System Diagnostic Tool");
            ui.add_space(self.config.spacing.section_spacing);

            let is_loading = *self.is_loading.lock().unwrap();

            if is_loading {
                ui.spinner();
                ui.label("Gathering system information...");
            } else {
                let info = self.system_info.lock().unwrap().clone();

                ui.horizontal(|ui| {
                    if ui.button("🔄 Refresh").clicked() {
                        *self.is_loading.lock().unwrap() = true;
                        let system_info_clone = Arc::clone(&self.system_info);
                        let is_loading_clone = Arc::clone(&self.is_loading);
                        thread::spawn(move || {
                            let info = gather_system_info();
                            *system_info_clone.lock().unwrap() = info;
                            *is_loading_clone.lock().unwrap() = false;
                        });
                    }

                    if ui.button("📋 Copy JSON").clicked() {
                        if let Ok(json) = serde_json::to_string_pretty(&info) {
                            ui.output_mut(|o| o.copied_text = json);
                        }
                    }

                    ui.checkbox(&mut self.show_json, "Show JSON");
                });

                ui.add_space(self.config.spacing.section_spacing);

                if self.show_json {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Ok(json) = serde_json::to_string_pretty(&info) {
                            ui.monospace(&json);
                        }
                    });
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        render_system_info(ui, &info, &mut self.audio_testing, &self.config);
                    });
                }
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let config = load_config();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([config.window.default_width, config.window.default_height])
            .with_min_inner_size([config.window.min_width, config.window.min_height]),
        ..Default::default()
    };

    eframe::run_native(
        "Tricorder System Diagnostic",
        options,
        Box::new(|_cc| Ok(Box::<TricorderApp>::default())),
    )
}
