use crate::system_info::types::AudioDevice;
use std::process::Command;

pub fn get_audio_devices() -> Vec<AudioDevice> {
    let mut devices = Vec::new();

    // Use arecord to list capture devices
    if let Ok(output) = Command::new("arecord").args(&["-l"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                // Parse lines like: "card 0: PCH [HDA Intel PCH], device 0: ALC1220 Analog [ALC1220 Analog]"
                if line.starts_with("card") {
                    if let Some(card_str) = line.split_whitespace().nth(1) {
                        if let Ok(card) = card_str.trim_end_matches(':').parse::<u32>() {
                            // Extract device number
                            if let Some(device_part) = line.split("device").nth(1) {
                                if let Some(device_str) = device_part.trim().split(':').next() {
                                    if let Ok(device) = device_str.trim().parse::<u32>() {
                                        // Extract device name (everything after the second colon)
                                        let name = if let Some(name_part) = line.split(':').nth(2) {
                                            name_part.trim().to_string()
                                        } else {
                                            format!("Audio Device {}", device)
                                        };

                                        devices.push(AudioDevice { card, device, name });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    devices
}
