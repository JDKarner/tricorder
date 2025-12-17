#!/bin/bash

# Interactive Menu for Tricorder Scripts
# Runs system_info.sh first, then prompts for input.sh

# Don't exit on error for dependency checks
set +e

# Color codes for better UX
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Get the directory where this script is located
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Array to track installed packages
INSTALLED_PACKAGES=()

# Function to check if smartmontools is installed
is_smartmontools_installed() {
    smartctl --version &>/dev/null
    return $?
}

# Function to check if alsa-utils is installed
is_alsa_utils_installed() {
    alsactl --version &>/dev/null
    return $?
}

# Function to install missing packages
install_dependencies() {
    local missing_packages=()

    echo -e "${BLUE}Checking dependencies...${NC}"
    echo ""

    # Check smartmontools
    if ! is_smartmontools_installed; then
        missing_packages+=("smartmontools")
        echo -e "${YELLOW}  ✗ smartmontools (not installed)${NC}"
    else
        echo -e "${GREEN}  ✓ smartmontools${NC}"
    fi

    # Check alsa-utils
    if ! is_alsa_utils_installed; then
        missing_packages+=("alsa-utils")
        echo -e "${YELLOW}  ✗ alsa-utils (not installed)${NC}"
    else
        echo -e "${GREEN}  ✓ alsa-utils${NC}"
    fi

    if [ ${#missing_packages[@]} -gt 0 ]; then
        echo ""
        echo -e "${YELLOW}Missing packages: ${missing_packages[*]}${NC}"
        echo -e "${YELLOW}These packages are required for full functionality.${NC}"
        echo ""
        echo -e "${YELLOW}Do you want to install them now? (y/n):${NC} "
        read -r response < /dev/tty

        case "$response" in
            [yY]|[yY][eE][sS])
                echo ""
                echo -e "${BLUE}Installing missing packages...${NC}"

                # Update package list
                if sudo apt-get update; then
                    # Try to install each package
                    for package in "${missing_packages[@]}"; do
                        echo -e "${BLUE}Installing $package...${NC}"
                        if sudo apt-get install -y "$package"; then
                            INSTALLED_PACKAGES+=("$package")
                            echo -e "${GREEN}✓ $package installed${NC}"
                        else
                            echo -e "${RED}✗ Failed to install $package${NC}"
                        fi
                    done

                    if [ ${#INSTALLED_PACKAGES[@]} -gt 0 ]; then
                        echo ""
                        echo -e "${GREEN}Successfully installed: ${INSTALLED_PACKAGES[*]}${NC}"
                    fi
                else
                    echo -e "${RED}Failed to update package list${NC}"
                    echo -e "${YELLOW}Continuing anyway...${NC}"
                fi
                ;;
            *)
                echo ""
                echo -e "${YELLOW}Skipping package installation. Some features may not work properly.${NC}"
                ;;
        esac
    else
        echo ""
        echo -e "${GREEN}All required packages are already installed!${NC}"
    fi

    echo ""
}

# Clear screen for clean presentation
clear

echo -e "${CYAN}=================================="
echo "   TRICORDER DIAGNOSTIC SUITE"
echo -e "==================================${NC}"
echo ""

# Check and install dependencies
install_dependencies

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
echo -e "${YELLOW}Press Enter to start system diagnostics...${NC}"
read -r < /dev/tty

echo ""

# Run system_info.sh with error handling
set -e  # Enable exit on error for script execution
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
read -r response < /dev/tty

case "$response" in
    [yY]|[yY][eE][sS])
        echo ""
        echo -e "${GREEN}Starting audio device testing...${NC}"
        echo ""

        # Run input.sh with stdin redirected from terminal
        if bash "$SCRIPT_DIR/input.sh" < /dev/tty; then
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

# Offer to remove installed packages
if [ ${#INSTALLED_PACKAGES[@]} -gt 0 ]; then
    echo -e "${YELLOW}The following packages were installed for this diagnostic:${NC}"
    for package in "${INSTALLED_PACKAGES[@]}"; do
        echo "  - $package"
    done
    echo ""
    echo -e "${YELLOW}Would you like to remove them? (y/n):${NC} "
    read -r response < /dev/tty

    case "$response" in
        [yY]|[yY][eE][sS])
            echo ""
            echo -e "${BLUE}Removing installed packages...${NC}"
            for package in "${INSTALLED_PACKAGES[@]}"; do
                echo -e "${BLUE}Removing $package...${NC}"
                if sudo apt-get remove -y "$package"; then
                    echo -e "${GREEN}✓ $package removed${NC}"
                else
                    echo -e "${RED}✗ Failed to remove $package${NC}"
                fi
            done

            # Offer to autoremove dependencies
            echo ""
            echo -e "${YELLOW}Run apt-get autoremove to clean up unused dependencies? (y/n):${NC} "
            read -r response < /dev/tty
            case "$response" in
                [yY]|[yY][eE][sS])
                    sudo apt-get autoremove -y
                    echo -e "${GREEN}✓ Cleanup complete${NC}"
                    ;;
            esac
            ;;
        *)
            echo ""
            echo -e "${BLUE}Packages kept installed for future use${NC}"
            ;;
    esac
    echo ""
fi

exit 0
