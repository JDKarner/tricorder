#!/bin/bash
# Quick test script to verify tricorder detection capabilities

echo "=================================="
echo "   TRICORDER DETECTION TEST"
echo "=================================="
echo ""

echo "1. Testing Storage Detection (should show all real drives, not zram/loop)"
echo "---"
lsblk -d -n -o NAME,SIZE,MODEL,TYPE | grep disk | grep -v zram | grep -v loop | grep -v ram
echo ""

echo "2. Testing WiFi Detection Methods"
echo "---"
echo "Method 1 (iw dev):"
iw dev 2>/dev/null | grep Interface || echo "  No active interfaces"
echo ""
echo "Method 2 (lspci):"
lspci | grep -i "wireless\|network controller.*wireless" || echo "  No WiFi hardware via lspci"
echo ""
echo "Method 3 (sysfs):"
ls /sys/class/net/*/wireless 2>/dev/null | sed 's|/sys/class/net/||;s|/wireless||' || echo "  No wireless in sysfs"
echo ""

echo "3. Testing Audio Device Detection"
echo "---"
if command -v arecord &> /dev/null; then
    arecord -l 2>/dev/null | grep "^card" | head -5
else
    echo "  arecord not found (install alsa-utils)"
fi
echo ""

echo "4. Testing Memory Detection (requires root)"
echo "---"
if command -v dmidecode &> /dev/null; then
    if [ "$EUID" -eq 0 ] || sudo -n true 2>/dev/null; then
        echo "  dmidecode available with privileges"
        if [ "$EUID" -eq 0 ]; then
            dmidecode -t memory | grep -E "Part Number:|Size:|Speed:" | head -9
        else
            sudo dmidecode -t memory | grep -E "Part Number:|Size:|Speed:" | head -9
        fi
    else
        echo "  dmidecode available but needs sudo/root"
    fi
else
    echo "  dmidecode not found (install dmidecode)"
fi
echo ""

echo "5. Testing GPU Detection"
echo "---"
lspci | grep -E "VGA|Display|3D" | grep -v Audio
echo ""

echo "=================================="
echo "Now run: ./target/release/tricorder"
echo "=================================="
