use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct FontSizes {
    #[serde(default = "default_heading_size")]
    pub heading: f32,
    #[serde(default = "default_subheading_size")]
    pub subheading: f32,
    #[serde(default = "default_body_size")]
    pub body: f32,
    #[serde(default = "default_small_size")]
    pub small: f32,
    #[serde(default = "default_monospace_size")]
    pub monospace: f32,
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

pub fn apply_font_sizes(style: &mut egui::Style, fonts: &FontSizes) {
    use eframe::egui;
    use std::collections::BTreeMap;

    let mut text_styles = BTreeMap::new();

    text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(fonts.heading),
    );
    text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(fonts.body),
    );
    text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::monospace(fonts.monospace),
    );
    text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(fonts.body),
    );
    text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(fonts.small),
    );

    style.text_styles = text_styles;
}
