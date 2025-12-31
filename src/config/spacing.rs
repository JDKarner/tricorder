use eframe::egui;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Spacing {
    #[serde(default = "default_section_spacing")]
    pub section_spacing: f32,
    #[serde(default = "default_item_spacing")]
    pub item_spacing: f32,
    #[serde(default = "default_button_padding")]
    pub button_padding: f32,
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

impl Default for Spacing {
    fn default() -> Self {
        Self {
            section_spacing: default_section_spacing(),
            item_spacing: default_item_spacing(),
            button_padding: default_button_padding(),
        }
    }
}

pub fn apply_spacing(style: &mut egui::Style, spacing: &Spacing) {
    style.spacing.item_spacing = egui::vec2(spacing.item_spacing, spacing.item_spacing);
    style.spacing.button_padding = egui::vec2(spacing.button_padding, spacing.button_padding);
}
