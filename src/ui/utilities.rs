//! UI for the Utilities tab.
//!
//! Contains various utility tools including a dead pixel test, audio testing, WiFi connection,
//! internet speed testing, and fan/thermal testing.

use crate::audio::{start_audio_test, start_audio_output_test, AudioTestType, AudioTesting};
use crate::config::{parse_color, Config};
use crate::privileged;
use crate::system_info::SystemInfo;
use eframe::egui::{self, Color32, Key, Ui, ViewportCommand};
use std::fs;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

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

/// State for WiFi connection attempts
#[derive(Debug, Clone, Default)]
pub struct WifiState {
    /// Status message from last connection attempt
    pub status_message: Option<String>,
    /// Whether the last attempt was successful
    pub last_success: Option<bool>,
}

impl WifiState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Represents a network interface
#[derive(Debug, Clone)]
pub struct NetworkInterface {
    /// Interface name (e.g., "eth0", "wlan0")
    pub name: String,
    /// Interface type
    pub interface_type: InterfaceType,
    /// Whether the interface is up
    pub is_up: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InterfaceType {
    Ethernet,
    WiFi,
    Other,
}

impl InterfaceType {
    pub fn icon(&self) -> &'static str {
        match self {
            InterfaceType::Ethernet => "🔌",
            InterfaceType::WiFi => "📶",
            InterfaceType::Other => "🌐",
        }
    }
}

/// State for speed test
#[derive(Debug, Clone)]
pub struct SpeedTestState {
    /// Available network interfaces
    pub interfaces: Vec<NetworkInterface>,
    /// Currently selected interface index
    pub selected_interface: usize,
    /// Whether a test is currently running
    pub is_running: Arc<Mutex<bool>>,
    /// Test progress (0.0 - 1.0)
    pub progress: Arc<Mutex<f32>>,
    /// Test result in Mbps
    pub result_mbps: Arc<Mutex<Option<f64>>>,
    /// Status message
    pub status: Arc<Mutex<String>>,
    /// Error message if any
    pub error: Arc<Mutex<Option<String>>>,
}

impl Default for SpeedTestState {
    fn default() -> Self {
        Self {
            interfaces: Vec::new(),
            selected_interface: 0,
            is_running: Arc::new(Mutex::new(false)),
            progress: Arc::new(Mutex::new(0.0)),
            result_mbps: Arc::new(Mutex::new(None)),
            status: Arc::new(Mutex::new(String::from("Ready"))),
            error: Arc::new(Mutex::new(None)),
        }
    }
}

impl SpeedTestState {
    pub fn new() -> Self {
        let mut state = Self::default();
        state.refresh_interfaces();
        state
    }

    /// Refresh the list of available network interfaces
    pub fn refresh_interfaces(&mut self) {
        self.interfaces = detect_network_interfaces();
        if self.selected_interface >= self.interfaces.len() {
            self.selected_interface = 0;
        }
    }

    /// Get the currently selected interface
    pub fn selected(&self) -> Option<&NetworkInterface> {
        self.interfaces.get(self.selected_interface)
    }
}

/// Detect available network interfaces
fn detect_network_interfaces() -> Vec<NetworkInterface> {
    let mut interfaces = Vec::new();
    let net_path = "/sys/class/net";

    if let Ok(entries) = fs::read_dir(net_path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();

            // Skip loopback
            if name == "lo" {
                continue;
            }

            // Check if interface is up
            let operstate_path = format!("{}/{}/operstate", net_path, name);
            let is_up = fs::read_to_string(&operstate_path)
                .map(|s| s.trim() == "up")
                .unwrap_or(false);

            // Determine interface type
            let interface_type = if name.starts_with("wl") || name.starts_with("wlan") {
                InterfaceType::WiFi
            } else if name.starts_with("en") || name.starts_with("eth") {
                InterfaceType::Ethernet
            } else {
                InterfaceType::Other
            };

            interfaces.push(NetworkInterface {
                name,
                interface_type,
                is_up,
            });
        }
    }

    // Sort: up interfaces first, then by type (Ethernet, WiFi, Other), then by name
    interfaces.sort_by(|a, b| {
        match (a.is_up, b.is_up) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => {
                let type_order = |t: &InterfaceType| match t {
                    InterfaceType::Ethernet => 0,
                    InterfaceType::WiFi => 1,
                    InterfaceType::Other => 2,
                };
                match type_order(&a.interface_type).cmp(&type_order(&b.interface_type)) {
                    std::cmp::Ordering::Equal => a.name.cmp(&b.name),
                    other => other,
                }
            }
        }
    });

    interfaces
}

/// State for SMART logging
#[derive(Default)]
pub struct SmartLogState {
    /// Whether a SMART log operation is in progress
    pub is_running: Arc<Mutex<bool>>,
    /// Status message to display
    pub status_message: Arc<Mutex<String>>,
    /// Last operation result (device name -> success/error message)
    pub results: Arc<Mutex<Vec<(String, Result<String, String>)>>>,
    /// Selected output directory
    pub output_dir: Arc<Mutex<Option<std::path::PathBuf>>>,
}

impl SmartLogState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Run smartctl on all available drives and save the output
    pub fn run_smart_log(&self, devices: Vec<String>, output_dir: std::path::PathBuf) {
        if *self.is_running.lock().unwrap() {
            return;
        }

        *self.is_running.lock().unwrap() = true;
        *self.status_message.lock().unwrap() = "Running SMART diagnostics...".to_string();
        self.results.lock().unwrap().clear();
        *self.output_dir.lock().unwrap() = Some(output_dir.clone());

        let is_running = Arc::clone(&self.is_running);
        let status_message = Arc::clone(&self.status_message);
        let results = Arc::clone(&self.results);

        thread::spawn(move || {
            let mut log_results = Vec::new();

            *status_message.lock().unwrap() = format!("Running SMART on {} devices...", devices.len());

            // Run smartctl on all devices with a single pkexec call (one password prompt)
            let batch_results = privileged::run_smartctl_batch(&devices);

            // Process results and write files
            for result in batch_results {
                let output_filename = output_dir.join(format!("{}.smartlog", result.device_name));

                match result.output {
                    Ok(content) => {
                        // Write the output to file
                        match std::fs::write(&output_filename, &content) {
                            Ok(_) => {
                                log_results.push((
                                    result.device_name,
                                    Ok(format!("Saved to {}", output_filename.display())),
                                ));
                            }
                            Err(e) => {
                                log_results.push((
                                    result.device_name,
                                    Err(format!("Failed to write file: {}", e)),
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        log_results.push((
                            result.device_name,
                            Err(e),
                        ));
                    }
                }
            }

            *results.lock().unwrap() = log_results;
            *status_message.lock().unwrap() = "SMART logging complete".to_string();
            *is_running.lock().unwrap() = false;
        });
    }
}

impl Clone for SmartLogState {
    fn clone(&self) -> Self {
        Self {
            is_running: Arc::clone(&self.is_running),
            status_message: Arc::clone(&self.status_message),
            results: Arc::clone(&self.results),
            output_dir: Arc::clone(&self.output_dir),
        }
    }
}

/// State for fan/thermal stress test
#[derive(Default)]
pub struct FanTestState {
    /// Child processes running the stress test
    processes: Arc<Mutex<Vec<Child>>>,
    /// Whether the test is currently running
    pub is_running: Arc<Mutex<bool>>,
    /// Number of CPU threads being stressed
    pub thread_count: Arc<Mutex<usize>>,
}

impl FanTestState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start the fan/thermal stress test
    pub fn start(&self) {
        if *self.is_running.lock().unwrap() {
            return;
        }

        // Get number of CPU threads
        let nproc = Command::new("nproc")
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<usize>().ok())
            .unwrap_or(4);

        *self.thread_count.lock().unwrap() = nproc;
        *self.is_running.lock().unwrap() = true;

        let processes = Arc::clone(&self.processes);
        let is_running = Arc::clone(&self.is_running);

        // Spawn stress processes in background
        thread::spawn(move || {
            let mut children = Vec::new();

            for _ in 0..nproc {
                // Spawn 'yes' piped to /dev/null - lightweight CPU stress
                match Command::new("yes")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(child) => children.push(child),
                    Err(_) => {}
                }
            }

            *processes.lock().unwrap() = children;

            // If no processes started, mark as not running
            if processes.lock().unwrap().is_empty() {
                *is_running.lock().unwrap() = false;
            }
        });
    }

    /// Stop the fan/thermal stress test
    pub fn stop(&self) {
        let mut processes = self.processes.lock().unwrap();
        for child in processes.iter_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        processes.clear();
        *self.is_running.lock().unwrap() = false;
        *self.thread_count.lock().unwrap() = 0;
    }
}

impl Clone for FanTestState {
    fn clone(&self) -> Self {
        Self {
            processes: Arc::clone(&self.processes),
            is_running: Arc::clone(&self.is_running),
            thread_count: Arc::clone(&self.thread_count),
        }
    }
}

impl Drop for FanTestState {
    fn drop(&mut self) {
        // Only stop if this is the last reference
        if Arc::strong_count(&self.processes) == 1 {
            self.stop();
        }
    }
}

/// Run a speed test on the specified interface
fn run_speed_test(interface: String, state: SpeedTestState) {
    let is_running = Arc::clone(&state.is_running);
    let progress = Arc::clone(&state.progress);
    let result_mbps = Arc::clone(&state.result_mbps);
    let status = Arc::clone(&state.status);
    let error = Arc::clone(&state.error);

    thread::spawn(move || {
        *is_running.lock().unwrap() = true;
        *progress.lock().unwrap() = 0.0;
        *result_mbps.lock().unwrap() = None;
        *error.lock().unwrap() = None;
        *status.lock().unwrap() = format!("Testing on {}...", interface);

        // Use larger test files for accurate measurements on fast connections
        // 100MB files are better for gigabit+ connections
        let test_urls = [
            // Cloudflare - very fast, supports large downloads
            "https://speed.cloudflare.com/__down?bytes=100000000",
            // Hetzner - fast European servers
            "https://speed.hetzner.de/100MB.bin",
            // Fallback to smaller files if large ones fail
            "https://speed.cloudflare.com/__down?bytes=25000000",
        ];

        let mut success = false;
        let mut final_speed: f64 = 0.0;

        for (i, url) in test_urls.iter().enumerate() {
            *status.lock().unwrap() = format!("Testing on {} (server {}/{})...", interface, i + 1, test_urls.len());
            *progress.lock().unwrap() = (i as f32) / (test_urls.len() as f32) * 0.5;

            // Run curl with interface binding
            // Use write-out to get download speed, time, and size for better diagnostics
            let start = Instant::now();
            let output = Command::new("curl")
                .args([
                    "--interface", &interface,
                    "-o", "/dev/null",
                    "-s",
                    "-w", "%{speed_download}\n%{size_download}\n%{time_total}",
                    "--connect-timeout", "15",
                    "--max-time", "60",
                    "-L",  // Follow redirects
                    url,
                ])
                .output();

            match output {
                Ok(output) if output.status.success() => {
                    let output_str = String::from_utf8_lossy(&output.stdout);
                    let lines: Vec<&str> = output_str.trim().lines().collect();

                    // Parse speed_download (bytes/sec), size_download, time_total
                    if let Some(speed_str) = lines.first() {
                        if let Ok(bytes_per_sec) = speed_str.trim().parse::<f64>() {
                            // For very fast connections, also calculate from size/time as backup
                            let mut mbps = (bytes_per_sec * 8.0) / 1_000_000.0;

                            // If curl reports 0 or very low speed but we have size/time, calculate manually
                            if mbps < 1.0 && lines.len() >= 3 {
                                if let (Ok(size), Ok(time)) = (
                                    lines[1].trim().parse::<f64>(),
                                    lines[2].trim().parse::<f64>(),
                                ) {
                                    if time > 0.0 && size > 0.0 {
                                        let calc_bps = size / time;
                                        let calc_mbps = (calc_bps * 8.0) / 1_000_000.0;
                                        mbps = mbps.max(calc_mbps);
                                    }
                                }
                            }

                            if mbps > 0.1 {
                                final_speed = final_speed.max(mbps);
                                success = true;
                                *progress.lock().unwrap() = 0.5 + ((i as f32 + 1.0) / (test_urls.len() as f32) * 0.5);
                            }
                        }
                    }
                    let elapsed = start.elapsed();
                    // For gigabit connections, even 100MB downloads fast - if we got a good result, we can stop
                    if success && (elapsed > Duration::from_secs(3) || final_speed > 100.0) {
                        break;
                    }
                }
                Ok(output) => {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    if stderr.contains("No such device") || stderr.contains("bind") {
                        *error.lock().unwrap() = Some(format!("Interface {} not available", interface));
                        break;
                    }
                    // Continue to next server on other errors
                }
                Err(e) => {
                    if i == test_urls.len() - 1 && !success {
                        *error.lock().unwrap() = Some(format!("Failed to run curl: {}", e));
                    }
                }
            }
        }

        *progress.lock().unwrap() = 1.0;

        if success {
            *result_mbps.lock().unwrap() = Some(final_speed);
            *status.lock().unwrap() = format!("Complete: {:.1} Mbps on {}", final_speed, interface);
        } else if error.lock().unwrap().is_none() {
            *error.lock().unwrap() = Some("All test servers failed. Check your connection.".to_string());
            *status.lock().unwrap() = "Test failed".to_string();
        } else {
            *status.lock().unwrap() = "Test failed".to_string();
        }

        *is_running.lock().unwrap() = false;
    });
}

/// Render the utilities tab
pub fn render_utilities_tab(
    ui: &mut Ui,
    pixel_test: &mut PixelTestState,
    wifi_state: &mut WifiState,
    speed_test: &mut SpeedTestState,
    fan_test: &mut FanTestState,
    smart_log: &mut SmartLogState,
    info: &SystemInfo,
    audio_testing: &mut Option<AudioTesting>,
    config: &Config,
) {
    ui.heading("Utilities");
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(10.0);

        // WiFi Connection Section
        if !config.wifi.networks.is_empty() {
            render_wifi_connection(ui, wifi_state, config);
            ui.add_space(config.spacing.section_spacing);
        }

        // Speed Test Section
        render_speed_test(ui, speed_test, config);

        ui.add_space(config.spacing.section_spacing);

        // Fan/Thermal Test Section
        render_fan_test(ui, fan_test, config);

        ui.add_space(config.spacing.section_spacing);

        // Display Tools Section
        render_display_tools(ui, pixel_test, config);

        ui.add_space(config.spacing.section_spacing);

        // Audio Input Devices Section
        render_audio_input_devices(ui, info, audio_testing, config);

        ui.add_space(config.spacing.section_spacing);

        // Audio Output Devices Section
        render_audio_output_devices(ui, info, audio_testing, config);

        ui.add_space(config.spacing.section_spacing);

        // SMART Logging Section
        render_smart_logging(ui, smart_log, info, config);
    });
}

/// Render SMART logging section
fn render_smart_logging(
    ui: &mut Ui,
    smart_log: &mut SmartLogState,
    info: &SystemInfo,
    _config: &Config,
) {
    ui.heading("💾 SMART Logging");
    ui.separator();

    if info.storage_devices.is_empty() {
        ui.label("No storage devices detected.");
        return;
    }

    ui.label("Run SMART diagnostics on storage devices and save to .smartlog files.");
    ui.add_space(5.0);

    // Show available devices
    ui.label("Available devices:");
    for device in &info.storage_devices {
        ui.horizontal(|ui| {
            ui.label(format!("  • {} - {} ({})", device.name, device.model, device.size));
        });
    }

    ui.add_space(10.0);

    let is_running = *smart_log.is_running.lock().unwrap();

    if is_running {
        ui.horizontal(|ui| {
            ui.spinner();
            let status = smart_log.status_message.lock().unwrap().clone();
            ui.label(status);
        });
    } else {
        if ui.button("▶ Run SMART Logging").clicked() {
            // Open directory picker
            if let Some(dir) = rfd::FileDialog::new()
                .set_title("Select directory to save SMART logs")
                .pick_folder()
            {
                let device_names: Vec<String> = info
                    .storage_devices
                    .iter()
                    .map(|d| d.name.clone())
                    .collect();
                smart_log.run_smart_log(device_names, dir);
            }
        }
    }

    // Show results
    let results = smart_log.results.lock().unwrap();
    if !results.is_empty() {
        ui.add_space(10.0);
        ui.label("Results:");
        for (device, result) in results.iter() {
            ui.horizontal(|ui| {
                match result {
                    Ok(msg) => {
                        ui.label(egui::RichText::new("✓").color(Color32::GREEN));
                        ui.label(format!("{}: {}", device, msg));
                    }
                    Err(msg) => {
                        ui.label(egui::RichText::new("✗").color(Color32::RED));
                        ui.label(format!("{}: {}", device, msg));
                    }
                }
            });
        }
    }
}

/// Render fan/thermal stress test section
fn render_fan_test(ui: &mut Ui, fan_test: &mut FanTestState, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("Fan / Thermal Test")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.add_space(5.0);

        let is_running = *fan_test.is_running.lock().unwrap();
        let thread_count = *fan_test.thread_count.lock().unwrap();

        ui.horizontal(|ui| {
            if is_running {
                if ui.button("⏹ Stop Stress Test").clicked() {
                    fan_test.stop();
                }
                ui.spinner();
                ui.label(
                    egui::RichText::new(format!("Stressing {} CPU threads...", thread_count))
                        .color(parse_color(&config.theme.warning_color)),
                );
            } else {
                if ui.button("▶ Start Stress Test").clicked() {
                    fan_test.start();
                }
                ui.label("CPU stress test to ramp up fans");
            }
        });

        if is_running {
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("⚠ CPU under full load - monitor temperatures in the Monitor tab")
                    .small()
                    .color(parse_color(&config.theme.warning_color)),
            );
        }

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("Generates CPU load to test fan response and thermal performance")
                .small()
                .color(Color32::GRAY),
        );
    });
}

/// Render speed test section
fn render_speed_test(ui: &mut Ui, speed_test: &mut SpeedTestState, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("Internet Speed Test")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.add_space(5.0);

        let is_running = *speed_test.is_running.lock().unwrap();

        // Interface selection
        ui.horizontal(|ui| {
            ui.label("Interface:");

            let selected_name = speed_test
                .selected()
                .map(|i| format!("{} {}", i.interface_type.icon(), i.name))
                .unwrap_or_else(|| "None".to_string());

            egui::ComboBox::from_id_salt("speed_test_interface")
                .selected_text(&selected_name)
                .show_ui(ui, |ui| {
                    for (idx, iface) in speed_test.interfaces.iter().enumerate() {
                        let label = format!(
                            "{} {} {}",
                            iface.interface_type.icon(),
                            iface.name,
                            if iface.is_up { "(up)" } else { "(down)" }
                        );
                        let is_selected = speed_test.selected_interface == idx;
                        if ui.selectable_label(is_selected, &label).clicked() {
                            speed_test.selected_interface = idx;
                        }
                    }
                });

            if ui.button("🔄").on_hover_text("Refresh interfaces").clicked() {
                speed_test.refresh_interfaces();
            }
        });

        ui.add_space(5.0);

        // Start button and progress
        ui.horizontal(|ui| {
            let can_start = !is_running && speed_test.selected().map(|i| i.is_up).unwrap_or(false);

            if ui
                .add_enabled(can_start, egui::Button::new("▶ Start Speed Test"))
                .clicked()
            {
                if let Some(iface) = speed_test.selected() {
                    run_speed_test(iface.name.clone(), speed_test.clone());
                }
            }

            if is_running {
                ui.spinner();
            }
        });

        // Progress bar
        if is_running {
            let progress = *speed_test.progress.lock().unwrap();
            ui.add(
                egui::ProgressBar::new(progress)
                    .text(format!("{:.0}%", progress * 100.0))
                    .animate(true),
            );
        }

        // Status/Result
        let status = speed_test.status.lock().unwrap().clone();
        let error = speed_test.error.lock().unwrap().clone();
        let result = *speed_test.result_mbps.lock().unwrap();

        if let Some(err) = error {
            ui.label(
                egui::RichText::new(format!("✗ {}", err))
                    .color(parse_color(&config.theme.warning_color)),
            );
        } else if let Some(mbps) = result {
            let color = if mbps >= 100.0 {
                parse_color(&config.theme.success_color)
            } else if mbps >= 25.0 {
                Color32::from_rgb(255, 200, 0) // Yellow
            } else {
                parse_color(&config.theme.warning_color)
            };

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Result:").strong());
                ui.label(
                    egui::RichText::new(format!("{:.1} Mbps", mbps))
                        .color(color)
                        .strong()
                        .size(16.0),
                );
            });
        } else if !status.is_empty() && status != "Ready" {
            ui.label(&status);
        }

        // Help text
        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("Tests download speed on the selected network interface")
                .small()
                .color(Color32::GRAY),
        );
    });
}

/// Render WiFi connection section
fn render_wifi_connection(ui: &mut Ui, wifi_state: &mut WifiState, config: &Config) {
    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("WiFi Connection")
                .size(config.font_sizes.subheading)
                .color(parse_color(&config.theme.heading_color))
                .strong(),
        );
        ui.add_space(5.0);

        // Show status message if any
        if let Some(message) = &wifi_state.status_message {
            let color = if wifi_state.last_success == Some(true) {
                parse_color(&config.theme.success_color)
            } else if wifi_state.last_success == Some(false) {
                parse_color(&config.theme.warning_color)
            } else {
                Color32::GRAY
            };

            ui.label(egui::RichText::new(message).color(color));
            ui.add_space(5.0);
        }

        // List predefined networks with connect buttons
        for network in &config.wifi.networks {
            ui.horizontal(|ui| {
                let button_text = format!("📶 Connect to \"{}\"", network.ssid);
                if ui.button(button_text).clicked() {
                    // Attempt to connect using nmcli
                    let result = connect_to_wifi(&network.ssid, &network.password, network.hidden);
                    match result {
                        Ok(output) => {
                            if output.contains("successfully activated") {
                                wifi_state.status_message = Some(format!(
                                    "✓ Successfully connected to \"{}\"",
                                    network.ssid
                                ));
                                wifi_state.last_success = Some(true);
                            } else {
                                wifi_state.status_message = Some(format!(
                                    "Connected to \"{}\": {}",
                                    network.ssid,
                                    output.lines().next().unwrap_or("OK")
                                ));
                                wifi_state.last_success = Some(true);
                            }
                        }
                        Err(e) => {
                            wifi_state.status_message = Some(format!(
                                "✗ Failed to connect to \"{}\": {}",
                                network.ssid, e
                            ));
                            wifi_state.last_success = Some(false);
                        }
                    }
                }

                if network.hidden {
                    ui.label(
                        egui::RichText::new("(hidden)")
                            .small()
                            .color(Color32::GRAY),
                    );
                }
            });
        }

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("Networks are configured in config.toml under [wifi]")
                .small()
                .color(Color32::GRAY),
        );
    });
}

/// Connect to a WiFi network using nmcli
fn connect_to_wifi(ssid: &str, password: &str, hidden: bool) -> Result<String, String> {
    // First, check if we're already connected to this network
    let status = Command::new("nmcli")
        .args(["-t", "-f", "ACTIVE,SSID", "dev", "wifi"])
        .output()
        .map_err(|e| format!("Failed to run nmcli: {}", e))?;

    let status_output = String::from_utf8_lossy(&status.stdout);
    for line in status_output.lines() {
        if line.starts_with("yes:") && line.ends_with(ssid) {
            return Ok(format!("Already connected to \"{}\"", ssid));
        }
    }

    // Try to connect
    let mut args = vec!["dev", "wifi", "connect", ssid];

    if !password.is_empty() {
        args.push("password");
        args.push(password);
    }

    if hidden {
        args.push("hidden");
        args.push("yes");
    }

    let output = Command::new("nmcli")
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to run nmcli: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        Err(format!(
            "{}{}",
            stdout.trim(),
            if stderr.is_empty() {
                String::new()
            } else {
                format!(" ({})", stderr.trim())
            }
        ))
    }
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
    let screen_rect = ctx.viewport_rect();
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
