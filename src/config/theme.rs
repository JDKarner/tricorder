use eframe::egui;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeConfig {
    #[serde(default = "default_primary_color")]
    pub primary_color: String,
    #[serde(default = "default_background_color")]
    pub background_color: String,
    #[serde(default = "default_panel_color")]
    pub panel_color: String,
    #[serde(default = "default_text_color")]
    pub text_color: String,
    #[serde(default = "default_heading_color")]
    pub heading_color: String,
    #[serde(default = "default_success_color")]
    pub success_color: String,
    #[serde(default = "default_warning_color")]
    pub warning_color: String,
    #[serde(default = "default_button_color")]
    pub button_color: String,
    #[serde(default = "default_button_hover_color")]
    pub button_hover_color: String,
    #[serde(default = "default_border_color")]
    pub border_color: String,
    #[serde(default = "default_selection_color")]
    pub selection_color: String,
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

pub fn parse_color(hex: &str) -> egui::Color32 {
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

pub fn apply_theme(ctx: &egui::Context, theme: &ThemeConfig) {
    let mut style = (*ctx.style()).clone();

    // Apply colors
    style.visuals.widgets.noninteractive.bg_fill = parse_color(&theme.panel_color);
    style.visuals.widgets.inactive.bg_fill = parse_color(&theme.button_color);
    style.visuals.widgets.hovered.bg_fill = parse_color(&theme.button_hover_color);
    style.visuals.widgets.active.bg_fill = parse_color(&theme.primary_color);

    style.visuals.widgets.noninteractive.fg_stroke.color = parse_color(&theme.text_color);
    style.visuals.widgets.inactive.fg_stroke.color = parse_color(&theme.text_color);
    style.visuals.widgets.hovered.fg_stroke.color = parse_color(&theme.text_color);
    style.visuals.widgets.active.fg_stroke.color = parse_color(&theme.text_color);

    style.visuals.window_fill = parse_color(&theme.background_color);
    style.visuals.panel_fill = parse_color(&theme.background_color);
    style.visuals.extreme_bg_color = parse_color(&theme.panel_color);

    style.visuals.selection.bg_fill = parse_color(&theme.selection_color);
    style.visuals.selection.stroke.color = parse_color(&theme.text_color);

    style.visuals.widgets.noninteractive.bg_stroke.color = parse_color(&theme.border_color);
    style.visuals.widgets.inactive.bg_stroke.color = parse_color(&theme.border_color);

    ctx.set_style(style);
}
