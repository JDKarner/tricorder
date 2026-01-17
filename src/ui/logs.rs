//! UI for the Logs tab.
//!
//! Displays hardware errors from journalctl with filtering and auto-scroll.

use crate::monitor::{ErrorPriority, HardwareError};
use eframe::egui::{self, Color32, RichText, ScrollArea, Ui};

/// State for the Logs tab
#[derive(Debug, Clone)]
pub struct LogsState {
    /// List of hardware errors
    pub errors: Vec<HardwareError>,
    /// Whether to auto-scroll to the bottom
    pub autoscroll: bool,
    /// Minimum priority level to display
    pub min_priority: ErrorPriority,
    /// Whether to filter for hardware-only errors
    pub hardware_only: bool,
}

impl Default for LogsState {
    fn default() -> Self {
        Self {
            errors: Vec::new(),
            autoscroll: true,
            min_priority: ErrorPriority::Warning,
            hardware_only: true,
        }
    }
}

impl LogsState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get filtered errors based on current settings
    pub fn filtered_errors(&self) -> Vec<&HardwareError> {
        let min_priority_num = self.min_priority.to_journal_priority();
        self.errors
            .iter()
            .filter(|e| e.priority.to_journal_priority() <= min_priority_num)
            .collect()
    }

    /// Clear all errors
    pub fn clear(&mut self) {
        self.errors.clear();
    }

    /// Add an error to the log
    #[allow(dead_code)]
    pub fn add_error(&mut self, error: HardwareError) {
        // Keep max 1000 entries
        if self.errors.len() >= 1000 {
            self.errors.remove(0);
        }
        self.errors.push(error);
    }
}

/// Render the logs tab
pub fn render_logs_tab(ui: &mut Ui, state: &mut LogsState) {
    ui.heading("Hardware Error Log");
    ui.separator();

    // Controls row
    ui.horizontal(|ui| {
        // Auto-scroll toggle
        ui.checkbox(&mut state.autoscroll, "Auto-scroll");

        ui.separator();

        // Priority filter
        ui.label("Min Priority:");
        egui::ComboBox::from_id_source("logs_priority_filter")
            .selected_text(state.min_priority.name())
            .show_ui(ui, |ui: &mut Ui| {
                let priorities = [
                    ErrorPriority::Emergency,
                    ErrorPriority::Alert,
                    ErrorPriority::Critical,
                    ErrorPriority::Error,
                    ErrorPriority::Warning,
                    ErrorPriority::Notice,
                    ErrorPriority::Info,
                ];
                for priority in priorities {
                    ui.selectable_value(&mut state.min_priority, priority, priority.name());
                }
            });

        ui.separator();

        // Hardware filter toggle
        ui.checkbox(&mut state.hardware_only, "Hardware only");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("🗑 Clear").clicked() {
                state.clear();
            }

            // Error count
            let count = state.filtered_errors().len();
            ui.label(format!("{} entries", count));
        });
    });

    ui.separator();

    // Error list
    let errors = state.filtered_errors();

    if errors.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.label(
                RichText::new("No hardware errors detected")
                    .color(Color32::from_rgb(100, 200, 100))
                    .size(16.0),
            );
            ui.add_space(5.0);
            ui.label(
                RichText::new("Errors will appear here as they are logged by the system")
                    .color(Color32::GRAY)
                    .italics(),
            );
            ui.add_space(20.0);
        });
    } else {
        let scroll_area = ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(state.autoscroll);

        scroll_area.show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            for error in &errors {
                render_error_entry(ui, error);
            }
        });
    }
}

/// Render a single error entry
fn render_error_entry(ui: &mut Ui, error: &HardwareError) {
    let frame = egui::Frame::default()
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .fill(Color32::from_rgb(30, 30, 35))
        .rounding(4.0);

    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            // Timestamp
            let time_str = error.timestamp.format("%H:%M:%S").to_string();
            ui.label(
                RichText::new(time_str)
                    .color(Color32::from_rgb(150, 150, 150))
                    .monospace(),
            );

            // Priority badge
            let priority_color = error.priority.color();
            let priority_frame = egui::Frame::default()
                .inner_margin(egui::Margin::symmetric(4.0, 1.0))
                .fill(priority_color.gamma_multiply(0.3))
                .stroke(egui::Stroke::new(1.0, priority_color))
                .rounding(3.0);

            priority_frame.show(ui, |ui| {
                ui.label(
                    RichText::new(error.priority.name())
                        .color(priority_color)
                        .small()
                        .strong(),
                );
            });

            // Source
            ui.label(
                RichText::new(format!("[{}]", error.source))
                    .color(Color32::from_rgb(100, 180, 255))
                    .small(),
            );
        });

        // Message (may wrap to next line)
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&error.message).color(Color32::WHITE));
        });
    });

    ui.add_space(2.0);
}

/// Render a compact error summary (for status bar or header)
#[allow(dead_code)]
pub fn render_summary(state: &LogsState, ui: &mut Ui) {
    let errors = state.filtered_errors();

    if errors.is_empty() {
        ui.label(
            RichText::new("✓ No errors")
                .color(Color32::from_rgb(100, 200, 100))
                .small(),
        );
        return;
    }

    // Count by priority
    let mut critical_count = 0;
    let mut error_count = 0;
    let mut warning_count = 0;

    for error in &errors {
        match error.priority {
            ErrorPriority::Emergency | ErrorPriority::Alert | ErrorPriority::Critical => {
                critical_count += 1;
            }
            ErrorPriority::Error => {
                error_count += 1;
            }
            ErrorPriority::Warning => {
                warning_count += 1;
            }
            _ => {}
        }
    }

    ui.horizontal(|ui| {
        if critical_count > 0 {
            ui.label(
                RichText::new(format!("⚠ {} critical", critical_count))
                    .color(Color32::from_rgb(255, 50, 50))
                    .small()
                    .strong(),
            );
        }

        if error_count > 0 {
            ui.label(
                RichText::new(format!("✗ {} errors", error_count))
                    .color(Color32::from_rgb(255, 100, 100))
                    .small(),
            );
        }

        if warning_count > 0 {
            ui.label(
                RichText::new(format!("⚡ {} warnings", warning_count))
                    .color(Color32::from_rgb(255, 200, 0))
                    .small(),
            );
        }
    });
}
