//! Privileged operations module for unified sudo/pkexec handling.
//!
//! This module handles all operations that require root privileges through a single
//! privilege escalation prompt at startup using pkexec.

use log::{debug, info, warn};
use std::process::Command;
use std::sync::OnceLock;

/// Cached results from privileged operations run at startup
#[derive(Debug, Clone, Default)]
pub struct PrivilegedData {
    /// Output from dmidecode command
    pub dmidecode_output: String,
    /// Whether RAPL permissions were successfully set up
    pub rapl_accessible: bool,
}

/// Global cached privileged data
static PRIVILEGED_DATA: OnceLock<PrivilegedData> = OnceLock::new();

/// Initialize privileged operations by running a single pkexec command.
/// This should be called once at startup.
///
/// Returns the cached PrivilegedData, or default if privilege escalation fails.
pub fn initialize() -> &'static PrivilegedData {
    PRIVILEGED_DATA.get_or_init(|| {
        info!("Initializing privileged operations...");

        // Build a shell script that performs all privileged operations:
        // 1. Run dmidecode and output to stdout with a marker
        // 2. Make RAPL energy files readable
        let script = r#"
# Output dmidecode with markers so we can parse it
echo "===DMIDECODE_START==="
dmidecode 2>/dev/null || true
echo "===DMIDECODE_END==="

# Make RAPL energy files readable for the current session
# This allows the app to read CPU power consumption without root
RAPL_SUCCESS=0
for pkg in /sys/class/powercap/intel-rapl:*/energy_uj /sys/class/powercap/intel-rapl-mmio:*/energy_uj; do
    if [ -f "$pkg" ]; then
        chmod a+r "$pkg" 2>/dev/null && RAPL_SUCCESS=1
        # Also make max_energy_range_uj readable
        dir=$(dirname "$pkg")
        [ -f "$dir/max_energy_range_uj" ] && chmod a+r "$dir/max_energy_range_uj" 2>/dev/null
    fi
done

echo "===RAPL_STATUS==="
if [ $RAPL_SUCCESS -eq 1 ]; then
    echo "OK"
else
    echo "UNAVAILABLE"
fi
"#;

        // Try pkexec first (graphical prompt)
        let result = Command::new("pkexec")
            .args(["sh", "-c", script])
            .output();

        match result {
            Ok(output) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_privileged_output(&stdout)
            }
            Ok(output) => {
                // pkexec was cancelled or failed
                debug!(
                    "pkexec failed with status {:?}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                );
                // Try sudo -n (non-interactive) as fallback for systems where user has NOPASSWD
                try_sudo_fallback(script)
            }
            Err(e) => {
                warn!("Failed to run pkexec: {}", e);
                try_sudo_fallback(script)
            }
        }
    })
}

/// Try sudo -n (non-interactive) as a fallback
fn try_sudo_fallback(script: &str) -> PrivilegedData {
    debug!("Trying sudo -n fallback...");

    let result = Command::new("sudo")
        .args(["-n", "sh", "-c", script])
        .output();

    match result {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            parse_privileged_output(&stdout)
        }
        _ => {
            info!("No privileged access available, running with limited functionality");
            PrivilegedData::default()
        }
    }
}

/// Parse the output from the privileged script
fn parse_privileged_output(output: &str) -> PrivilegedData {
    let mut data = PrivilegedData::default();

    // Extract dmidecode output
    if let Some(start) = output.find("===DMIDECODE_START===") {
        if let Some(end) = output.find("===DMIDECODE_END===") {
            let start_idx = start + "===DMIDECODE_START===".len();
            if start_idx < end {
                data.dmidecode_output = output[start_idx..end].trim().to_string();
                debug!(
                    "Captured dmidecode output ({} bytes)",
                    data.dmidecode_output.len()
                );
            }
        }
    }

    // Check RAPL status
    if let Some(start) = output.find("===RAPL_STATUS===") {
        let status_start = start + "===RAPL_STATUS===".len();
        let status_text = output[status_start..].trim();
        data.rapl_accessible = status_text.starts_with("OK");
        debug!("RAPL accessible: {}", data.rapl_accessible);
    }

    data
}

/// Get the cached privileged data.
/// Returns None if initialize() hasn't been called yet.
#[allow(dead_code)]
pub fn get_data() -> Option<&'static PrivilegedData> {
    PRIVILEGED_DATA.get()
}

/// Get dmidecode output from cached privileged data.
/// Returns empty string if not available.
pub fn get_dmidecode_output() -> String {
    PRIVILEGED_DATA
        .get()
        .map(|d| d.dmidecode_output.clone())
        .unwrap_or_default()
}

/// Check if RAPL is accessible (permissions were set up successfully).
#[allow(dead_code)]
pub fn is_rapl_accessible() -> bool {
    PRIVILEGED_DATA
        .get()
        .map(|d| d.rapl_accessible)
        .unwrap_or(false)
}

/// Run smartctl with privilege escalation using pkexec.
/// This provides a graphical password prompt instead of requiring terminal sudo.
#[allow(dead_code)]
pub fn run_smartctl(device_path: &str) -> Result<String, String> {
    debug!("Running smartctl on {} with pkexec", device_path);

    // Try pkexec first
    let result = Command::new("pkexec")
        .args(["smartctl", "--all", device_path])
        .output();

    match result {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);

            // smartctl returns non-zero for various reasons (including disk issues)
            // so we check if we got any output rather than just the exit status
            if !stdout.is_empty() || output.status.success() {
                let mut content = stdout.to_string();
                if !stderr.is_empty() {
                    content.push_str("\n--- STDERR ---\n");
                    content.push_str(&stderr);
                }
                Ok(content)
            } else if output.status.code() == Some(126) || output.status.code() == Some(127) {
                // 126 = pkexec cancelled, 127 = command not found
                Err("Privilege escalation was cancelled or smartctl not found".to_string())
            } else {
                Err(format!(
                    "smartctl failed: {}",
                    if stderr.is_empty() {
                        "unknown error"
                    } else {
                        stderr.trim()
                    }
                ))
            }
        }
        Err(e) => Err(format!("Failed to run pkexec: {}", e)),
    }
}

/// Result for a single device from batch smartctl operation
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SmartctlResult {
    pub device_name: String,
    pub device_path: String,
    pub output: Result<String, String>,
}

/// Run smartctl on multiple devices with a single pkexec call.
/// This avoids multiple password prompts by running all smartctl commands in one privileged session.
pub fn run_smartctl_batch(devices: &[String]) -> Vec<SmartctlResult> {
    if devices.is_empty() {
        return Vec::new();
    }

    debug!("Running smartctl batch on {} devices with single pkexec", devices.len());

    // Build a shell script that runs smartctl on each device and outputs with markers
    let mut script = String::from("#!/bin/sh\n");

    for device in devices {
        let device_name = device.trim().trim_start_matches("/dev/");
        let device_path = format!("/dev/{}", device_name);

        // Use markers to separate output for each device
        script.push_str(&format!(
            r#"
echo "===DEVICE_START:{}==="
smartctl --all {} 2>&1 || true
echo "===DEVICE_END:{}==="
"#,
            device_name, device_path, device_name
        ));
    }

    // Run the script with pkexec
    let result = Command::new("pkexec")
        .args(["sh", "-c", &script])
        .output();

    match result {
        Ok(output) => {
            if output.status.code() == Some(126) || output.status.code() == Some(127) {
                // pkexec was cancelled or command not found
                return devices
                    .iter()
                    .map(|d| {
                        let device_name = d.trim().trim_start_matches("/dev/").to_string();
                        SmartctlResult {
                            device_name: device_name.clone(),
                            device_path: format!("/dev/{}", device_name),
                            output: Err("Privilege escalation was cancelled".to_string()),
                        }
                    })
                    .collect();
            }

            let stdout = String::from_utf8_lossy(&output.stdout);
            parse_smartctl_batch_output(&stdout, devices)
        }
        Err(e) => {
            // Return error for all devices
            devices
                .iter()
                .map(|d| {
                    let device_name = d.trim().trim_start_matches("/dev/").to_string();
                    SmartctlResult {
                        device_name: device_name.clone(),
                        device_path: format!("/dev/{}", device_name),
                        output: Err(format!("Failed to run pkexec: {}", e)),
                    }
                })
                .collect()
        }
    }
}

/// Parse the batch smartctl output and extract results for each device
fn parse_smartctl_batch_output(output: &str, devices: &[String]) -> Vec<SmartctlResult> {
    let mut results = Vec::new();

    for device in devices {
        let device_name = device.trim().trim_start_matches("/dev/");
        let device_path = format!("/dev/{}", device_name);

        let start_marker = format!("===DEVICE_START:{}===", device_name);
        let end_marker = format!("===DEVICE_END:{}===", device_name);

        let device_output = if let Some(start_pos) = output.find(&start_marker) {
            let content_start = start_pos + start_marker.len();
            if let Some(end_pos) = output[content_start..].find(&end_marker) {
                let content = output[content_start..content_start + end_pos].trim();
                if content.is_empty() {
                    Err("No output from smartctl".to_string())
                } else {
                    Ok(content.to_string())
                }
            } else {
                Err("Failed to parse smartctl output".to_string())
            }
        } else {
            Err("Device output not found".to_string())
        };

        results.push(SmartctlResult {
            device_name: device_name.to_string(),
            device_path,
            output: device_output,
        });
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_privileged_output() {
        let output = r#"
===DMIDECODE_START===
# dmidecode output here
BIOS Information
    Vendor: Test
===DMIDECODE_END===
===RAPL_STATUS===
OK
"#;

        let data = parse_privileged_output(output);
        assert!(data.dmidecode_output.contains("BIOS Information"));
        assert!(data.dmidecode_output.contains("Vendor: Test"));
        assert!(data.rapl_accessible);
    }

    #[test]
    fn test_parse_privileged_output_no_rapl() {
        let output = r#"
===DMIDECODE_START===
test
===DMIDECODE_END===
===RAPL_STATUS===
UNAVAILABLE
"#;

        let data = parse_privileged_output(output);
        assert_eq!(data.dmidecode_output, "test");
        assert!(!data.rapl_accessible);
    }

    #[test]
    fn test_parse_empty_output() {
        let data = parse_privileged_output("");
        assert!(data.dmidecode_output.is_empty());
        assert!(!data.rapl_accessible);
    }
}
