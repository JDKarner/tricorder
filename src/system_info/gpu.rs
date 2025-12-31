use std::process::Command;

pub fn get_gpu_info() -> Vec<String> {
    let mut gpus = Vec::new();

    // Check for NVIDIA GPUs
    if let Ok(output) = Command::new("nvidia-smi")
        .args(&["--query-gpu=name", "--format=csv,noheader"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if !line.trim().is_empty() {
                    gpus.push(format!("NVIDIA: {}", line.trim()));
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
                        // Avoid duplicates with NVIDIA
                        if !gpus.iter().any(|g| g.contains(&name)) {
                            if name.to_lowercase().contains("amd")
                                || name.to_lowercase().contains("ati")
                            {
                                gpus.push(format!("AMD: {}", name));
                            } else if name.to_lowercase().contains("intel") {
                                gpus.push(format!("Intel iGPU: {}", name));
                            } else {
                                gpus.push(name);
                            }
                        }
                    }
                }
            }
        }
    }

    gpus
}
