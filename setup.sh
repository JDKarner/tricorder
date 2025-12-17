#!/bin/bash

# Tricorder Setup Script
# This script clones the repository and runs the diagnostic menu
# Designed to be run via: curl -sSL https://git.karner.dev/jdkarner/tricorder/raw/branch/main/setup.sh | bash

set -e

# Color codes
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

echo -e "${CYAN}=================================="
echo "   TRICORDER SETUP"
echo -e "==================================${NC}"
echo ""

# Repository URL
REPO_URL="https://git.karner.dev/jdkarner/tricorder.git"
CLONE_DIR="$HOME/tricorder"

# Check if git is installed
if ! command -v git &> /dev/null; then
    echo -e "${RED}Error: git is not installed${NC}"
    echo "Installing git..."
    sudo apt-get update
    sudo apt-get install -y git
fi

# Remove old clone if it exists
if [ -d "$CLONE_DIR" ]; then
    echo -e "${YELLOW}Removing existing tricorder directory...${NC}"
    rm -rf "$CLONE_DIR"
fi

# Clone the repository
echo -e "${BLUE}Cloning tricorder repository...${NC}"
if git clone "$REPO_URL" "$CLONE_DIR"; then
    echo -e "${GREEN}✓ Repository cloned successfully${NC}"
else
    echo -e "${RED}✗ Failed to clone repository${NC}"
    exit 1
fi

echo ""

# Make scripts executable
chmod +x "$CLONE_DIR/menu.sh"
chmod +x "$CLONE_DIR/system_info.sh"
chmod +x "$CLONE_DIR/input.sh"

# Change to the repository directory and run menu.sh
cd "$CLONE_DIR"
echo -e "${GREEN}Starting Tricorder diagnostics...${NC}"
echo ""

# Run the menu script with stdin redirected from terminal
bash "$CLONE_DIR/menu.sh" < /dev/tty

# Cleanup option after completion
echo ""
echo -e "${YELLOW}Would you like to remove the tricorder directory? (y/n):${NC} "
read -r response < /dev/tty

case "$response" in
    [yY]|[yY][eE][sS])
        cd "$HOME"
        rm -rf "$CLONE_DIR"
        echo -e "${GREEN}✓ Tricorder directory removed${NC}"
        ;;
    *)
        echo -e "${BLUE}Tricorder directory kept at: $CLONE_DIR${NC}"
        ;;
esac

echo ""
echo -e "${CYAN}Setup complete!${NC}"
