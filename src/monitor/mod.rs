//! System monitoring module
//!
//! This module provides functionality for monitoring system health during stress tests,
//! including temperature sensors and hardware error logging from journalctl.

pub mod gpu;
pub mod iofan;
pub mod journal;
pub mod temperature;
pub mod cpu;
pub mod model;
pub mod error;

pub use gpu::{GpuInfo, GpuMonitor};
pub use iofan::Fan;
pub use iofan::FanMonitor;
pub use temperature::TemperatureMonitor;
pub use cpu::{CpuMonitor, CpuStats};
pub use model::{MonitorState, PollingRate};
pub use error::{ErrorPriority, HardwareError};
pub use journal::JournalMonitor;
