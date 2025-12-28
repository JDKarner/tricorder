#!/bin/bash

# System Information Gathering Script
# Collects CPU, Memory, GPU, and Storage details

# Request sudo access upfront if not already root
if [ "$EUID" -ne 0 ]; then
    echo "This script requires sudo access for detailed hardware information."
    echo "Please enter your password when prompted..."
    echo ""

    # Test sudo access and keep it alive
    if ! sudo -v; then
        echo "Failed to obtain sudo access. Some information may be limited."
        echo ""
    else
        # Keep sudo alive in background
        while true; do sudo -n true; sleep 50; kill -0 "$$" || exit; done 2>/dev/null &
    fi
fi

echo "=================================="
echo "   SYSTEM INFORMATION REPORT"
echo "=================================="
echo ""

# ==================== OS INFORMATION ====================
echo "--- OPERATING SYSTEM INFORMATION ---"

# Detect OS type and get version info
if [ -f /etc/os-release ]; then
    # Most modern Linux distributions
    . /etc/os-release
    echo "OS: $NAME"
    echo "Version: $VERSION"
    echo "Kernel: $(uname -r)"
elif [ -f /etc/lsb-release ]; then
    # Older Ubuntu/Debian systems
    . /etc/lsb-release
    echo "OS: $DISTRIB_ID"
    echo "Version: $DISTRIB_RELEASE ($DISTRIB_CODENAME)"
    echo "Kernel: $(uname -r)"
elif [ -f /etc/redhat-release ]; then
    # Red Hat based systems
    echo "OS: $(cat /etc/redhat-release)"
    echo "Kernel: $(uname -r)"
else
    # Fallback
    echo "OS: $(uname -s)"
    echo "Version: $(uname -r)"
fi

echo ""

# ==================== CPU INFORMATION ====================
echo "--- CPU INFORMATION ---"

# CPU Model
cpu_model=$(lscpu | grep "Model name:" | sed 's/Model name:\s*//')
if [ -z "$cpu_model" ]; then
    cpu_model=$(cat /proc/cpuinfo | grep "model name" | head -n1 | cut -d':' -f2 | sed 's/^\s*//')
fi
echo "CPU Model: $cpu_model"

# Core Count
core_count=$(lscpu | grep "^CPU(s):" | awk '{print $2}')
if [ -z "$core_count" ]; then
    core_count=$(nproc)
fi
echo "Core Count: $core_count"

echo ""

# ==================== MEMORY INFORMATION ====================
echo "--- MEMORY INFORMATION ---"

# Total Memory Capacity (using awk instead of bc)
total_memory_kb=$(grep MemTotal /proc/meminfo | awk '{print $2}')
total_memory_gb=$(awk "BEGIN {printf \"%.2f\", $total_memory_kb / 1024 / 1024}")
echo "Total Memory Capacity: ${total_memory_gb} GB"

# Memory details from dmidecode (requires root/sudo)
if command -v dmidecode &> /dev/null; then
    if [ "$EUID" -eq 0 ] || sudo -n true 2>/dev/null; then
        echo ""
        echo "Memory Module Details:"

        # Use sudo if not root
        DMI_CMD="dmidecode"
        if [ "$EUID" -ne 0 ]; then
            DMI_CMD="sudo dmidecode"
        fi

        # Get memory device information
        $DMI_CMD -t memory | awk '
        BEGIN { module=0 }
        /Memory Device/ { module++; in_device=1; size=""; speed=""; part=""; locator=""; bank=""; next }
        in_device && /^\s*Size:/ { size=$0; gsub(/^\s*Size:\s*/, "", size) }
        in_device && /^\s*Speed:/ { speed=$0; gsub(/^\s*Speed:\s*/, "", speed) }
        in_device && /^\s*Part Number:/ { part=$0; gsub(/^\s*Part Number:\s*/, "", part); gsub(/^\s+$/, "", part) }
        in_device && /^\s*Locator:/ { locator=$0; gsub(/^\s*Locator:\s*/, "", locator) }
        in_device && /^\s*Bank Locator:/ { bank=$0; gsub(/^\s*Bank Locator:\s*/, "", bank) }
        in_device && /^\s*$/ {
            if (size !~ /No Module Installed/ && size != "") {
                if (bank != "") {
                    print "  Module " module " (" locator " - " bank "):"
                } else {
                    print "  Module " module " (" locator "):"
                }
                print "    Model Number: " part
                print "    Size: " size
                print "    Configured Speed: " speed
                # Extract numeric speed value
                split(speed, arr, " ")
                speed_val = arr[1]
                if (speed_val ~ /^[0-9]+$/ && speed_val+0 < 5600) {
                    print "    ⚠️  WARNING: Memory speed (" speed_val " MT/s) is below 5600 MT/s"
                }
                print ""
            }
            in_device=0
        }
        '
    else
        echo ""
        echo "⚠️  Note: Memory module details require root/sudo privileges"
        echo "    Run with sudo for memory model numbers and configured speeds"
    fi
else
    echo ""
    echo "⚠️  dmidecode not found. Install dmidecode for detailed memory information"
fi

echo ""

# ==================== GPU INFORMATION ====================
echo "--- GPU INFORMATION ---"

# Check for NVIDIA GPUs
if command -v nvidia-smi &> /dev/null; then
    nvidia_output=$(nvidia-smi --query-gpu=name --format=csv,noheader 2>/dev/null)
    if [ -n "$nvidia_output" ]; then
        echo "NVIDIA dGPU(s):"
        echo "$nvidia_output" | while read -r gpu; do
            echo "  - $gpu"
        done
    fi
fi

# Check for AMD GPUs using lspci (filter to only VGA/Display/3D controllers)
amd_gpus=$(lspci | grep -E "VGA compatible controller|Display controller|3D controller" | grep -iE "AMD|ATI" | grep -iv "Audio" | grep -iv "NVIDIA")
if [ -n "$amd_gpus" ]; then
    echo "AMD GPU(s):"
    echo "$amd_gpus" | while read -r line; do
        gpu_name=$(echo "$line" | sed 's/.*: //')
        echo "  - $gpu_name"
    done
fi

# Check for Intel iGPU
intel_gpus=$(lspci | grep -E "VGA compatible controller|Display controller|3D controller" | grep -i "Intel" | grep -iv "Audio")
if [ -n "$intel_gpus" ]; then
    echo "Intel iGPU:"
    echo "$intel_gpus" | while read -r line; do
        gpu_name=$(echo "$line" | sed 's/.*: //')
        echo "  - $gpu_name"
    done
fi

# Fallback: List all GPUs if no specific ones found above
if ! command -v nvidia-smi &> /dev/null && [ -z "$amd_gpus" ] && [ -z "$intel_gpus" ]; then
    all_gpus=$(lspci | grep -E "VGA compatible controller|Display controller|3D controller" | grep -iv "Audio")
    if [ -n "$all_gpus" ]; then
        echo "Detected GPU(s):"
        echo "$all_gpus" | while read -r line; do
            gpu_name=$(echo "$line" | sed 's/.*: //')
            echo "  - $gpu_name"
        done
    else
        echo "No GPU detected"
    fi
fi

echo ""

# ==================== WIFI INFORMATION ====================
echo "--- WIFI DEVICES ---"

# Check for wireless devices using multiple methods
wifi_found=0

# Method 1: Use iw if available (most reliable for modern systems)
if command -v iw &> /dev/null; then
    wifi_devices=$(iw dev 2>/dev/null | grep Interface | awk '{print $2}')
    if [ -n "$wifi_devices" ]; then
        wifi_found=1
        echo "$wifi_devices" | while read -r interface; do
            echo "Interface: $interface"

            # Get device info from iw
            iw_info=$(iw dev "$interface" info 2>/dev/null)

            # Get MAC address
            mac=$(echo "$iw_info" | grep addr | awk '{print $2}')
            if [ -n "$mac" ]; then
                echo "  MAC Address: $mac"
            fi

            # Get driver info from ethtool or sysfs
            if [ -f "/sys/class/net/$interface/device/uevent" ]; then
                driver=$(basename "$(readlink -f /sys/class/net/$interface/device/driver 2>/dev/null)" 2>/dev/null)
                if [ -n "$driver" ]; then
                    echo "  Driver: $driver"
                fi
            fi

            # Get hardware info from lspci
            pci_addr=$(basename "$(readlink -f /sys/class/net/$interface/device 2>/dev/null)" 2>/dev/null)
            if [ -n "$pci_addr" ]; then
                hw_info=$(lspci -s "$pci_addr" 2>/dev/null | sed 's/.*: //')
                if [ -n "$hw_info" ]; then
                    echo "  Hardware: $hw_info"
                fi
            fi

            # Check if interface is up
            state=$(ip link show "$interface" 2>/dev/null | grep -o "state [A-Z]*" | awk '{print $2}')
            if [ -n "$state" ]; then
                echo "  State: $state"
            fi

            echo ""
        done

        # Warning for when WiFi IS detected
        echo "⚠️  VERIFICATION REQUIRED: WiFi hardware detected on this system"
        echo "   Please confirm against the order:"
        echo "   - Is WiFi supposed to be present in this build?"
        echo "   - If WiFi should be removed, physically remove the WiFi card"
        echo ""
    fi
fi

# Method 2: Fallback to lspci for wireless network controllers
if [ $wifi_found -eq 0 ]; then
    wifi_hardware=$(lspci | grep -i "network controller.*wireless\|wireless.*network" | grep -iv "Audio")
    if [ -n "$wifi_hardware" ]; then
        wifi_found=1
        echo "Detected WiFi Hardware:"
        echo "$wifi_hardware" | while read -r line; do
            hw_name=$(echo "$line" | sed 's/.*: //')
            echo "  - $hw_name"
        done
        echo ""
        echo "  Note: Install 'iw' package for detailed interface information"
        echo ""
        echo "⚠️  VERIFICATION REQUIRED: WiFi hardware detected on this system"
        echo "   Please confirm with customer:"
        echo "   - Is WiFi supposed to be present in this build?"
        echo "   - If WiFi should be removed, physically remove the WiFi card"
        echo ""
    fi
fi

# If still nothing found
if [ $wifi_found -eq 0 ]; then
    echo "No WiFi devices detected"
    echo ""
    echo "⚠️  VERIFICATION REQUIRED: No WiFi hardware found on this system"
    echo "   Please confirm with customer:"
    echo "   - Is WiFi supposed to be absent in this build?"
    echo "   - If WiFi should be present, check:"
    echo "     • WiFi card is properly installed and connected"
    echo "     • BIOS/UEFI settings have wireless enabled"
    echo "     • Hardware has not been accidentally removed"
    echo ""
fi

echo ""

# ==================== STORAGE INFORMATION ====================
echo "--- STORAGE INFORMATION ---"

# List all block devices
lsblk -d -o NAME,SIZE,MODEL,TYPE | grep disk | while read -r name size model type; do
    echo "Drive: /dev/$name"
    echo "  Model: $model"
    echo "  Capacity: $size"

    # Get partitions and filesystems for this drive
    echo "  Partitions:"
    lsblk -o NAME,SIZE,FSTYPE,MOUNTPOINT "/dev/$name" | tail -n +2 | while read -r pname psize pfstype pmount; do
        # Skip the main disk line (it will be listed first without indent)
        if [[ "$pname" == "$name" ]]; then
            continue
        fi

        # Remove tree characters from partition name
        clean_pname=$(echo "$pname" | sed 's/[├─└│ ]//g')

        if [ -z "$pfstype" ]; then
            pfstype="(no filesystem)"
        fi

        if [ -z "$pmount" ]; then
            pmount="(not mounted)"
        fi

        echo "    - /dev/$clean_pname: $psize, Filesystem: $pfstype, Mount: $pmount"
    done
    echo ""
done

# Additional storage details using smartctl if available
if command -v smartctl &> /dev/null; then
    echo "--- DETAILED DRIVE INFORMATION (smartctl) ---"
    for drive in $(lsblk -d -o NAME,TYPE | grep disk | awk '{print $1}'); do
        echo "Drive: /dev/$drive"

        # Try to get smart info (may require sudo)
        if [ "$EUID" -eq 0 ] || sudo -n true 2>/dev/null; then
            SMART_CMD="smartctl"
            if [ "$EUID" -ne 0 ]; then
                SMART_CMD="sudo smartctl"
            fi

            smart_info=$($SMART_CMD -i "/dev/$drive" 2>/dev/null)
            if [ $? -eq 0 ]; then
                echo "$smart_info" | grep -E "Device Model:|Model Number:|Serial Number:|User Capacity:|Rotation Rate:" | sed 's/^/  /'
            fi
        else
            echo "  (Run with sudo for detailed SMART information)"
        fi
        echo ""
    done
else
    echo "⚠️  smartctl not found. Install smartmontools for additional drive details"
fi

echo "=================================="
echo "   END OF REPORT"
echo "=================================="
