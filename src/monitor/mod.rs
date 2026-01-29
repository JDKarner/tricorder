//! System monitoring module
//!
//! This module provides functionality for monitoring system health during stress tests,
//! including temperature sensors and hardware error logging from journalctl.

pub mod cpu;
pub mod disk;
pub mod error;
pub mod gpu;
pub mod iofan;
pub mod journal;
pub mod model;
pub mod pcie;
pub mod temperature;

pub use cpu::{CpuMonitor, CpuStats};
pub use disk::{DiskMonitor, DiskStats};
pub use error::{ErrorPriority, HardwareError};
pub use gpu::{GpuInfo, GpuMonitor};
pub use iofan::Fan;
pub use iofan::FanMonitor;
pub use journal::JournalMonitor;
pub use model::{MonitorState, PollingRate};
pub use pcie::{PcieDeviceInfo, PcieMonitor};
pub use temperature::TemperatureMonitor;
