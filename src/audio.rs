use crate::system_info::AudioDevice;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(PartialEq)]
pub enum AudioTestType {
    Input,
    Output,
}

pub struct AudioTesting {
    pub device: AudioDevice,
    pub test_type: AudioTestType, // Added to distinguish tests
    pub is_testing: bool,
    pub audio_level: Arc<Mutex<f32>>,
    pub stop_signal: Arc<Mutex<bool>>,
}

// --- Input Test (Microphone) ---
pub fn start_audio_test(device: AudioDevice, audio_testing: &mut Option<AudioTesting>) {
    let audio_level = Arc::new(Mutex::new(0.0f32));
    let audio_level_clone = Arc::clone(&audio_level);
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = Arc::clone(&stop_signal);

    *audio_testing = Some(AudioTesting {
        device: device.clone(),
        test_type: AudioTestType::Input,
        is_testing: true,
        audio_level,
        stop_signal,
    });

    thread::spawn(move || {
        let hw_device = format!("plughw:{},{}", device.card, device.device);

        // We use -V mono to get the text-based VU meter in stderr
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

                loop {
                    // 1. Check if UI sent stop signal
                    if *stop_signal_clone.lock().unwrap() {
                        let _ = child.kill();
                        break;
                    }

                    // 2. Read stderr chunks
                    match stderr.read(&mut buffer) {
                        Ok(0) => break, // EOF
                        Ok(n) => {
                            let chunk = String::from_utf8_lossy(&buffer[..n]);
                            for ch in chunk.chars() {
                                if ch == '\r' {
                                    // arecord updates line with \r
                                    if let Some(percent_pos) = line_buffer.rfind('%') {
                                        if let Some(bar_pos) = line_buffer.rfind('|') {
                                            let percent_str =
                                                line_buffer[bar_pos + 1..percent_pos].trim();
                                            if let Ok(level_val) = percent_str.parse::<f32>() {
                                                // Update the Mutex that the UI reads
                                                *audio_level_clone.lock().unwrap() =
                                                    level_val / 100.0;
                                            }
                                        }
                                    }
                                    line_buffer.clear();
                                } else if ch != '\n' {
                                    line_buffer.push(ch);
                                }
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
            }
            let _ = child.kill();
        }
    });
}

// --- Output Test (Speakers) ---
pub fn start_audio_output_test(device: AudioDevice, audio_testing: &mut Option<AudioTesting>) {
    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = Arc::clone(&stop_signal);
    let file_name = "codec.wav";

    // Resolve the absolute path to codec.wav in the executable's directory
    let file_path = if let Ok(mut exe_path) = std::env::current_exe() {
        exe_path.pop(); // Remove executable name to get the directory
        exe_path.push(file_name);
        exe_path
    } else {
        std::path::PathBuf::from(file_name)
    };

    *audio_testing = Some(AudioTesting {
        device: device.clone(),
        test_type: AudioTestType::Output,
        is_testing: true,
        audio_level: Arc::new(Mutex::new(1.0)),
        stop_signal,
    });

    thread::spawn(move || {
        // Using plughw instead of hw to handle sample rate conversions automatically
        let device_str = format!("plughw:{},{}", device.card, device.device);

        if let Ok(mut child) = Command::new("aplay")
            .args(&["-D", &device_str, file_path.to_string_lossy().as_ref()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            loop {
                thread::sleep(Duration::from_millis(100));

                if *stop_signal_clone.lock().unwrap() {
                    let _ = child.kill();
                    break;
                }

                // If aplay finishes playing the file, stop the testing state
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    _ => (),
                }
            }
            let _ = child.kill();
        }
    });
}
