#!/bin/bash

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
            
            echo "Starting test on hw:${CARD},${DEV}..."
            echo "-------------------------------------"
            echo "Press Ctrl+C to stop."
            
            # 4. Run the command
            # Using plughw to ensure format compatibility
            arecord -D plughw:${CARD},${DEV} -t raw -f S16_LE -c 2 -r 48000 -V mono /dev/null
            break
        else
            echo "Error parsing device ID. Try again."
        fi
    else
        echo "Invalid selection. Try again."
    fi
done
