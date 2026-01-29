//! UI for the monitor tab.

use crate::monitor::{MonitorState, PcieDeviceInfo, PollingRate};
use eframe::egui;
use egui_extras::{Column, TableBuilder};

pub fn render_monitor_tab(ui: &mut egui::Ui, state: &mut MonitorState) {
    ui.horizontal(|ui| {
        ui.label("Monitoring real-time system metrics.");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("🔄 Reset Min/Max/Avg").clicked() {
                state.reset_historical();
            }

            ui.add_space(10.0);

            // Polling rate toggle
            ui.label("Polling:");
            let fast_selected = state.polling_rate == PollingRate::Fast;
            let regular_selected = state.polling_rate == PollingRate::Regular;
            if ui.selectable_label(fast_selected, "Fast (0.1s)").clicked() {
                state.polling_rate = PollingRate::Fast;
            }
            if ui.selectable_label(regular_selected, "Regular (1s)").clicked() {
                state.polling_rate = PollingRate::Regular;
            }

            ui.add_space(10.0);

            // Logging controls
            if state.logging_active {
                if ui.small_button("⏹ Stop Logging").clicked() {
                    state.stop_logging();
                }
                ui.label(format!("📊 {} entries", state.log_entries.len()));
            } else {
                if ui.small_button("▶ Start Logging").clicked() {
                    state.start_logging();
                }
            }

            ui.add_space(10.0);

            // Save CSV button (only show if we have log entries)
            if !state.log_entries.is_empty() {
                if ui.small_button("💾 Save CSV").clicked() {
                    let csv_content = state.export_csv();
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("CSV", &["csv"])
                        .set_file_name("tricorder_log.csv")
                        .save_file()
                    {
                        if let Err(e) = std::fs::write(&path, csv_content) {
                            eprintln!("Failed to save CSV: {}", e);
                        }
                    }
                }
            }
        });
    });

    // Hint for shift-select
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("💡 Tip: Shift+click checkboxes to select a range").small().weak());
    });

    ui.add_space(5.0);

    // PCIe Link Status Section
    if !state.pcie_devices.is_empty() {
        render_pcie_status(ui, &state.pcie_devices);
        ui.add_space(5.0);
    }

    // Build all row keys upfront for shift-select functionality
    let all_row_keys = state.build_row_keys();

    // Check if shift is held
    let shift_held = ui.input(|i| i.modifiers.shift);

    // Get available height for the table to fill the remaining space
    let available_height = ui.available_height();

    let table = TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::auto().at_least(30.0)) // Checkbox column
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
                ui.strong("Log");
            });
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
            let mut row_index = 0usize;
            render_temperature_rows(&mut body, state, &all_row_keys, &mut row_index, shift_held);
            render_cpu_rows(&mut body, state, &all_row_keys, &mut row_index, shift_held);
            render_gpu_rows(&mut body, state, &all_row_keys, &mut row_index, shift_held);
            render_disk_rows(&mut body, state, &all_row_keys, &mut row_index, shift_held);
            render_fan_rows(&mut body, state, &all_row_keys, &mut row_index, shift_held);
        });
}

fn render_cpu_rows(
    body: &mut egui_extras::TableBody,
    state: &mut MonitorState,
    all_row_keys: &[String],
    row_index: &mut usize,
    shift_held: bool,
) {
    // Memory
    let mem_key = "CPU|Memory".to_string();
    let mem_logged = state.is_row_logged(&mem_key);
    let mem_row_index = *row_index;
    *row_index += 1;

    let mem_used = state.cpu.memory_used_gb;
    let mem_stats = (state.historical_cpu_mem.min, state.historical_cpu_mem.max, state.historical_cpu_mem.avg);

    body.row(30.0, |mut row| {
        row.col(|ui| {
            let mut checked = mem_logged;
            if ui.checkbox(&mut checked, "").clicked() {
                state.handle_row_click(mem_row_index, &mem_key, all_row_keys, shift_held);
            }
        });
        row.col(|ui| {
            ui.label("CPU");
        });
        row.col(|ui| {
            ui.label("Memory");
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2} GB", mem_used));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", mem_stats.0));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", mem_stats.1));
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{:.2}", mem_stats.2));
            });
        });
    });

    // Power - always show row, with helpful message if unavailable
    let power_key = "CPU|Power".to_string();
    let power_logged = state.is_row_logged(&power_key);
    let power_row_index = *row_index;
    *row_index += 1;

    let power_usage = state.cpu.power_usage_w;
    let power_stats = (
        state.historical_cpu_power.min,
        state.historical_cpu_power.max,
        state.historical_cpu_power.avg,
    );

    body.row(30.0, |mut row| {
        row.col(|ui| {
            let mut checked = power_logged;
            if ui.checkbox(&mut checked, "").clicked() {
                state.handle_row_click(power_row_index, &power_key, all_row_keys, shift_held);
            }
        });
        row.col(|ui| {
            ui.label("CPU");
        });
        row.col(|ui| {
            ui.label("Power");
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(power) = power_usage {
                    ui.label(format!("{:.1}W", power));
                } else {
                    ui.label("N/A (RAPL permission)");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if power_stats.1 > 0.0 {
                    ui.label(format!("{:.1}", power_stats.0));
                } else {
                    ui.label("-");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if power_stats.1 > 0.0 {
                    ui.label(format!("{:.1}", power_stats.1));
                } else {
                    ui.label("-");
                }
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if power_stats.1 > 0.0 {
                    ui.label(format!("{:.1}", power_stats.2));
                } else {
                    ui.label("-");
                }
            });
        });
    });

    // Cumulative Energy consumption in kWh
    let energy_key = "CPU|Energy".to_string();
    let energy_logged = state.is_row_logged(&energy_key);
    let energy_row_index = *row_index;
    *row_index += 1;

    let energy_kwh = state.cpu_energy_kwh;
    let has_power_data = state.cpu.power_usage_w.is_some();

    body.row(30.0, |mut row| {
        row.col(|ui| {
            let mut checked = energy_logged;
            if ui.checkbox(&mut checked, "").clicked() {
                state.handle_row_click(energy_row_index, &energy_key, all_row_keys, shift_held);
            }
        });
        row.col(|ui| {
            ui.label("CPU");
        });
        row.col(|ui| {
            ui.label("Energy");
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if has_power_data {
                    ui.label(format!("{:.6} kWh", energy_kwh));
                } else {
                    ui.label("N/A (RAPL permission)");
                }
            });
        });
        // Min/Max/Avg columns are not applicable for cumulative energy
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("-");
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("-");
            });
        });
        row.col(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("-");
            });
        });
    });

    // Per-core Clock Speeds
    // Collect core data first to avoid borrow issues
    let cores: Vec<_> = state.cpu.cores.iter().map(|c| (c.name.clone(), c.clock_speed_mhz)).collect();
    let clock_stats: Vec<_> = cores.iter().map(|(name, _)| {
        state.historical_cpu_clock.get(name).cloned()
    }).collect();

    for (i, (core_name, clock_speed)) in cores.iter().enumerate() {
        let clock_key = format!("{}|Clock", core_name);
        let clock_logged = state.is_row_logged(&clock_key);
        let current_row_index = *row_index;
        *row_index += 1;

        let stats = clock_stats[i].clone();

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = clock_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(current_row_index, &clock_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(core_name);
            });
            row.col(|ui| {
                ui.label("Clock");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.0} MHz", clock_speed));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.min));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.max));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.avg));
                    } else {
                        ui.label("-");
                    }
                });
            });
        });
    }
}

fn render_gpu_rows(
    body: &mut egui_extras::TableBody,
    state: &mut MonitorState,
    all_row_keys: &[String],
    row_index: &mut usize,
    shift_held: bool,
) {
    if state.gpus.is_empty() {
        return;
    }

    // Collect GPU data to avoid borrow issues
    let gpus: Vec<_> = state.gpus.iter().map(|g| {
        (g.name.clone(), g.memory_used_mb, g.temperature_c, g.power_draw_w)
    }).collect();

    let gpu_stats: Vec<_> = gpus.iter().map(|(name, _, _, _)| {
        (
            state.historical_gpu_mem.get(name).cloned(),
            state.historical_gpu_temp.get(name).cloned(),
            state.historical_gpu_power.get(name).cloned(),
            state.gpu_energy_kwh.get(name).copied().unwrap_or(0.0),
        )
    }).collect();

    for (i, (gpu_name, memory_used_mb, temperature_c, power_draw_w)) in gpus.iter().enumerate() {
        let (mem_stats, temp_stats, power_stats, energy_kwh) = gpu_stats[i].clone();

        // Memory
        let mem_key = format!("{}|Memory", gpu_name);
        let mem_logged = state.is_row_logged(&mem_key);
        let mem_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = mem_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(mem_row_index, &mem_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(gpu_name);
            });
            row.col(|ui| {
                ui.label("Memory");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.0} MB", memory_used_mb));
                });
            });
            if let Some(ref stats) = mem_stats {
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
        let temp_key = format!("{}|Temperature", gpu_name);
        let temp_logged = state.is_row_logged(&temp_key);
        let temp_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = temp_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(temp_row_index, &temp_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(gpu_name);
            });
            row.col(|ui| {
                ui.label("Temperature");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.1}°C", temperature_c));
                });
            });
            if let Some(ref stats) = temp_stats {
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
        let power_key = format!("{}|Power", gpu_name);
        let power_logged = state.is_row_logged(&power_key);
        let power_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = power_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(power_row_index, &power_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(gpu_name);
            });
            row.col(|ui| {
                ui.label("Power");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.1}W", power_draw_w));
                });
            });
            if let Some(ref stats) = power_stats {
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

        // Energy (cumulative kWh)
        let energy_key = format!("{}|Energy", gpu_name);
        let energy_logged = state.is_row_logged(&energy_key);
        let energy_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = energy_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(energy_row_index, &energy_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(gpu_name);
            });
            row.col(|ui| {
                ui.label("Energy");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.6} kWh", energy_kwh));
                });
            });
            // Min/Max/Avg columns are not applicable for cumulative energy
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("-");
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("-");
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("-");
                });
            });
        });
    }
}

fn render_disk_rows(
    body: &mut egui_extras::TableBody,
    state: &mut MonitorState,
    all_row_keys: &[String],
    row_index: &mut usize,
    shift_held: bool,
) {
    if state.disks.is_empty() {
        return;
    }

    // Collect disk data to avoid borrow issues
    let disks: Vec<_> = state.disks.iter().map(|d| {
        (d.name.clone(), d.read_throughput_mb_s, d.write_throughput_mb_s)
    }).collect();

    let disk_stats: Vec<_> = disks.iter().map(|(name, _, _)| {
        (
            state.historical_disk_read.get(name).cloned(),
            state.historical_disk_write.get(name).cloned(),
        )
    }).collect();

    for (i, (disk_name, read_throughput, write_throughput)) in disks.iter().enumerate() {
        let (read_stats, write_stats) = disk_stats[i].clone();

        // Read throughput row
        let read_key = format!("{}|Read", disk_name);
        let read_logged = state.is_row_logged(&read_key);
        let read_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = read_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(read_row_index, &read_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(disk_name);
            });
            row.col(|ui| {
                ui.label("Read");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.2} MB/s", read_throughput));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = read_stats {
                        ui.label(format!("{:.2}", s.min));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = read_stats {
                        ui.label(format!("{:.2}", s.max));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = read_stats {
                        ui.label(format!("{:.2}", s.avg));
                    } else {
                        ui.label("-");
                    }
                });
            });
        });

        // Write throughput row
        let write_key = format!("{}|Write", disk_name);
        let write_logged = state.is_row_logged(&write_key);
        let write_row_index = *row_index;
        *row_index += 1;

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = write_logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(write_row_index, &write_key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(disk_name);
            });
            row.col(|ui| {
                ui.label("Write");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:.2} MB/s", write_throughput));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = write_stats {
                        ui.label(format!("{:.2}", s.min));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = write_stats {
                        ui.label(format!("{:.2}", s.max));
                    } else {
                        ui.label("-");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = write_stats {
                        ui.label(format!("{:.2}", s.avg));
                    } else {
                        ui.label("-");
                    }
                });
            });
        });
    }
}

fn render_fan_rows(
    body: &mut egui_extras::TableBody,
    state: &mut MonitorState,
    all_row_keys: &[String],
    row_index: &mut usize,
    shift_held: bool,
) {
    if state.fans.is_empty() {
        return;
    }

    // Collect fan data to avoid borrow issues
    let fans: Vec<_> = state.fans.iter().enumerate().map(|(i, f)| {
        (i, f.id.clone(), f.rpm)
    }).collect();

    let fan_stats: Vec<_> = fans.iter().map(|(_, fan_id, _)| {
        state.historical_fan_rpm.get(fan_id).cloned()
    }).collect();

    for (idx, (i, _fan_id, rpm)) in fans.iter().enumerate() {
        let display_label = format!("Fan {:02}", i + 1);
        let key = format!("Fan {:02}|RPM", i + 1);
        let logged = state.is_row_logged(&key);
        let current_row_index = *row_index;
        *row_index += 1;

        let stats = fan_stats[idx].clone();

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(current_row_index, &key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(&display_label);
            });
            row.col(|ui| {
                ui.label("RPM");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(rpm) = rpm {
                        ui.label(rpm.to_string());
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.min));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.max));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.0}", s.avg));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
        });
    }
}

fn render_temperature_rows(
    body: &mut egui_extras::TableBody,
    state: &mut MonitorState,
    all_row_keys: &[String],
    row_index: &mut usize,
    shift_held: bool,
) {
    if state.temperatures.is_empty() {
        return;
    }

    // Collect temperature data to avoid borrow issues
    let temps: Vec<_> = state.temperatures.iter().map(|t| {
        (t.sensor_name.clone(), t.temperature, t.high, t.critical)
    }).collect();

    let temp_stats: Vec<_> = temps.iter().map(|(name, _, _, _)| {
        state.historical_temp.get(name).cloned()
    }).collect();

    for (i, (sensor_name, temperature, high, critical)) in temps.iter().enumerate() {
        let key = format!("{}|Temperature", sensor_name);
        let logged = state.is_row_logged(&key);
        let current_row_index = *row_index;
        *row_index += 1;

        let stats = temp_stats[i].clone();

        body.row(30.0, |mut row| {
            row.col(|ui| {
                let mut checked = logged;
                if ui.checkbox(&mut checked, "").clicked() {
                    state.handle_row_click(current_row_index, &key, all_row_keys, shift_held);
                }
            });
            row.col(|ui| {
                ui.label(sensor_name);
            });
            row.col(|ui| {
                ui.label("Temperature");
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let color = temp_color(*temperature, *high, *critical);
                    ui.colored_label(color, format_temp(*temperature));
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.1}°C", s.min));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.1}°C", s.max));
                    } else {
                        ui.label("N/A");
                    }
                });
            });
            row.col(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref s) = stats {
                        ui.label(format!("{:.1}°C", s.avg));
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

/// Render PCIe device link status section
fn render_pcie_status(ui: &mut egui::Ui, devices: &[PcieDeviceInfo]) {
    let has_warnings = devices.iter().any(|d| d.is_width_degraded() || d.is_speed_degraded());

    // Collapsible section
    let header = if has_warnings {
        egui::RichText::new("⚠ PCIe Link Status").color(egui::Color32::from_rgb(255, 165, 0))
    } else {
        egui::RichText::new("✓ PCIe Link Status").color(egui::Color32::from_rgb(0, 200, 0))
    };

    egui::CollapsingHeader::new(header)
        .default_open(has_warnings)
        .show(ui, |ui| {
            egui::Grid::new("pcie_grid")
                .num_columns(5)
                .spacing([20.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    // Header row
                    ui.strong("Device");
                    ui.strong("Type");
                    ui.strong("Link Width");
                    ui.strong("Link Speed");
                    ui.strong("Status");
                    ui.end_row();

                    for device in devices {
                        // Device label
                        ui.label(&device.label);

                        // Device class
                        ui.label(&device.device_class);

                        // Link width (current/max)
                        let width_text = match (device.current_link_width, device.max_link_width) {
                            (Some(c), Some(m)) => format!("x{} / x{}", c, m),
                            (Some(c), None) => format!("x{}", c),
                            _ => "N/A".to_string(),
                        };
                        let width_color = if device.is_width_degraded() {
                            egui::Color32::from_rgb(255, 165, 0) // Orange warning
                        } else {
                            ui.visuals().text_color()
                        };
                        ui.label(egui::RichText::new(&width_text).color(width_color));

                        // Link speed (current/max)
                        let speed_text = match (&device.current_link_speed, &device.max_link_speed) {
                            (Some(c), Some(m)) => format!("{} / {}", c, m),
                            (Some(c), None) => c.clone(),
                            _ => "N/A".to_string(),
                        };
                        let speed_color = if device.is_speed_degraded() {
                            egui::Color32::from_rgb(255, 165, 0) // Orange warning
                        } else {
                            ui.visuals().text_color()
                        };
                        ui.label(egui::RichText::new(&speed_text).color(speed_color));

                        // Status indicator
                        if device.is_width_degraded() || device.is_speed_degraded() {
                            let mut warnings = Vec::new();
                            if device.is_width_degraded() {
                                warnings.push("width degraded");
                            }
                            if device.is_speed_degraded() {
                                warnings.push("speed degraded");
                            }
                            ui.label(
                                egui::RichText::new(format!("⚠ {}", warnings.join(", ")))
                                    .color(egui::Color32::from_rgb(255, 165, 0)),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new("✓ OK")
                                    .color(egui::Color32::from_rgb(0, 200, 0)),
                            );
                        }

                        ui.end_row();
                    }
                });
        });
}
