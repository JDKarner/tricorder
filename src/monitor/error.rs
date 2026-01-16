//! Data models for hardware errors.

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareError {
    pub timestamp: DateTime<Local>,
    pub priority: ErrorPriority,
    pub message: String,
    pub source: String,
}
