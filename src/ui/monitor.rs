//! UI for the monitor tab.

use crate::monitor::MonitorState;
use eframe::egui;
use egui_extras::{Column, TableBuilder};

pub fn render_monitor_tab(ui: &mut egui::Ui, state: &mut MonitorState) {
    ui.horizontal(|ui| {
        ui.label("Monitoring real-time system metrics.");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("🔄 Reset Min/Max/Avg").clicked() {
                state.reset_historical();
            }
        });
    });
    ui.add_space(10.0);

    // Get available height for the table to fill the remaining space
    let available_height = ui.available_height();

    let table = TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::auto())
        .column(Column::auto())
        .column(Column::auto())
        .column(Column::auto())
        .column(Column::auto())
        .column(Column::auto())
        .min_scrolled_height(0.0)
        .max_scroll_height(available_height)
        .sense(egui::Sense::click());

    table
        .header(20.0, |mut header| {
            header.col(|ui| {
                ui.strong("Device");
            });
            header.col(|ui| {
                ui.strong("Metric");
            });
            header.col(|ui| {
                ui.strong("Current");
            });
            header.col(|ui| {
                ui.strong("Min");
            });
            header.col(|ui| {
                ui.strong("Max");
            });
            header.col(|ui| {
                ui.strong("Avg");
            });
        })
        .body(|mut body| {
            render_temperature_rows(&mut body, state);
            render_cpu_rows(&mut body, state);
            render_gpu_rows(&mut body, state);
            render_fan_rows(&mut body, state);
        });
}

fn render_cpu_rows(body: &mut egui_extras::TableBody, state: &MonitorState) {
    // Memory
    body.row(30.0, |mut row| {
        row.col(|ui| {
            ui.label("CPU");
        });
        row.col(|ui| {
            ui.label("Memory");
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2} GB", state.cpu.memory_used_gb));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", state.historical_cpu_mem.min));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", state.historical_cpu_mem.max));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", state.historical_cpu_mem.avg));
            });
        });
    });

    // Power - always show row, with helpful message if unavailable
    body.row(30.0, |mut row| {
        row.col(|ui| {
            ui.label("CPU");
        });
        row.col(|ui| {
            ui.label("Power");
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(power) = state.cpu.power_usage_w {
                    ui.label(format!("{:.1}W", power));
                } else {
                    ui.label("N/A (RAPL permission)");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if state.historical_cpu_power.max > 0.0 {
                    ui.label(format!("{:.1}", state.historical_cpu_power.min));
                } else {
                    ui.label("-");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if state.historical_cpu_power.max > 0.0 {
                    ui.label(format!("{:.1}", state.historical_cpu_power.max));
                } else {
                    ui.label("-");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if state.historical_cpu_power.max > 0.0 {
                    ui.label(format!("{:.1}", state.historical_cpu_power.avg));
                } else {
                    ui.label("-");
                }
            });
        });
    });

    // Per-core Clock Speeds
    for core in &state.cpu.cores {
        let stats = state.historical_cpu_clock.get(&core.name);
        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(&core.name);
            });
            row.col(|ui| {
                ui.label("Clock");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.0} MHz", core.clock_speed_mhz));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.min));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.max));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.avg));
                    } else {
                        ui.label("-");
                    }
                });
            });
        });
    }
}

fn render_gpu_rows(body: &mut egui_extras::TableBody, state: &MonitorState) {
    if state.gpus.is_empty() {
        return;
    }
    for gpu in &state.gpus {
        // Memory
        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(gpu.name.clone());
            });
            row.col(|ui| {
                ui.label("Memory");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.0} MB", gpu.memory_used_mb));
                });
            });
            if let Some(stats) = state.historical_gpu_mem.get(&gpu.name) {
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.0}", stats.min));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.0}", stats.max));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.0}", stats.avg));
                    });
                });
            }
        });
        // Temperature
        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(gpu.name.clone());
            });
            row.col(|ui| {
                ui.label("Temperature");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.1}°C", gpu.temperature_c));
                });
            });
            if let Some(stats) = state.historical_gpu_temp.get(&gpu.name) {
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.min));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.max));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.avg));
                    });
                });
            }
        });
        // Power
        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(gpu.name.clone());
            });
            row.col(|ui| {
                ui.label("Power");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.1}W", gpu.power_draw_w));
                });
            });
            if let Some(stats) = state.historical_gpu_power.get(&gpu.name) {
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.min));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.max));
                    });
                });
                row.col(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{:.1}", stats.avg));
                    });
                });
            }
        });
    }
}

fn render_fan_rows(body: &mut egui_extras::TableBody, state: &MonitorState) {
    if state.fans.is_empty() {
        return;
    }
    for (i, fan) in state.fans.iter().enumerate() {
        // Use fan.id as the unique key (matches model.rs)
        // Display as "Fan 01", "Fan 02", etc.
        let display_label = format!("Fan {:02}", i + 1);
        let stats = state.historical_fan_rpm.get(&fan.id);

        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(&display_label);
            });
            row.col(|ui| {
                ui.label("RPM");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(rpm) = fan.rpm {
                        ui.label(rpm.to_string());
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.min));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.max));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.0}", stats.avg));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
        });
    }
}

fn render_temperature_rows(body: &mut egui_extras::TableBody, state: &MonitorState) {
    if state.temperatures.is_empty() {
        return;
    }
    for temp in &state.temperatures {
        let stats = state.historical_temp.get(&temp.sensor_name);
        body.row(30.0, |mut row| {
            row.col(|ui| {
                ui.label(temp.sensor_name.clone());
            });
            row.col(|ui| {
                ui.label("Temperature");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let color = temp_color(temp.temperature, temp.high, temp.critical);
                    ui.colored_label(color, format_temp(temp.temperature));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.1}°C", stats.min));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.1}°C", stats.max));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(stats) = stats {
                        ui.label(format!("{:.1}°C", stats.avg));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
        });
    }
}


/// Get temperature color based on thresholds
pub fn temp_color(temp: f32, high: Option<f32>, critical: Option<f32>) -> egui::Color32 {
    // Default thresholds if not provided
    let high_thresh = high.unwrap_or(80.0);
    let crit_thresh = critical.unwrap_or(95.0);

    if temp >= crit_thresh {
        egui::Color32::from_rgb(255, 0, 0) // Red - critical
    } else if temp >= high_thresh {
        egui::Color32::from_rgb(255, 165, 0) // Orange - high
    } else if temp >= high_thresh * 0.8 {
        egui::Color32::from_rgb(255, 255, 0) // Yellow - warm
    } else {
        egui::Color32::from_rgb(0, 200, 0) // Green - normal
    }
}

/// Format temperature for display
pub fn format_temp(temp: f32) -> String {
    format!("{:.1}°C", temp)
}
