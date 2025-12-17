#!/bin/bash

# Default test duration in seconds
DEFAULT_DURATION=10

# Main loop to allow testing multiple devices
while true; do
    echo "Scanning for audio capture devices..."
    echo "-------------------------------------"

    # 1. Get the list of devices into an array
    # We map lines from 'arecord -l' to a list for selection.
    # We grep for 'card' to ignore headers/empty lines.
    mapfile -t DEVICES < <(arecord -l | grep "^card")

    if [ ${#DEVICES[@]} -eq 0 ]; then
        echo "No capture devices found!"
        exit 1
    fi

    # 2. Present the menu
    PS3="Select your microphone (enter number): "
    select opt in "${DEVICES[@]}"; do
        if [[ -n "$opt" ]]; then
            echo "You selected: $opt"

            # 3. Extract Card ID and Device ID using regex
            # Matches "card X" and "device Y"
            if [[ $opt =~ card\ ([0-9]+):.*device\ ([0-9]+): ]]; then
                CARD=${BASH_REMATCH[1]}
                DEV=${BASH_REMATCH[2]}

                # Use default duration (10 seconds)
                DURATION=$DEFAULT_DURATION

                echo ""
                echo "Starting test on hw:${CARD},${DEV} for ${DURATION} seconds..."
                echo "-------------------------------------"
                echo "Speak into your microphone. The test will automatically stop."
                echo ""

                # 4. Run the command with timeout
                # Using plughw to ensure format compatibility
                timeout ${DURATION}s arecord -D plughw:${CARD},${DEV} -t raw -f S16_LE -c 2 -r 48000 -V mono /dev/null

                echo ""
                echo "-------------------------------------"
                echo "Audio test completed!"
                break
            else
                echo "Error parsing device ID. Try again."
            fi
        else
            echo "Invalid selection. Try again."
        fi
    done < /dev/tty

    # Ask if user wants to test another device
    echo ""
    echo "Would you like to test another audio device? (y/n): "
    read -r response < /dev/tty

    case "$response" in
        [yY]|[yY][eE][sS])
            echo ""
            continue
            ;;
        *)
            echo "Audio device testing complete."
            exit 0
            ;;
    esac
done
