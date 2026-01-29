#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod monitor;
mod privileged;
mod system_info;
mod ui;

use audio::AudioTesting;
use clap::Parser;
use config::{apply_full_theme, load_config, Config};
use eframe::egui;
use monitor::{CpuMonitor, CpuStats, DiskMonitor, DiskStats, FanMonitor, GpuMonitor, HardwareError, JournalMonitor, MonitorState, PcieMonitor, TemperatureMonitor};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;
use system_info::{gather_system_info, SystemInfo};
use ui::{render_logs_tab, render_monitor_tab, render_pixel_test_overlay, render_system_info, render_system_info_table, render_utilities_tab, FanTestState, LogsState, PixelTestState, SmartLogState, SpeedTestState, WifiState};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Launch directly into the monitor tab
    #[arg(short, long)]
    monitor: bool,

    /// Launch directly into the logs tab
    #[arg(short, long)]
    logs: bool,
}

#[derive(PartialEq)]
enum AppTab {
    SystemInfo,
    Monitor,
    Logs,
    Utilities,
}

struct TricorderApp {
    system_info: Arc<Mutex<SystemInfo>>,
    monitor_state: Arc<Mutex<MonitorState>>,
    logs_state: Arc<Mutex<LogsState>>,
    pixel_test_state: PixelTestState,
    wifi_state: WifiState,
    speed_test_state: SpeedTestState,
    fan_test_state: FanTestState,
    smart_log_state: SmartLogState,
    is_loading: Arc<Mutex<bool>>,
    show_json: bool,
    use_table_view: bool,
    audio_testing: Option<AudioTesting>,
    config: Config,
    active_tab: AppTab,
}

impl TricorderApp {
    fn new(config: Config, cli: Cli) -> Self {
        let system_info = Arc::new(Mutex::new(SystemInfo::default()));
        let is_loading = Arc::new(Mutex::new(true));
        let monitor_state = Arc::new(Mutex::new(MonitorState::new(1000)));
        let logs_state = Arc::new(Mutex::new(LogsState::new()));

        // Start gathering system information in a background thread
        let system_info_clone = Arc::clone(&system_info);
        let is_loading_clone = Arc::clone(&is_loading);
        thread::spawn(move || {
            let info = gather_system_info();
            *system_info_clone.lock().unwrap() = info;
            *is_loading_clone.lock().unwrap() = false;
        });

        // Start monitoring thread
        let monitor_state_clone = Arc::clone(&monitor_state);
        let logs_state_clone = Arc::clone(&logs_state);
        thread::spawn(move || {
            let mut temp_monitor = TemperatureMonitor::new(Arc::new(Mutex::new(Vec::new())));
            let mut fan_monitor = FanMonitor::new(Arc::new(Mutex::new(Vec::new())));
            let gpu_monitor = GpuMonitor::new(Arc::new(Mutex::new(Vec::new())));
            let mut cpu_monitor = CpuMonitor::new(Arc::new(Mutex::new(CpuStats::default())));
            let mut disk_monitor = DiskMonitor::new(Arc::new(Mutex::new(Vec::<DiskStats>::new())));
            let pcie_monitor = PcieMonitor::new();

            // Create shared error log for journal monitor
            let error_log: Arc<Mutex<VecDeque<HardwareError>>> = Arc::new(Mutex::new(VecDeque::new()));
            let mut journal_monitor = JournalMonitor::new(Arc::clone(&error_log));

            loop {
                temp_monitor.update();
                fan_monitor.update();
                gpu_monitor.update();
                cpu_monitor.update();
                disk_monitor.update();
                journal_monitor.update();

                // Get the current polling rate before updating state
                let sleep_duration;
                {
                    let mut state = monitor_state_clone.lock().unwrap();
                    state.temperatures = temp_monitor.get_readings();
                    state.fans = fan_monitor.get_readings();
                    state.gpus = gpu_monitor.gpus.lock().unwrap().clone();
                    state.cpu = cpu_monitor.get_stats();
                    state.disks = disk_monitor.get_stats();
                    state.pcie_devices = pcie_monitor.get_devices();
                    state.update_historical_data();
                    sleep_duration = state.polling_rate.as_duration();
                }

                // Update logs state with journal errors
                {
                    let mut logs = logs_state_clone.lock().unwrap();
                    if let Ok(error_log) = error_log.lock() {
                        logs.errors = error_log.iter().cloned().collect();
                    }
                }

                thread::sleep(sleep_duration);
            }
        });

        let active_tab = if cli.logs {
            AppTab::Logs
        } else if cli.monitor {
            AppTab::Monitor
        } else {
            AppTab::SystemInfo
        };

        Self {
            system_info,
            monitor_state,
            logs_state,
            pixel_test_state: PixelTestState::new(),
            wifi_state: WifiState::new(),
            speed_test_state: SpeedTestState::new(),
            fan_test_state: FanTestState::new(),
            smart_log_state: SmartLogState::new(),
            is_loading,
            show_json: false,
            use_table_view: true,
            audio_testing: None,
            config,
            active_tab,
        }
    }
}

impl eframe::App for TricorderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply theme
        apply_full_theme(ctx, &self.config);

        // Request repaint for smooth animations
        ctx.request_repaint();

        // Render pixel test overlay if active (takes over the whole screen)
        if self.pixel_test_state.active {
            render_pixel_test_overlay(ctx, &mut self.pixel_test_state);
            return;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🖖 Tricorder - System Diagnostic Tool");
            ui.add_space(self.config.spacing.section_spacing);

            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.active_tab, AppTab::SystemInfo, "System Info");
                ui.selectable_value(&mut self.active_tab, AppTab::Monitor, "Monitor");
                ui.selectable_value(&mut self.active_tab, AppTab::Logs, "Logs");
                ui.selectable_value(&mut self.active_tab, AppTab::Utilities, "Utilities");
            });
            ui.separator();

            match self.active_tab {
                AppTab::SystemInfo => {
                    self.render_system_info_tab(ui);
                }
                AppTab::Monitor => {
                    let mut state = self.monitor_state.lock().unwrap().clone();
                    render_monitor_tab(ui, &mut state);
                    // Write back any changes (like reset)
                    *self.monitor_state.lock().unwrap() = state;
                }
                AppTab::Logs => {
                    let mut state = self.logs_state.lock().unwrap().clone();
                    render_logs_tab(ui, &mut state);
                    // Write back any changes (like filter settings)
                    *self.logs_state.lock().unwrap() = state;
                }
                AppTab::Utilities => {
                    let info = self.system_info.lock().unwrap().clone();
                    render_utilities_tab(
                        ui,
                        &mut self.pixel_test_state,
                        &mut self.wifi_state,
                        &mut self.speed_test_state,
                        &mut self.fan_test_state,
                        &mut self.smart_log_state,
                        &info,
                        &mut self.audio_testing,
                        &self.config,
                    );
                }
            }
        });
    }
}

impl TricorderApp {
    fn render_system_info_tab(&mut self, ui: &mut egui::Ui) {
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
                        ui.ctx().copy_text(json);
                    }
                }

                ui.separator();

                // View toggle
                ui.selectable_value(&mut self.use_table_view, true, "📊 Table");
                ui.selectable_value(&mut self.use_table_view, false, "📝 Classic");

                ui.separator();

                ui.checkbox(&mut self.show_json, "Show JSON");
            });

            ui.add_space(self.config.spacing.section_spacing);

            if self.show_json {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Ok(json) = serde_json::to_string_pretty(&info) {
                        ui.monospace(&json);
                    }
                });
            } else if self.use_table_view {
                render_system_info_table(ui, &info, &self.config);
            } else {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    render_system_info(ui, &info, &self.config);
                });
            }
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let cli = Cli::parse();
    let config = load_config();

    // Initialize privileged operations early (single pkexec prompt for all root operations)
    // This sets up RAPL permissions and caches dmidecode output
    privileged::initialize();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([config.window.default_width, config.window.default_height])
            .with_min_inner_size([config.window.min_width, config.window.min_height]),
        ..Default::default()
    };

    eframe::run_native(
        "Tricorder System Diagnostic",
        options,
        Box::new(move |_cc| Ok(Box::new(TricorderApp::new(config, cli)))),
    )
}
