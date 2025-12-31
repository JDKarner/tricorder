#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use sysinfo::{Disks, System};

#[derive(Debug, Clone, Deserialize)]
struct Config {
    #[serde(default)]
    theme: ThemeConfig,
    #[serde(default)]
    font_sizes: FontSizes,
    #[serde(default)]
    spacing: Spacing,
    #[serde(default)]
    window: WindowConfig,
}

#[derive(Debug, Clone, Deserialize)]
struct ThemeConfig {
    #[serde(default = "default_primary_color")]
    primary_color: String,
    #[serde(default = "default_background_color")]
    background_color: String,
    #[serde(default = "default_panel_color")]
    panel_color: String,
    #[serde(default = "default_text_color")]
    text_color: String,
    #[serde(default = "default_heading_color")]
    heading_color: String,
    #[serde(default = "default_success_color")]
    success_color: String,
    #[serde(default = "default_warning_color")]
    warning_color: String,
    #[serde(default = "default_button_color")]
    button_color: String,
    #[serde(default = "default_button_hover_color")]
    button_hover_color: String,
    #[serde(default = "default_border_color")]
    border_color: String,
    #[serde(default = "default_selection_color")]
    selection_color: String,
}

#[derive(Debug, Clone, Deserialize)]
struct FontSizes {
    #[serde(default = "default_heading_size")]
    heading: f32,
    #[serde(default = "default_subheading_size")]
    subheading: f32,
    #[serde(default = "default_body_size")]
    body: f32,
    #[serde(default = "default_small_size")]
    small: f32,
    #[serde(default = "default_monospace_size")]
    monospace: f32,
}

#[derive(Debug, Clone, Deserialize)]
struct Spacing {
    #[serde(default = "default_section_spacing")]
    section_spacing: f32,
    #[serde(default = "default_item_spacing")]
    item_spacing: f32,
    #[serde(default = "default_button_padding")]
    button_padding: f32,
}

#[derive(Debug, Clone, Deserialize)]
struct WindowConfig {
    #[serde(default = "default_width")]
    default_width: f32,
    #[serde(default = "default_height")]
    default_height: f32,
    #[serde(default = "default_min_width")]
    min_width: f32,
    #[serde(default = "default_min_height")]
    min_height: f32,
}

// Default color functions
fn default_primary_color() -> String {
    "#4A90E2".to_string()
}
fn default_background_color() -> String {
    "#1E1E1E".to_string()
}
fn default_panel_color() -> String {
    "#2D2D2D".to_string()
}
fn default_text_color() -> String {
    "#E0E0E0".to_string()
}
fn default_heading_color() -> String {
    "#FFFFFF".to_string()
}
fn default_success_color() -> String {
    "#4CAF50".to_string()
}
fn default_warning_color() -> String {
    "#FFC107".to_string()
}
fn default_button_color() -> String {
    "#3A7BC8".to_string()
}
fn default_button_hover_color() -> String {
    "#5AA3E8".to_string()
}
fn default_border_color() -> String {
    "#404040".to_string()
}
fn default_selection_color() -> String {
    "#4A90E2".to_string()
}

// Default font size functions
fn default_heading_size() -> f32 {
    24.0
}
fn default_subheading_size() -> f32 {
    18.0
}
fn default_body_size() -> f32 {
    14.0
}
fn default_small_size() -> f32 {
    12.0
}
fn default_monospace_size() -> f32 {
    13.0
}

// Default spacing functions
fn default_section_spacing() -> f32 {
    10.0
}
fn default_item_spacing() -> f32 {
    5.0
}
fn default_button_padding() -> f32 {
    6.0
}

// Default window functions
fn default_width() -> f32 {
    1200.0
}
fn default_height() -> f32 {
    800.0
}
fn default_min_width() -> f32 {
    800.0
}
fn default_min_height() -> f32 {
    600.0
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: ThemeConfig::default(),
            font_sizes: FontSizes::default(),
            spacing: Spacing::default(),
            window: WindowConfig::default(),
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary_color: default_primary_color(),
            background_color: default_background_color(),
            panel_color: default_panel_color(),
            text_color: default_text_color(),
            heading_color: default_heading_color(),
            success_color: default_success_color(),
            warning_color: default_warning_color(),
            button_color: default_button_color(),
            button_hover_color: default_button_hover_color(),
            border_color: default_border_color(),
            selection_color: default_selection_color(),
        }
    }
}

impl Default for FontSizes {
    fn default() -> Self {
        Self {
            heading: default_heading_size(),
            subheading: default_subheading_size(),
            body: default_body_size(),
            small: default_small_size(),
            monospace: default_monospace_size(),
        }
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            section_spacing: default_section_spacing(),
            item_spacing: default_item_spacing(),
            button_padding: default_button_padding(),
        }
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            default_width: default_width(),
            default_height: default_height(),
            min_width: default_min_width(),
            min_height: default_min_height(),
        }
    }
}

fn parse_color(hex: &str) -> egui::Color32 {
    let hex = hex.trim_start_matches('#');

    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
        egui::Color32::from_rgb(r, g, b)
    } else if hex.len() == 8 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
        let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
        egui::Color32::from_rgba_unmultiplied(r, g, b, a)
    } else {
        egui::Color32::WHITE
    }
}

fn load_config() -> Config {
    let mut config_paths = vec![
        PathBuf::from("config.toml"),
        PathBuf::from("tricorder.toml"),
    ];

    if let Some(config_dir) = dirs::config_dir() {
        config_paths.push(config_dir.join("tricorder").join("config.toml"));
    }

    for path in config_paths {
        if let Ok(contents) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str::<Config>(&contents) {
                return config;
            }
        }
    }

    Config::default()
}

fn apply_theme(ctx: &egui::Context, config: &Config) {
    let mut style = (*ctx.style()).clone();

    // Apply colors
    style.visuals.widgets.noninteractive.bg_fill = parse_color(&config.theme.panel_color);
    style.visuals.widgets.inactive.bg_fill = parse_color(&config.theme.button_color);
    style.visuals.widgets.hovered.bg_fill = parse_color(&config.theme.button_hover_color);
    style.visuals.widgets.active.bg_fill = parse_color(&config.theme.primary_color);

    style.visuals.widgets.noninteractive.fg_stroke.color = parse_color(&config.theme.text_color);
    style.visuals.widgets.inactive.fg_stroke.color = parse_color(&config.theme.text_color);
    style.visuals.widgets.hovered.fg_stroke.color = parse_color(&config.theme.text_color);
    style.visuals.widgets.active.fg_stroke.color = parse_color(&config.theme.text_color);

    style.visuals.window_fill = parse_color(&config.theme.background_color);
    style.visuals.panel_fill = parse_color(&config.theme.background_color);
    style.visuals.extreme_bg_color = parse_color(&config.theme.panel_color);

    style.visuals.selection.bg_fill = parse_color(&config.theme.selection_color);
    style.visuals.selection.stroke.color = parse_color(&config.theme.text_color);

    style.visuals.widgets.noninteractive.bg_stroke.color = parse_color(&config.theme.border_color);
    style.visuals.widgets.inactive.bg_stroke.color = parse_color(&config.theme.border_color);

    // Apply spacing
    style.spacing.item_spacing =
        egui::vec2(config.spacing.item_spacing, config.spacing.item_spacing);
    style.spacing.button_padding =
        egui::vec2(config.spacing.button_padding, config.spacing.button_padding);

    // Apply text styles with font sizes
    let mut text_styles = std::collections::BTreeMap::new();

    text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(config.font_sizes.heading),
    );
    text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(config.font_sizes.body),
    );
    text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::monospace(config.font_sizes.monospace),
    );
    text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(config.font_sizes.body),
    );
    text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(config.font_sizes.small),
    );

    style.text_styles = text_styles;

    ctx.set_style(style);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SystemInfo {
    os_name: String,
    os_version: String,
    kernel_version: String,
    cpu_model: String,
    cpu_cores: String,
    total_memory_gb: String,
    memory_modules: Vec<MemoryModule>,
    memory_warning: Option<String>,
    gpus: Vec<String>,
    wifi_status: WifiStatus,
    storage_devices: Vec<StorageDevice>,
    audio_devices: Vec<AudioDevice>,
    firmware: FirmwareInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FirmwareInfo {
    motherboard_vendor: String,
    motherboard_version: String,
    motherboard_date: String,
    manufacturer: String,
    product_name: String,
    product_version: String,
    thelio_io_device: String,
    warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemoryModule {
    slot: String,
    part_number: String,
    size: String,
    speed: String,
    speed_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WifiStatus {
    detected: bool,
    devices: Vec<WifiDevice>,
    warning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WifiDevice {
    interface: String,
    hardware: String,
    driver: String,
    mac_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StorageDevice {
    name: String,
    model: String,
    size: String,
    partitions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AudioDevice {
    card: u32,
    device: u32,
    name: String,
}

impl Default for SystemInfo {
    fn default() -> Self {
        Self {
            os_name: String::from("Gathering..."),
            os_version: String::from("..."),
            kernel_version: String::from("..."),
            cpu_model: String::from("Gathering..."),
            cpu_cores: String::from("..."),
            total_memory_gb: String::from("..."),
            memory_modules: Vec::new(),
            memory_warning: None,
            gpus: Vec::new(),
            wifi_status: WifiStatus {
                detected: false,
                devices: Vec::new(),
                warning: String::from("Scanning..."),
            },
            storage_devices: Vec::new(),
            audio_devices: Vec::new(),
            firmware: FirmwareInfo {
                motherboard_vendor: String::from("Gathering..."),
                motherboard_version: String::from("..."),
                motherboard_date: String::from("..."),
                manufacturer: String::from("Gathering..."),
                product_name: String::from("..."),
                product_version: String::from("..."),
                thelio_io_device: String::from("Scanning..."),
                warnings: Vec::new(),
            },
        }
    }
}

struct TricorderApp {
    system_info: Arc<Mutex<SystemInfo>>,
    is_loading: Arc<Mutex<bool>>,
    show_json: bool,
    audio_testing: Option<AudioTesting>,
    config: Config,
}

struct AudioTesting {
    device: AudioDevice,
    is_testing: bool,
    audio_level: Arc<Mutex<f32>>,
    stop_signal: Arc<Mutex<bool>>,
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
        apply_theme(ctx, &self.config);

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

fn render_system_info(
    ui: &mut egui::Ui,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    // Two-column layout for top section
    ui.columns(2, |columns| {
        // Left column: OS
        columns[0].group(|ui| {
            ui.set_min_width(500.0);
            ui.label(
                egui::RichText::new("Operating System")
                    .size(config.font_sizes.subheading)
                    .color(parse_color(&config.theme.heading_color))
                    .strong(),
            );
            ui.label(
                egui::RichText::new(format!("OS: {}", info.os_name)).size(config.font_sizes.body),
            );
            ui.label(
                egui::RichText::new(format!("Version: {}", info.os_version))
                    .size(config.font_sizes.body),
            );
            ui.label(
                egui::RichText::new(format!("Kernel: {}", info.kernel_version))
                    .size(config.font_sizes.body),
            );
        });

        // Right column: CPU
        columns[1].group(|ui| {
            ui.set_min_width(500.0);
            ui.label(
                egui::RichText::new("CPU Information")
                    .size(config.font_sizes.subheading)
                    .color(parse_color(&config.theme.heading_color))
                    .strong(),
            );
            ui.label(
                egui::RichText::new(format!("Model: {}", info.cpu_model))
                    .size(config.font_sizes.body),
            );
            ui.label(
                egui::RichText::new(format!("Cores: {}", info.cpu_cores))
                    .size(config.font_sizes.body),
            );
        });
    });

    ui.add_space(config.spacing.section_spacing);

    // Two-column layout for main content
    ui.columns(2, |columns| {
        // Left column: Memory and Audio
        columns[0].vertical(|ui| {
            ui.set_min_width(500.0);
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

            ui.add_space(config.spacing.section_spacing);

            // Firmware

            ui.group(|ui| {
                ui.set_min_width(500.0);

                ui.label(
                    egui::RichText::new("Firmware")
                        .size(config.font_sizes.subheading)
                        .color(parse_color(&config.theme.heading_color))
                        .strong(),
                );

                ui.label(
                    egui::RichText::new(format!(
                        "Motherboard Vendor: {}",
                        info.firmware.motherboard_vendor
                    ))
                    .size(config.font_sizes.body),
                );

                ui.label(
                    egui::RichText::new(format!(
                        "Motherboard Version: {}",
                        info.firmware.motherboard_version
                    ))
                    .size(config.font_sizes.body),
                );

                ui.label(
                    egui::RichText::new(format!(
                        "Motherboard Date: {}",
                        info.firmware.motherboard_date
                    ))
                    .size(config.font_sizes.body),
                );

                ui.add_space(config.spacing.item_spacing);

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

            ui.add_space(config.spacing.section_spacing);

            // Audio devices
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
                        egui::RichText::new("No audio input devices detected")
                            .size(config.font_sizes.body),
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
                                        && t.is_testing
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
        });

        // Right column: GPU, WiFi, Storage
        columns[1].vertical(|ui| {
            // GPU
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
                        ui.label(
                            egui::RichText::new(format!("• {}", gpu)).size(config.font_sizes.body),
                        );
                    }
                }
            });

            ui.add_space(config.spacing.item_spacing);

            // WiFi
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

            ui.add_space(config.spacing.item_spacing);

            // Storage
            // need to make this panel wider, split partition info into second column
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
                        egui::RichText::new("No storage devices detected")
                            .size(config.font_sizes.body),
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
                                                egui::RichText::new(format!(
                                                    "Device: {}",
                                                    device.name
                                                ))
                                                .size(config.font_sizes.body),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Model: {}",
                                                    device.model
                                                ))
                                                .size(config.font_sizes.body),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Size: {}",
                                                    device.size
                                                ))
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
                                                        egui::RichText::new(format!(
                                                            "  • {}",
                                                            partition
                                                        ))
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
        });
    });
}

fn start_audio_test(device: AudioDevice, audio_testing: &mut Option<AudioTesting>) {
    let device_clone = device.clone();
    let audio_level = Arc::new(Mutex::new(0.0f32));
    let audio_level_clone = Arc::clone(&audio_level);
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = Arc::clone(&stop_signal);

    *audio_testing = Some(AudioTesting {
        device: device.clone(),
        is_testing: true,
        audio_level,
        stop_signal,
    });

    // Start recording in background with level monitoring
    thread::spawn(move || {
        use std::io::Read;
        use std::time::Duration;

        let hw_device = format!("plughw:{},{}", device_clone.card, device_clone.device);

        if let Ok(mut child) = Command::new("arecord")
            .args(&[
                "-D",
                &hw_device,
                "-t",
                "raw",
                "-f",
                "S16_LE",
                "-c",
                "2",
                "-r",
                "48000",
                "-V",
                "mono",
                "/dev/null",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            if let Some(mut stderr) = child.stderr.take() {
                let mut buffer = [0u8; 256];
                let mut line_buffer = String::new();

                // Non-blocking read loop
                loop {
                    // Check stop signal
                    if *stop_signal_clone.lock().unwrap() {
                        let _ = child.kill();
                        break;
                    }

                    match stderr.read(&mut buffer) {
                        Ok(0) => break, // EOF
                        Ok(n) => {
                            let chunk = String::from_utf8_lossy(&buffer[..n]);

                            for ch in chunk.chars() {
                                if ch == '\r' {
                                    // Carriage return - process current line
                                    if !line_buffer.is_empty() {
                                        // Parse arecord VU meter output
                                        // Format: "#+########| 45%"
                                        if let Some(percent_pos) = line_buffer.rfind('%') {
                                            if let Some(bar_pos) = line_buffer.rfind('|') {
                                                let percent_str =
                                                    line_buffer[bar_pos + 1..percent_pos].trim();
                                                if let Ok(level) = percent_str.parse::<f32>() {
                                                    *audio_level_clone.lock().unwrap() =
                                                        level / 100.0;
                                                }
                                            }
                                        }
                                        line_buffer.clear();
                                    }
                                } else if ch != '\n' {
                                    line_buffer.push(ch);
                                }
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(50));
                        }
                        Err(_) => break,
                    }
                }
            }

            let _ = child.kill();
        }
    });
}

fn gather_system_info() -> SystemInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    // OS Information
    let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
    let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_string());
    let kernel_version = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());

    // CPU Information
    let cpu_model = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let cpu_cores = sys.cpus().len().to_string();

    // Memory Information
    let total_memory_bytes = sys.total_memory();
    let total_memory_gb = format!(
        "{:.2}",
        total_memory_bytes as f64 / 1024.0 / 1024.0 / 1024.0
    );

    // Get detailed memory info using dmidecode
    let dmidecode_output = get_dmidecode_output();
    let (memory_modules, memory_warning) = get_memory_details(&dmidecode_output);

    // GPU Information
    let gpus = get_gpu_info();

    // WiFi Information
    let wifi_status = get_wifi_info();

    // Storage Information
    let storage_devices = get_storage_info();

    // Audio Information
    let audio_devices = get_audio_devices();

    // Firmware Information
    let firmware = get_firmware_info(&dmidecode_output);

    SystemInfo {
        os_name,
        os_version,
        kernel_version,
        cpu_model,
        cpu_cores,
        total_memory_gb,
        memory_modules,
        memory_warning,
        gpus,
        wifi_status,
        storage_devices,
        audio_devices,
        firmware,
    }
}

fn get_dmidecode_output() -> String {
    if let Ok(output) = Command::new("pkexec").args(&["dmidecode"]).output() {
        if output.status.success() {
            return String::from_utf8_lossy(&output.stdout).to_string();
        }
    } else if let Ok(output) = Command::new("sudo").args(&["-n", "dmidecode"]).output() {
        if output.status.success() {
            return String::from_utf8_lossy(&output.stdout).to_string();
        }
    }
    String::new()
}

fn get_memory_details(dmidecode_output: &str) -> (Vec<MemoryModule>, Option<String>) {
    let mut modules = Vec::new();
    let mut warning = None;

    if !dmidecode_output.is_empty() {
        modules = parse_dmidecode_output(dmidecode_output);
    } else {
        warning = Some(
            "Unable to get detailed memory information (requires root or dmidecode not found)"
                .to_string(),
        );
    }

    (modules, warning)
}

fn parse_dmidecode_output(output: &str) -> Vec<MemoryModule> {
    let mut modules = Vec::new();
    let mut current_module: Option<MemoryModule> = None;
    let mut in_memory_device = false;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Memory Device") {
            if let Some(module) = current_module.take() {
                if !module.size.contains("No Module") && !module.size.is_empty() {
                    modules.push(module);
                }
            }
            in_memory_device = true;
            current_module = Some(MemoryModule {
                slot: String::new(),
                part_number: String::new(),
                size: String::new(),
                speed: String::new(),
                speed_warning: None,
            });
        }

        if in_memory_device {
            if let Some(ref mut module) = current_module {
                if trimmed.starts_with("Locator:") && !trimmed.starts_with("Bank Locator:") {
                    module.slot = trimmed.trim_start_matches("Locator:").trim().to_string();
                } else if trimmed.starts_with("Part Number:") {
                    module.part_number = trimmed
                        .trim_start_matches("Part Number:")
                        .trim()
                        .to_string();
                } else if trimmed.starts_with("Size:") {
                    module.size = trimmed.trim_start_matches("Size:").trim().to_string();
                } else if trimmed.starts_with("Speed:")
                    && !trimmed.starts_with("Configured Memory Speed:")
                {
                    let speed_str = trimmed.trim_start_matches("Speed:").trim().to_string();
                    module.speed = speed_str.clone();

                    // Check if speed is below 5600 MT/s
                    if let Some(speed_value) = speed_str.split_whitespace().next() {
                        if let Ok(speed_num) = speed_value.parse::<u32>() {
                            if speed_num < 5600 {
                                module.speed_warning = Some(format!(
                                    "Memory speed ({} MT/s) is below 5600 MT/s",
                                    speed_num
                                ));
                            }
                        }
                    }
                }
            }

            if trimmed.is_empty() {
                in_memory_device = false;
            }
        }
    }

    // Don't forget the last module
    if let Some(module) = current_module {
        if !module.size.contains("No Module") && !module.size.is_empty() {
            modules.push(module);
        }
    }

    modules
}

fn get_gpu_info() -> Vec<String> {
    let mut gpus = Vec::new();

    // Check for NVIDIA GPUs
    if let Ok(output) = Command::new("nvidia-smi")
        .args(&["--query-gpu=name", "--format=csv,noheader"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if !line.trim().is_empty() {
                    gpus.push(format!("NVIDIA: {}", line.trim()));
                }
            }
        }
    }

    // Check for all GPUs using lspci
    if let Ok(output) = Command::new("lspci").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.contains("VGA compatible controller")
                    || line.contains("Display controller")
                    || line.contains("3D controller")
                {
                    if let Some(gpu_name) = line.split(": ").nth(1) {
                        let name = gpu_name.trim().to_string();
                        // Avoid duplicates with NVIDIA
                        if !gpus.iter().any(|g| g.contains(&name)) {
                            if name.to_lowercase().contains("amd")
                                || name.to_lowercase().contains("ati")
                            {
                                gpus.push(format!("AMD: {}", name));
                            } else if name.to_lowercase().contains("intel") {
                                gpus.push(format!("Intel iGPU: {}", name));
                            } else {
                                gpus.push(name);
                            }
                        }
                    }
                }
            }
        }
    }

    gpus
}

fn get_wifi_info() -> WifiStatus {
    let mut devices = Vec::new();
    let mut detected = false;

    // Method 1: Check using iw dev (most reliable for active interfaces)
    if let Ok(output) = Command::new("iw").args(&["dev"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let interfaces: Vec<&str> = stdout
                .lines()
                .filter(|line| line.trim().starts_with("Interface"))
                .map(|line| line.trim().trim_start_matches("Interface").trim())
                .collect();

            for interface in interfaces {
                detected = true;
                let mut device = WifiDevice {
                    interface: interface.to_string(),
                    hardware: String::new(),
                    driver: String::new(),
                    mac_address: String::new(),
                };

                // Get device info
                if let Ok(info_output) = Command::new("iw")
                    .args(&["dev", interface, "info"])
                    .output()
                {
                    if info_output.status.success() {
                        let info_stdout = String::from_utf8_lossy(&info_output.stdout);
                        for line in info_stdout.lines() {
                            if line.trim().starts_with("addr") {
                                device.mac_address =
                                    line.split_whitespace().nth(1).unwrap_or("").to_string();
                            }
                        }
                    }
                }

                // Get driver and hardware info from sysfs and lspci
                let sysfs_path = format!("/sys/class/net/{}/device/driver", interface);
                if let Ok(output) = Command::new("readlink").args(&["-f", &sysfs_path]).output() {
                    if output.status.success() {
                        let path = String::from_utf8_lossy(&output.stdout);
                        if let Some(driver_name) = path.trim().split('/').last() {
                            device.driver = driver_name.to_string();
                        }
                    }
                }

                // Get PCI device info
                let device_path = format!("/sys/class/net/{}/device", interface);
                if let Ok(output) = Command::new("readlink")
                    .args(&["-f", &device_path])
                    .output()
                {
                    if output.status.success() {
                        let path = String::from_utf8_lossy(&output.stdout);
                        if let Some(pci_addr) = path.trim().split('/').last() {
                            if let Ok(lspci_output) =
                                Command::new("lspci").args(&["-s", pci_addr]).output()
                            {
                                if lspci_output.status.success() {
                                    let lspci_stdout =
                                        String::from_utf8_lossy(&lspci_output.stdout);
                                    if let Some(hw_info) = lspci_stdout.split(": ").nth(1) {
                                        device.hardware = hw_info.trim().to_string();
                                    }
                                }
                            }
                        }
                    }
                }

                devices.push(device);
            }
        }
    }

    // Method 2: Check using lspci for wireless hardware (even if no interface active)
    if !detected {
        if let Ok(output) = Command::new("lspci").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    let lower = line.to_lowercase();
                    if (lower.contains("network controller") && lower.contains("wireless"))
                        || (lower.contains("wireless") && lower.contains("network"))
                    {
                        detected = true;
                        if let Some(hw_info) = line.split(": ").nth(1) {
                            devices.push(WifiDevice {
                                interface: "Not active".to_string(),
                                hardware: hw_info.trim().to_string(),
                                driver: "Unknown".to_string(),
                                mac_address: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Method 3: Check for wireless network devices in /sys/class/net
    if !detected {
        if let Ok(output) = Command::new("sh")
            .args(&["-c", "ls /sys/class/net/"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for interface in stdout.lines() {
                    let wireless_path = format!("/sys/class/net/{}/wireless", interface);
                    if let Ok(metadata) = std::fs::metadata(&wireless_path) {
                        if metadata.is_dir() {
                            detected = true;
                            devices.push(WifiDevice {
                                interface: interface.to_string(),
                                hardware: "Wireless device".to_string(),
                                driver: "Unknown".to_string(),
                                mac_address: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }

    let warning = if detected {
        "VERIFICATION REQUIRED: WiFi hardware detected on this system. Confirm with order if WiFi should be present.".to_string()
    } else {
        "VERIFICATION REQUIRED: No WiFi hardware found. Confirm with order if WiFi should be absent.".to_string()
    };

    WifiStatus {
        detected,
        devices,
        warning,
    }
}

fn get_storage_info() -> Vec<StorageDevice> {
    let mut devices = Vec::new();

    // Use lsblk for detailed info - get ALL block devices of type 'disk'
    if let Ok(output) = Command::new("lsblk")
        .args(&["-d", "-n", "-o", "NAME,SIZE,MODEL,TYPE"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                // Split by whitespace
                let parts: Vec<&str> = line.split_whitespace().collect();

                // Check if the last element is "disk"
                if let Some(&device_type) = parts.last() {
                    if device_type == "disk" {
                        if parts.len() >= 3 {
                            let device_name = parts[0];

                            // Skip virtual devices (zram, loop, ram)
                            if device_name.starts_with("zram")
                                || device_name.starts_with("loop")
                                || device_name.starts_with("ram")
                            {
                                continue;
                            }

                            let name = format!("/dev/{}", device_name);
                            let size = parts[1].to_string();

                            // Model is everything between size and type
                            let model = if parts.len() > 3 {
                                parts[2..parts.len() - 1].join(" ")
                            } else {
                                "Unknown".to_string()
                            };

                            // Get partitions
                            let partitions = get_partitions(device_name);

                            devices.push(StorageDevice {
                                name,
                                model,
                                size,
                                partitions,
                            });
                        }
                    }
                }
            }
        }
    }

    // Fallback to sysinfo if lsblk fails or returns nothing
    if devices.is_empty() {
        let disks = Disks::new_with_refreshed_list();
        for disk in &disks {
            devices.push(StorageDevice {
                name: disk.name().to_string_lossy().to_string(),
                model: "Unknown".to_string(),
                size: format!(
                    "{:.2} GB",
                    disk.total_space() as f64 / 1024.0 / 1024.0 / 1024.0
                ),
                partitions: Vec::new(),
            });
        }
    }

    devices
}

fn get_partitions(disk_name: &str) -> Vec<String> {
    let mut partitions = Vec::new();

    if let Ok(output) = Command::new("lsblk")
        .args(&[
            "-n",
            "-o",
            "NAME,SIZE,FSTYPE,MOUNTPOINT",
            &format!("/dev/{}", disk_name),
        ])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for (i, line) in stdout.lines().enumerate() {
                if i == 0 {
                    continue; // Skip the disk line itself
                }
                let cleaned = line.trim_start_matches(|c| {
                    c == '├' || c == '─' || c == '└' || c == '│' || c == ' '
                });
                if !cleaned.is_empty() {
                    partitions.push(cleaned.to_string());
                }
            }
        }
    }

    partitions
}

fn get_audio_devices() -> Vec<AudioDevice> {
    let mut devices = Vec::new();

    // Use arecord to list capture devices
    if let Ok(output) = Command::new("arecord").args(&["-l"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                // Parse lines like: "card 0: PCH [HDA Intel PCH], device 0: ALC1220 Analog [ALC1220 Analog]"
                if line.starts_with("card") {
                    if let Some(card_str) = line.split_whitespace().nth(1) {
                        if let Ok(card) = card_str.trim_end_matches(':').parse::<u32>() {
                            // Extract device number
                            if let Some(device_part) = line.split("device").nth(1) {
                                if let Some(device_str) = device_part.trim().split(':').next() {
                                    if let Ok(device) = device_str.trim().parse::<u32>() {
                                        // Extract device name (everything after the second colon)
                                        let name = if let Some(name_part) = line.split(':').nth(2) {
                                            name_part.trim().to_string()
                                        } else {
                                            format!("Audio Device {}", device)
                                        };

                                        devices.push(AudioDevice { card, device, name });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    devices
}

fn get_firmware_info(dmidecode_output: &str) -> FirmwareInfo {
    let mut firmware_info = FirmwareInfo {
        motherboard_vendor: "Unknown".to_string(),

        motherboard_version: "Unknown".to_string(),

        motherboard_date: "Unknown".to_string(),

        manufacturer: "Unknown".to_string(),

        product_name: "Unknown".to_string(),

        product_version: "Unknown".to_string(),

        thelio_io_device: "Not found".to_string(),

        warnings: Vec::new(),
    };

    if !dmidecode_output.is_empty() {
        parse_bios_info(dmidecode_output, &mut firmware_info);

        parse_system_info(dmidecode_output, &mut firmware_info);
    }

    // Check for Thelio IO device

    if let Ok(output) = Command::new("lsusb").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);

            if let Some(line) = stdout.lines().find(|l| l.contains("Thelio IO")) {
                firmware_info.thelio_io_device = line.to_string();
            } else {
                firmware_info
                    .warnings
                    .push("Thelio IO device not found.".to_string());
            }
        }
    }

    if firmware_info.manufacturer != "System76" {
        firmware_info
            .warnings
            .push("This is not a System76 product.".to_string());
    }

    firmware_info
}

fn parse_bios_info(output: &str, firmware_info: &mut FirmwareInfo) {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Vendor:") {
            firmware_info.motherboard_vendor =
                trimmed.trim_start_matches("Vendor:").trim().to_string();
        } else if trimmed.starts_with("Version:") {
            firmware_info.motherboard_version =
                trimmed.trim_start_matches("Version:").trim().to_string();
        } else if trimmed.starts_with("Release Date:") {
            firmware_info.motherboard_date = trimmed
                .trim_start_matches("Release Date:")
                .trim()
                .to_string();
        }
    }
}

fn parse_system_info(output: &str, firmware_info: &mut FirmwareInfo) {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Manufacturer:") {
            firmware_info.manufacturer = trimmed
                .trim_start_matches("Manufacturer:")
                .trim()
                .to_string();
        } else if trimmed.starts_with("Product Name:") {
            firmware_info.product_name = trimmed
                .trim_start_matches("Product Name:")
                .trim()
                .to_string();
        } else if trimmed.starts_with("Version:") {
            firmware_info.product_version =
                trimmed.trim_start_matches("Version:").trim().to_string();
        }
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
