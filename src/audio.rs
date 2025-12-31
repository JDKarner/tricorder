use crate::system_info::AudioDevice;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct AudioTesting {
    pub device: AudioDevice,
    pub is_testing: bool,
    pub audio_level: Arc<Mutex<f32>>,
    pub stop_signal: Arc<Mutex<bool>>,
}

pub fn start_audio_test(device: AudioDevice, audio_testing: &mut Option<AudioTesting>) {
    let device_clone = device.clone();
    let audio_level = Arc::new(Mutex::new(0.0f32));
    let audio_level_clone = Arc::clone(&audio_level);
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = Arc::clone(&stop_signal);

    *audio_testing = Some(AudioTesting {
        device: device.clone(),
        is_testing: true,
        audio_level,
        stop_signal,
    });

    // Start recording in background with level monitoring
    thread::spawn(move || {
        let hw_device = format!("plughw:{},{}", device_clone.card, device_clone.device);

        if let Ok(mut child) = Command::new("arecord")
            .args(&[
                "-D",
                &hw_device,
                "-t",
                "raw",
                "-f",
                "S16_LE",
                "-c",
                "2",
                "-r",
                "48000",
                "-V",
                "mono",
                "/dev/null",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            if let Some(mut stderr) = child.stderr.take() {
                let mut buffer = [0u8; 256];
                let mut line_buffer = String::new();

                // Non-blocking read loop
                loop {
                    // Check stop signal
                    if *stop_signal_clone.lock().unwrap() {
                        let _ = child.kill();
                        break;
                    }

                    match stderr.read(&mut buffer) {
                        Ok(0) => break, // EOF
                        Ok(n) => {
                            let chunk = String::from_utf8_lossy(&buffer[..n]);

                            for ch in chunk.chars() {
                                if ch == '\r' {
                                    // Carriage return - process current line
                                    if !line_buffer.is_empty() {
                                        // Parse arecord VU meter output
                                        // Format: "#+########| 45%"
                                        if let Some(percent_pos) = line_buffer.rfind('%') {
                                            if let Some(bar_pos) = line_buffer.rfind('|') {
                                                let percent_str =
                                                    line_buffer[bar_pos + 1..percent_pos].trim();
                                                if let Ok(level) = percent_str.parse::<f32>() {
                                                    *audio_level_clone.lock().unwrap() =
                                                        level / 100.0;
                                                }
                                            }
                                        }
                                        line_buffer.clear();
                                    }
                                } else if ch != '\n' {
                                    line_buffer.push(ch);
                                }
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(50));
                        }
                        Err(_) => break,
                    }
                }
            }

            let _ = child.kill();
        }
    });
}
