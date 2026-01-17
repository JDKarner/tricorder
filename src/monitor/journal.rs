//! Journalctl hardware error monitoring
//!
//! Monitors the system journal for hardware-related errors including:
//! - Machine Check Exceptions (MCE)
//! - EDAC memory errors
//! - Disk/storage errors
//! - PCIe errors
//! - Thermal events
//! - Kernel hardware errors

use crate::monitor::{ErrorPriority, HardwareError};
use chrono::{DateTime, Local, TimeZone};
use log::{debug, error, warn};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

/// Maximum number of errors to keep in the log
const MAX_ERROR_ENTRIES: usize = 1000;

/// Hardware-related keywords to filter journal entries
const HARDWARE_KEYWORDS: &[&str] = &[
    // CPU/MCE errors
    "mce:",
    "machine check",
    "mce_record",
    "CPU#",
    "microcode",
    // Memory errors (EDAC)
    "edac",
    "memory error",
    "dimm",
    "ecc",
    "corrected error",
    "uncorrected error",
    "memory_failure",
    "page_fault",
    "out of memory",
    // Disk errors
    "ata",
    "ahci",
    "sata",
    "nvme",
    "scsi",
    "sd ",
    "sda",
    "sdb",
    "sdc",
    "sdd",
    "block device",
    "i/o error",
    "medium error",
    "sector",
    "read error",
    "write error",
    "disk error",
    "smart",
    "bad block",
    "reallocated",
    // PCIe errors
    "pcie",
    "pci error",
    "aer",
    "correctable error",
    "uncorrectable error",
    "fatal error",
    // Network hardware
    "link down",
    "link up",
    "carrier",
    "watchdog",
    "tx timeout",
    "rx error",
    "tx error",
    // Thermal
    "thermal",
    "temperature",
    "overheat",
    "throttling",
    "critical temp",
    // Power
    "acpi",
    "power",
    "voltage",
    "battery",
    // GPU
    "gpu",
    "drm",
    "radeon",
    "nvidia",
    "nouveau",
    "amdgpu",
    "intel_",
    // General hardware
    "hardware error",
    "hw error",
    "fault",
    "kernel bug",
    "oops",
    "panic",
    "rcu",
    "watchdog",
    "hang",
    "segfault",
];

/// Sources that commonly report hardware issues
const HARDWARE_SOURCES: &[&str] = &[
    "kernel",
    "mcelog",
    "edac",
    "smartd",
    "thermald",
    "rasdaemon",
    "irqbalance",
];

/// Journal entry parsed from journalctl output
#[derive(Debug, Clone)]
struct JournalEntry {
    timestamp: DateTime<Local>,
    priority: i32,
    message: String,
    syslog_identifier: String,
}

/// Monitors journalctl for hardware errors
pub struct JournalMonitor {
    /// Shared error log
    error_log: Arc<Mutex<VecDeque<HardwareError>>>,

    /// Timestamp of last check (microseconds since epoch)
    last_cursor: Option<String>,

    /// Whether to filter for hardware-only errors
    hardware_only: bool,

    /// Minimum priority level (0=emerg, 7=debug)
    min_priority: i32,
}

impl JournalMonitor {
    /// Create a new journal monitor
    pub fn new(error_log: Arc<Mutex<VecDeque<HardwareError>>>) -> Self {
        Self {
            error_log,
            last_cursor: None,
            hardware_only: true,
            min_priority: 4, // Warning and above by default
        }
    }

    /// Set whether to filter for hardware-only errors
    #[allow(dead_code)]
    pub fn set_hardware_only(&mut self, hardware_only: bool) {
        self.hardware_only = hardware_only;
    }

    /// Set minimum priority level
    #[allow(dead_code)]
    pub fn set_min_priority(&mut self, priority: i32) {
        self.min_priority = priority.clamp(0, 7);
    }

    /// Update the error log with new entries from journalctl
    pub fn update(&mut self) {
        match self.fetch_new_entries() {
            Ok(entries) => {
                let mut added = 0;
                if let Ok(mut log) = self.error_log.lock() {
                    for entry in entries {
                        // Check if this is a hardware-related error
                        if self.hardware_only && !Self::is_hardware_related(&entry) {
                            continue;
                        }

                        // Trim log if needed
                        while log.len() >= MAX_ERROR_ENTRIES {
                            log.pop_front();
                        }

                        log.push_back(HardwareError {
                            timestamp: entry.timestamp,
                            priority: ErrorPriority::from_journal_priority(entry.priority),
                            message: entry.message,
                            source: entry.syslog_identifier,
                        });
                        added += 1;
                    }
                }
                if added > 0 {
                    debug!("Added {} new journal entries to error log", added);
                }
            }
            Err(e) => {
                warn!("Failed to fetch journal entries: {}", e);
            }
        }
    }

    /// Fetch new journal entries since last check
    fn fetch_new_entries(&mut self) -> anyhow::Result<Vec<JournalEntry>> {
        let mut cmd = Command::new("journalctl");

        // Output format: JSON for easy parsing
        cmd.arg("--output=json");

        // Only kernel and hardware-related units
        cmd.arg("--priority")
            .arg(format!("0..{}", self.min_priority));

        // Get entries since last cursor or last boot
        if let Some(ref cursor) = self.last_cursor {
            cmd.arg("--after-cursor").arg(cursor);
        } else {
            // On first run, only get entries from current boot
            cmd.arg("--boot");
            // Limit initial fetch
            cmd.arg("--lines=100");
        }

        // Don't block
        cmd.arg("--no-pager");

        // Show cursor for pagination
        cmd.arg("--show-cursor");

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::null());

        let output = cmd.spawn()?.wait_with_output()?;

        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "journalctl exited with status: {}",
                output.status
            ));
        }

        let content = String::from_utf8_lossy(&output.stdout);
        let mut entries = Vec::new();

        for line in content.lines() {
            // Check for cursor line
            if line.starts_with("-- cursor: ") {
                self.last_cursor = Some(line.trim_start_matches("-- cursor: ").to_string());
                continue;
            }

            // Try to parse JSON entry
            if let Some(entry) = self.parse_json_entry(line) {
                entries.push(entry);
            }
        }

        Ok(entries)
    }

    /// Parse a JSON journal entry
    fn parse_json_entry(&self, line: &str) -> Option<JournalEntry> {
        // Simple JSON parsing without full serde_json for performance
        let json: serde_json::Value = serde_json::from_str(line).ok()?;

        let timestamp_usec = json
            .get("__REALTIME_TIMESTAMP")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i64>().ok())?;

        let timestamp = Local
            .timestamp_opt(
                timestamp_usec / 1_000_000,
                ((timestamp_usec % 1_000_000) * 1000) as u32,
            )
            .single()?;

        let priority = json
            .get("PRIORITY")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(6);

        let message = json
            .get("MESSAGE")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let syslog_identifier = json
            .get("SYSLOG_IDENTIFIER")
            .or_else(|| json.get("_COMM"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        Some(JournalEntry {
            timestamp,
            priority,
            message,
            syslog_identifier,
        })
    }

    /// Check if a journal entry is hardware-related
    fn is_hardware_related(entry: &JournalEntry) -> bool {
        let message_lower = entry.message.to_lowercase();
        let source_lower = entry.syslog_identifier.to_lowercase();

        // Check if source is a known hardware-related service
        for source in HARDWARE_SOURCES {
            if source_lower.contains(source) {
                return true;
            }
        }

        // Check if message contains hardware-related keywords
        for keyword in HARDWARE_KEYWORDS {
            if message_lower.contains(&keyword.to_lowercase()) {
                return true;
            }
        }

        false
    }

    /// Run a one-shot query for recent hardware errors
    #[allow(dead_code)]
    pub fn query_recent_errors(limit: usize) -> Vec<HardwareError> {
        let mut errors = Vec::new();

        let output = Command::new("journalctl")
            .arg("--boot")
            .arg("--priority=0..4") // Warning and above
            .arg("--output=json")
            .arg("--no-pager")
            .arg("--lines")
            .arg(limit.to_string())
            .output();

        let output = match output {
            Ok(o) => o,
            Err(e) => {
                error!("Failed to run journalctl: {}", e);
                return errors;
            }
        };

        let content = String::from_utf8_lossy(&output.stdout);
        let monitor = JournalMonitor::new(Arc::new(Mutex::new(VecDeque::new())));

        for line in content.lines() {
            if let Some(entry) = monitor.parse_json_entry(line) {
                if Self::is_hardware_related(&entry) {
                    errors.push(HardwareError {
                        timestamp: entry.timestamp,
                        priority: ErrorPriority::from_journal_priority(entry.priority),
                        message: entry.message,
                        source: entry.syslog_identifier,
                    });
                }
            }
        }

        errors
    }

    /// Check if journalctl is available
    #[allow(dead_code)]
    pub fn is_available() -> bool {
        Command::new("journalctl")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// Get journal statistics
    #[allow(dead_code)]
    pub fn get_stats(&self) -> JournalStats {
        let error_count = self
            .error_log
            .lock()
            .map(|log: std::sync::MutexGuard<'_, std::collections::VecDeque<HardwareError>>| log.len())
            .unwrap_or(0);

        JournalStats {
            entries_tracked: error_count,
            hardware_filter_enabled: self.hardware_only,
            min_priority: self.min_priority,
        }
    }
}

/// Statistics about journal monitoring
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct JournalStats {
    pub entries_tracked: usize,
    pub hardware_filter_enabled: bool,
    pub min_priority: i32,
}

/// Stream journal entries in real-time using journalctl --follow
#[allow(dead_code)]
pub struct JournalStream {
    reader: Option<BufReader<std::process::ChildStdout>>,
    child: Option<std::process::Child>,
}

#[allow(dead_code)]
impl JournalStream {
    /// Start streaming journal entries
    pub fn start() -> anyhow::Result<Self> {
        let mut child = Command::new("journalctl")
            .arg("--follow")
            .arg("--output=json")
            .arg("--priority=0..4")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("Failed to capture journalctl stdout"))?;

        Ok(Self {
            reader: Some(BufReader::new(stdout)),
            child: Some(child),
        })
    }

    /// Read next entry (non-blocking would require additional setup)
    pub fn next_entry(&mut self) -> Option<HardwareError> {
        let reader = self.reader.as_mut()?;
        let mut line = String::new();

        match reader.read_line(&mut line) {
            Ok(0) => None, // EOF
            Ok(_) => {
                // Parse JSON
                let json: serde_json::Value = serde_json::from_str(&line).ok()?;

                let timestamp_usec = json
                    .get("__REALTIME_TIMESTAMP")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<i64>().ok())?;

                let timestamp = Local
                    .timestamp_opt(
                        timestamp_usec / 1_000_000,
                        ((timestamp_usec % 1_000_000) * 1000) as u32,
                    )
                    .single()?;

                let priority = json
                    .get("PRIORITY")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(6);

                let message = json
                    .get("MESSAGE")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let source = json
                    .get("SYSLOG_IDENTIFIER")
                    .or_else(|| json.get("_COMM"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();

                Some(HardwareError {
                    timestamp,
                    priority: ErrorPriority::from_journal_priority(priority),
                    message,
                    source,
                })
            }
            Err(_) => None,
        }
    }

    /// Stop the stream
    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.reader = None;
    }
}

impl Drop for JournalStream {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hardware_keyword_detection() {
        let entry = JournalEntry {
            timestamp: Local::now(),
            priority: 3,
            message: "ata1.00: status: { DRDY ERR }".to_string(),
            syslog_identifier: "kernel".to_string(),
        };

        assert!(JournalMonitor::is_hardware_related(&entry));
    }

    #[test]
    fn test_non_hardware_detection() {
        let entry = JournalEntry {
            timestamp: Local::now(),
            priority: 6,
            message: "Started Session 42 of user test.".to_string(),
            syslog_identifier: "systemd".to_string(),
        };

        assert!(!JournalMonitor::is_hardware_related(&entry));
    }

    #[test]
    fn test_priority_from_journal() {
        assert!(matches!(
            ErrorPriority::from_journal_priority(0),
            ErrorPriority::Emergency
        ));
        assert!(matches!(
            ErrorPriority::from_journal_priority(3),
            ErrorPriority::Error
        ));
        assert!(matches!(
            ErrorPriority::from_journal_priority(4),
            ErrorPriority::Warning
        ));
    }
}
