use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct WindowConfig {
    #[serde(default = "default_width")]
    pub default_width: f32,
    #[serde(default = "default_height")]
    pub default_height: f32,
    #[serde(default = "default_min_width")]
    pub min_width: f32,
    #[serde(default = "default_min_height")]
    pub min_height: f32,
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
