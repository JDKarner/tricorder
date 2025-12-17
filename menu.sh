#!/bin/bash

# Interactive Menu for Tricorder Scripts
# Runs system_info.sh first, then prompts for input.sh

set -e  # Exit on error

# Color codes for better UX
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Get the directory where this script is located
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Clear screen for clean presentation
clear

echo -e "${CYAN}=================================="
echo "   TRICORDER DIAGNOSTIC SUITE"
echo -e "==================================${NC}"
echo ""

# Check if required scripts exist
if [ ! -f "$SCRIPT_DIR/system_info.sh" ]; then
    echo -e "${RED}Error: system_info.sh not found in $SCRIPT_DIR${NC}"
    exit 1
fi

if [ ! -f "$SCRIPT_DIR/input.sh" ]; then
    echo -e "${RED}Error: input.sh not found in $SCRIPT_DIR${NC}"
    exit 1
fi

# Make sure scripts are executable
chmod +x "$SCRIPT_DIR/system_info.sh" 2>/dev/null || true
chmod +x "$SCRIPT_DIR/input.sh" 2>/dev/null || true

echo -e "${BLUE}Step 1: System Information Gathering${NC}"
echo "This will collect information about your system (CPU, Memory, GPU, Storage)"
echo ""
echo -e "${YELLOW}Press Enter to continue...${NC}"
read -r

echo ""

# Run system_info.sh
if bash "$SCRIPT_DIR/system_info.sh"; then
    echo ""
    echo -e "${GREEN}✓ System information gathering completed successfully${NC}"
else
    echo ""
    echo -e "${RED}✗ System information gathering failed${NC}"
    exit 1
fi

echo ""
echo -e "${CYAN}----------------------------------${NC}"
echo ""

# Prompt for confirmation before running input.sh
echo -e "${BLUE}Step 2: Audio Device Testing${NC}"
echo "This will scan for audio capture devices and allow you to test your microphone"
echo ""
echo -e "${YELLOW}Do you want to proceed with audio device testing? (y/n):${NC} "
read -r response

case "$response" in
    [yY]|[yY][eE][sS])
        echo ""
        echo -e "${GREEN}Starting audio device testing...${NC}"
        echo ""

        # Run input.sh
        if bash "$SCRIPT_DIR/input.sh"; then
            echo ""
            echo -e "${GREEN}✓ Audio device testing completed${NC}"
        else
            echo ""
            echo -e "${YELLOW}Note: Audio device testing was interrupted or encountered an issue${NC}"
        fi
        ;;
    *)
        echo ""
        echo -e "${YELLOW}Audio device testing skipped${NC}"
        ;;
esac

echo ""
echo -e "${CYAN}=================================="
echo "   DIAGNOSTICS COMPLETE"
echo -e "==================================${NC}"
echo ""

exit 0
