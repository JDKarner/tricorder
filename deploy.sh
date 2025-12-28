#!/bin/bash
# Deployment script for Tricorder
# This script helps prepare the binary for distribution

set -e

BINARY_NAME="tricorder"
RELEASE_DIR="target/release"
DEPLOY_DIR="deploy"

echo "=================================="
echo "   TRICORDER DEPLOYMENT SCRIPT"
echo "=================================="
echo ""

# Check if release binary exists
if [ ! -f "$RELEASE_DIR/$BINARY_NAME" ]; then
    echo "❌ Release binary not found. Building now..."
    echo ""
    cargo build --release
    echo ""
fi

# Create deploy directory
mkdir -p "$DEPLOY_DIR"

# Copy binary
echo "📦 Copying binary to deploy directory..."
cp "$RELEASE_DIR/$BINARY_NAME" "$DEPLOY_DIR/"

# Strip binary if not already stripped
echo "🔧 Stripping binary (if needed)..."
strip "$DEPLOY_DIR/$BINARY_NAME" 2>/dev/null || echo "   (already stripped)"

# Make executable
chmod +x "$DEPLOY_DIR/$BINARY_NAME"

# Get binary size
BINARY_SIZE=$(du -h "$DEPLOY_DIR/$BINARY_NAME" | cut -f1)
echo "✅ Binary prepared: $BINARY_SIZE"
echo ""

# Create download script
cat > "$DEPLOY_DIR/install.sh" << 'EOF'
#!/bin/bash
# Quick install script for Tricorder

DOWNLOAD_URL="https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder"
INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="tricorder"

echo "Installing Tricorder System Diagnostic Tool..."
echo ""

# Create directory if it doesn't exist
mkdir -p "$INSTALL_DIR"

# Download binary
echo "Downloading..."
if command -v curl &> /dev/null; then
    curl -sSL "$DOWNLOAD_URL" -o "$INSTALL_DIR/$BINARY_NAME"
elif command -v wget &> /dev/null; then
    wget -q "$DOWNLOAD_URL" -O "$INSTALL_DIR/$BINARY_NAME"
else
    echo "❌ Error: Neither curl nor wget found. Please install one of them."
    exit 1
fi

# Make executable
chmod +x "$INSTALL_DIR/$BINARY_NAME"

echo "✅ Tricorder installed to $INSTALL_DIR/$BINARY_NAME"
echo ""
echo "To run: $INSTALL_DIR/$BINARY_NAME"
echo ""

# Check if directory is in PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo "⚠️  Note: $INSTALL_DIR is not in your PATH"
    echo "   Add this line to your ~/.bashrc or ~/.zshrc:"
    echo "   export PATH=\"\$HOME/.local/bin:\$PATH\""
fi
EOF

chmod +x "$DEPLOY_DIR/install.sh"
echo "✅ Install script created: deploy/install.sh"
echo ""

# Create one-liner download script
cat > "$DEPLOY_DIR/one-liner.txt" << 'EOF'
# One-liner installation (copy and paste this):
curl -sSL https://git.karner.dev/jdkarner/tricorder/releases/latest/download/install.sh | bash

# Or for temporary run (downloads to /tmp and runs):
curl -sSL https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder -o /tmp/tricorder && chmod +x /tmp/tricorder && /tmp/tricorder
EOF

echo "✅ One-liner commands saved: deploy/one-liner.txt"
echo ""

# Generate QR code instructions
cat > "$DEPLOY_DIR/QR_GENERATION.md" << 'EOF'
# QR Code Generation for Tricorder

## Purpose
Generate a QR code that technicians can scan to quickly download and run Tricorder without typing URLs.

## Option 1: Using qrencode (Recommended)

### Install qrencode
```bash
# Debian/Ubuntu
sudo apt-get install qrencode

# Fedora/RHEL
sudo dnf install qrencode

# Arch
sudo pacman -S qrencode
```

### Generate QR Code for Direct Download
```bash
# Terminal output (for display on screen)
qrencode -t ANSIUTF8 'https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder'

# PNG file (for printing)
qrencode -t PNG -o tricorder-download.png -s 10 'https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder'

# SVG file (scalable for any size)
qrencode -t SVG -o tricorder-download.svg 'https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder'
```

### Generate QR Code for Install Script
```bash
# One-liner that downloads and installs
qrencode -t PNG -o tricorder-install.png -s 10 'curl -sSL https://git.karner.dev/jdkarner/tricorder/releases/latest/download/install.sh | bash'

# For display on screen/monitor at build station
qrencode -t ANSIUTF8 'curl -sSL https://git.karner.dev/jdkarner/tricorder/releases/latest/download/install.sh | bash'
```

## Option 2: Online QR Code Generator

1. Visit: https://www.qr-code-generator.com/ or https://qr.io/
2. Select "URL" type
3. Enter: `https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder`
4. Download as PNG or SVG
5. Print or display at build station

## Option 3: Using Python

```python
import qrcode

# Create QR code
qr = qrcode.QRCode(version=1, box_size=10, border=5)
qr.add_data('https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder')
qr.make(fit=True)

# Save as image
img = qr.make_image(fill_color="black", back_color="white")
img.save("tricorder-qr.png")
```

## Workflow for Technicians

### Setup at Build Station:
1. Generate QR code (using any method above)
2. Display QR code on monitor or print and post at station
3. Ensure build station has internet access

### During Build Process:
1. Technician scans QR code with phone
2. Phone opens download link
3. Technician can either:
   - **Option A**: Share link to build station computer (via email, chat, etc.)
   - **Option B**: Download directly on build station by typing short URL
   - **Option C**: If QR leads to install script, run command on build station

### Recommended Setup:
Create a landing page at a short URL (e.g., `tools.company.com/tricorder`) that:
- Automatically detects OS
- Provides download button
- Shows installation instructions
- Has one-liner copy/paste command

Then QR code points to: `tools.company.com/tricorder`

## For Internal Network (No Internet Access)

If build stations don't have internet access:

1. Host Tricorder on internal network server
2. Generate QR code pointing to internal URL
3. Example: `qrencode -t PNG -o internal-qr.png 'http://buildtools.local/tricorder'`

## Testing the QR Code

1. Generate QR code
2. Scan with phone camera
3. Verify it opens correct URL
4. Test download on a test machine
5. Confirm binary runs without errors

## Printing Recommendations

- **Size**: At least 2x2 inches (5x5 cm) for easy scanning
- **Format**: PNG or SVG (SVG scales better)
- **Colors**: Black on white works best
- **Placement**: At eye level, well-lit area
- **Include**: Text below QR code explaining what it does

### Sample Poster Text:
```
┌────────────────────────────────┐
│                                │
│         [QR CODE HERE]         │
│                                │
├────────────────────────────────┤
│   TRICORDER DIAGNOSTIC TOOL    │
│                                │
│   Scan to download             │
│   System verification utility  │
│                                │
│   Requirements:                │
│   • Linux OS                   │
│   • Terminal access            │
└────────────────────────────────┘
```

## Advanced: Dynamic QR Code with Auto-Run

For a fully automated experience, create a shell script on a web server:

```bash
#!/bin/bash
# auto-tricorder.sh - Hosted on web server

wget -q https://git.karner.dev/jdkarner/tricorder/releases/latest/download/tricorder -O /tmp/tricorder
chmod +x /tmp/tricorder
/tmp/tricorder
```

Then QR code points to:
```bash
curl -sSL https://your-server.com/auto-tricorder.sh | bash
```

This allows technicians to scan → paste command → automatic download and launch.
EOF

echo "✅ QR code generation guide created: deploy/QR_GENERATION.md"
echo ""

# Create checksums
echo "🔒 Generating checksums..."
cd "$DEPLOY_DIR"
sha256sum "$BINARY_NAME" > "$BINARY_NAME.sha256"
md5sum "$BINARY_NAME" > "$BINARY_NAME.md5"
cd - > /dev/null

echo "✅ Checksums created"
echo ""

# Summary
echo "=================================="
echo "   DEPLOYMENT READY"
echo "=================================="
echo ""
echo "Files in deploy/ directory:"
echo "  • tricorder                  - Main binary ($BINARY_SIZE)"
echo "  • tricorder.sha256           - SHA256 checksum"
echo "  • tricorder.md5              - MD5 checksum"
echo "  • install.sh                 - Installation script"
echo "  • one-liner.txt              - Copy-paste commands"
echo "  • QR_GENERATION.md           - QR code instructions"
echo ""
echo "Next steps:"
echo "  1. Test the binary: ./deploy/tricorder"
echo "  2. Upload to release page"
echo "  3. Generate QR code (see deploy/QR_GENERATION.md)"
echo "  4. Test install script from download URL"
echo ""
echo "Quick test:"
echo "  ./deploy/tricorder"
echo ""
