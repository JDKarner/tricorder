//! Data models for hardware errors.

use chrono::{DateTime, Local};
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorPriority {
    Emergency, // 0
    Alert,     // 1
    Critical,  // 2
    Error,     // 3
    Warning,   // 4
    Notice,    // 5
    Info,      // 6
    Debug,     // 7
}

impl ErrorPriority {
    pub fn from_journal_priority(priority: i32) -> Self {
        match priority {
            0 => Self::Emergency,
            1 => Self::Alert,
            2 => Self::Critical,
            3 => Self::Error,
            4 => Self::Warning,
            5 => Self::Notice,
            6 => Self::Info,
            _ => Self::Debug,
        }
    }

    /// Returns the human-readable name of this priority level
    pub fn name(&self) -> &'static str {
        match self {
            Self::Emergency => "EMERG",
            Self::Alert => "ALERT",
            Self::Critical => "CRIT",
            Self::Error => "ERROR",
            Self::Warning => "WARN",
            Self::Notice => "NOTICE",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        }
    }

    /// Returns the color associated with this priority level for UI display
    pub fn color(&self) -> Color32 {
        match self {
            Self::Emergency => Color32::from_rgb(255, 0, 0),      // Bright red
            Self::Alert => Color32::from_rgb(255, 50, 50),       // Red
            Self::Critical => Color32::from_rgb(255, 80, 80),    // Light red
            Self::Error => Color32::from_rgb(255, 100, 100),     // Salmon
            Self::Warning => Color32::from_rgb(255, 200, 0),     // Yellow/Orange
            Self::Notice => Color32::from_rgb(100, 180, 255),    // Light blue
            Self::Info => Color32::from_rgb(150, 150, 150),      // Gray
            Self::Debug => Color32::from_rgb(100, 100, 100),     // Dark gray
        }
    }

    /// Returns the journal priority number (0-7)
    pub fn to_journal_priority(&self) -> i32 {
        match self {
            Self::Emergency => 0,
            Self::Alert => 1,
            Self::Critical => 2,
            Self::Error => 3,
            Self::Warning => 4,
            Self::Notice => 5,
            Self::Info => 6,
            Self::Debug => 7,
        }
    }
}

impl Default for ErrorPriority {
    fn default() -> Self {
        Self::Warning
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareError {
    pub timestamp: DateTime<Local>,
    pub priority: ErrorPriority,
    pub message: String,
    pub source: String,
}
