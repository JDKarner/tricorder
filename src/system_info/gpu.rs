use std::process::Command;

pub fn get_gpu_info() -> Vec<String> {
    let mut gpus = Vec::new();
    let mut nvidia_detected = false;

    // Check for NVIDIA GPUs using nvidia-smi (most accurate for NVIDIA)
    if let Ok(output) = Command::new("nvidia-smi")
        .args(&["--query-gpu=name", "--format=csv,noheader"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if !line.trim().is_empty() {
                    gpus.push(format!("NVIDIA: {}", line.trim()));
                    nvidia_detected = true;
                }
            }
        }
    }

    // Check for all GPUs using lspci
    if let Ok(output) = Command::new("lspci").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.contains("VGA compatible controller")
                    || line.contains("Display controller")
                    || line.contains("3D controller")
                {
                    if let Some(gpu_name) = line.split(": ").nth(1) {
                        let name = gpu_name.trim().to_string();
                        let name_lower = name.to_lowercase();

                        // Check if this is an NVIDIA GPU
                        if name_lower.contains("nvidia") {
                            // Skip if we already got NVIDIA info from nvidia-smi
                            // nvidia-smi provides cleaner names
                            if nvidia_detected {
                                continue;
                            }
                            gpus.push(format!("NVIDIA: {}", name));
                        } else if name_lower.contains("amd") || name_lower.contains("ati") {
                            gpus.push(format!("AMD: {}", name));
                        } else if name_lower.contains("intel") {
                            gpus.push(format!("Intel: {}", name));
                        } else {
                            // Unknown vendor, just add the name
                            gpus.push(name);
                        }
                    }
                }
            }
        }
    }

    gpus
}
