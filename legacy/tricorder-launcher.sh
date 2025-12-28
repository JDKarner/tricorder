#!/bin/bash
# Tricorder Launcher Script
# Handles privilege escalation for optimal hardware detection

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARY_NAME="tricorder"
BINARY_PATH="$SCRIPT_DIR/$BINARY_NAME"

# Color codes
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}Starting Tricorder System Diagnostic Tool...${NC}"
echo ""

# Check if binary exists
if [ ! -f "$BINARY_PATH" ]; then
    echo -e "${RED}❌ Error: Tricorder binary not found at $BINARY_PATH${NC}"
    echo ""
    echo "Please ensure the binary is in the same directory as this script."
    exit 1
fi

# Check if binary is executable
if [ ! -x "$BINARY_PATH" ]; then
    echo -e "${YELLOW}Making binary executable...${NC}"
    chmod +x "$BINARY_PATH" 2>/dev/null || {
        echo -e "${RED}❌ Error: Cannot make binary executable${NC}"
        exit 1
    }
fi

# Function to check if we have sudo access
check_sudo() {
    sudo -n true 2>/dev/null
    return $?
}

# Function to check if pkexec is available
check_pkexec() {
    command -v pkexec &> /dev/null
    return $?
}

echo -e "${BLUE}Checking system requirements...${NC}"
echo ""

# Check for dmidecode (needed for memory info)
if ! command -v dmidecode &> /dev/null; then
    echo -e "${YELLOW}⚠️  Warning: dmidecode not found${NC}"
    echo "   Memory module details will not be available."
    echo "   Install with: sudo apt-get install dmidecode"
    echo ""
fi

# Check for lspci (needed for GPU/WiFi detection)
if ! command -v lspci &> /dev/null; then
    echo -e "${YELLOW}⚠️  Warning: lspci not found${NC}"
    echo "   GPU and WiFi detection may be limited."
    echo "   Install with: sudo apt-get install pciutils"
    echo ""
fi

# Check for iw (needed for WiFi detection)
if ! command -v iw &> /dev/null; then
    echo -e "${YELLOW}⚠️  Warning: iw not found${NC}"
    echo "   WiFi interface detection may be limited."
    echo "   Install with: sudo apt-get install iw"
    echo ""
fi

# Determine privilege escalation method
LAUNCH_CMD="$BINARY_PATH"
NEED_PRIVILEGES=false

# Check if we need elevated privileges for detailed info
if command -v dmidecode &> /dev/null; then
    NEED_PRIVILEGES=true
fi

if [ "$NEED_PRIVILEGES" = true ]; then
    echo -e "${BLUE}Enhanced hardware detection requires elevated privileges.${NC}"
    echo ""
    echo "This allows Tricorder to:"
    echo "  • Read detailed memory module information (part numbers, speeds)"
    echo "  • Access SMART disk information"
    echo "  • Detect all hardware components accurately"
    echo ""

    # Check what privilege escalation is available
    if [ "$EUID" -eq 0 ]; then
        echo -e "${GREEN}✓ Running as root${NC}"
        LAUNCH_CMD="$BINARY_PATH"
    elif check_pkexec; then
        echo -e "${GREEN}✓ Using pkexec for privilege escalation${NC}"
        echo ""
        echo -e "${YELLOW}A password dialog will appear. Please authenticate.${NC}"
        sleep 1
        LAUNCH_CMD="pkexec $BINARY_PATH"
    elif check_sudo; then
        echo -e "${GREEN}✓ Using sudo for privilege escalation${NC}"
        LAUNCH_CMD="sudo $BINARY_PATH"
    else
        echo -e "${YELLOW}⚠️  No privilege escalation available${NC}"
        echo ""
        echo "Would you like to:"
        echo "  1) Run without elevated privileges (limited info)"
        echo "  2) Try sudo (will prompt for password)"
        echo "  3) Cancel"
        echo ""
        read -p "Enter choice (1-3): " choice

        case $choice in
            1)
                echo -e "${BLUE}Running in limited mode...${NC}"
                LAUNCH_CMD="$BINARY_PATH"
                ;;
            2)
                echo -e "${BLUE}Attempting to run with sudo...${NC}"
                LAUNCH_CMD="sudo $BINARY_PATH"
                ;;
            3)
                echo -e "${YELLOW}Cancelled by user${NC}"
                exit 0
                ;;
            *)
                echo -e "${RED}Invalid choice. Exiting.${NC}"
                exit 1
                ;;
        esac
    fi
else
    echo -e "${GREEN}✓ All checks passed${NC}"
fi

echo ""
echo -e "${GREEN}Launching Tricorder...${NC}"
echo ""

# Launch the application
eval $LAUNCH_CMD

EXIT_CODE=$?

if [ $EXIT_CODE -ne 0 ]; then
    echo ""
    echo -e "${RED}❌ Tricorder exited with error code: $EXIT_CODE${NC}"
    exit $EXIT_CODE
fi

echo ""
echo -e "${GREEN}✓ Tricorder closed successfully${NC}"
exit 0
