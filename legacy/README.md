# Legacy Shell Script Implementation

This directory contains the original shell script implementation of Tricorder that has been replaced by the Rust GUI application.

## Files

- `system_info.sh` - Main system information gathering script
- `menu.sh` - Interactive menu for running diagnostics
- `input.sh` - Audio device testing script
- `setup.sh` - Setup/installation script

## Why These Were Replaced

The shell script implementation had several limitations:

### Issues with Memory Detection
- Inconsistent parsing of `dmidecode` output
- Memory SKU/Part Numbers not consistently extracted
- Empty slots sometimes counted as modules
- Speed warnings not always triggered correctly

### Issues with WiFi Detection
- Single detection method (`iw dev`) was not reliable
- Failed to detect WiFi hardware when:
  - Drivers were not loaded
  - Interface was disabled in BIOS
  - Device was in certain power states
- No fallback detection methods

### General Limitations
- Required manual user interaction
- Inconsistent output formatting
- No easy way to export/save results
- Required multiple dependencies to be installed
- Hard to maintain and extend
- Platform-specific (Linux only, specific distros)

## Rust Implementation Improvements

The new Rust application addresses these issues:

### Memory Detection
- Robust `dmidecode` parser handles various output formats
- Consistently extracts part numbers, speeds, and sizes
- Properly filters out empty slots
- Reliable speed warning system

### WiFi Detection
Uses three independent detection methods:
1. `iw dev` - Active interface detection
2. `lspci` - Hardware detection via PCI bus
3. `/sys/class/net` - Kernel sysfs interface detection

This ensures WiFi is detected in nearly all states.

### User Experience
- No manual interaction required (runs automatically)
- Clean, organized GUI display
- Export to JSON for documentation
- Single portable binary (no dependencies)
- Works on any Linux with GUI support

## Historical Context

These scripts were created as a quick diagnostic tool for system builders to verify hardware configurations. They served their purpose well but had grown complex and difficult to maintain. The Rust rewrite provides a more robust, maintainable, and user-friendly solution.

## If You Need to Use the Old Scripts

While not recommended, if you need to use these scripts:

```bash
cd legacy
chmod +x menu.sh
./menu.sh
```

Note: These scripts are no longer maintained and may not work on newer systems or distributions.