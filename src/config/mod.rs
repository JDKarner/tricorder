mod font;
mod spacing;
mod theme;
mod wifi;
mod window;

pub use font::{apply_font_sizes, FontSizes};
pub use spacing::{apply_spacing, Spacing};
pub use theme::{apply_theme, parse_color, ThemeConfig};
pub use wifi::WifiConfig;
pub use window::WindowConfig;

use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub font_sizes: FontSizes,
    #[serde(default)]
    pub spacing: Spacing,
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub wifi: WifiConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: ThemeConfig::default(),
            font_sizes: FontSizes::default(),
            spacing: Spacing::default(),
            window: WindowConfig::default(),
            wifi: WifiConfig::default(),
        }
    }
}

pub fn load_config() -> Config {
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

pub fn apply_full_theme(ctx: &eframe::egui::Context, config: &Config) {
    let mut style = (*ctx.style()).clone();

    // Apply theme colors
    apply_theme(ctx, &config.theme);

    // Apply font sizes
    apply_font_sizes(&mut style, &config.font_sizes);

    // Apply spacing
    apply_spacing(&mut style, &config.spacing);

    ctx.set_style(style);
}
