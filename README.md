# Tricorder - System Diagnostic Tool

```curl -sSL https://git.karner.dev/jdkarner/tricorder/raw/branch/main/scripts/release.sh | bash```

A portable Rust GUI application for Linux system diagnostics.

## Features

- **System Information**: OS, CPU, Memory (with SKU/part numbers), GPU
- **WiFi Detection**: Triple-redundant detection (iw, lspci, sysfs)
- **Storage Devices**: All drives with partitions
- **Audio Testing**: Microphone test with live feedback
- **JSON Export**: Copy system info to clipboard
- **Portable**: Single 5.8MB binary

## Quick Start

### Download and Run

```bash
# Download
curl -sSL https://your-server.com/tricorder -o tricorder
chmod +x tricorder

# Run
./tricorder

# With sudo for full memory details
sudo ./tricorder
```

### Build from Source

```bash
cargo build --release
./target/release/tricorder
```

## Requirements

- Linux with GUI (X11/Wayland)
- Optional: `dmidecode`, `lspci`, `iw`, `alsa-utils` (graceful degradation)

## Usage

1. Launch application
2. Wait for automatic scan (5-10 seconds)
3. Review information in organized panels
4. Test microphones with 🎤 button
5. Click "Copy JSON" to export data
6. Use "Refresh" to rescan

## Layout

```
┌─────────────────────────────────────────┐
│ OS Info        │ CPU Info               │
├────────────────┼────────────────────────┤
│ Memory Modules │ GPU                    │
│ (with SKUs)    │ WiFi Status            │
│                │ Storage Devices        │
├────────────────┴────────────────────────┤
│ Audio Devices (with test buttons)       │
└──────────────────────────────────────────┘
```

## Fixed Issues

- ✅ Memory SKU detection now 100% reliable
- ✅ WiFi detection uses 3 methods (no false negatives)
- ✅ All physical drives detected (filters out zram/loop)
- ✅ Audio device testing integrated

## Development

```bash
# Test detection
./test-detection.sh

# Build release
cargo build --release

# Deploy
./deploy.sh
```

## Legacy Scripts

Old bash scripts moved to `legacy/` directory.

## License

[Your License]