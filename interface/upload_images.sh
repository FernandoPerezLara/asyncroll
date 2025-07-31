#!/bin/bash

# Configuration
API_URL="http://localhost:3000/image"
IMAGES_DIR="./data/images"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to get file extension
get_extension() {
    echo "${1##*.}" | tr '[:upper:]' '[:lower:]'
}

# Function to get MIME type from extension
get_mime_type() {
    local ext="$1"
    case "$ext" in
        jpg|jpeg) echo "image/jpeg" ;;
        png) echo "image/png" ;;
        gif) echo "image/gif" ;;
        bmp) echo "image/bmp" ;;
        webp) echo "image/webp" ;;
        *) echo "application/octet-stream" ;;
    esac
}

# Function to encode file to base64
encode_to_base64() {
  base64 -i "$1"
}

# Function to upload image
upload_image() {
    local file_path="$1"
    local filename=$(basename "$file_path")
    local name_without_ext="${filename%.*}"
    local extension=$(get_extension "$filename")
    local mime_type=$(get_mime_type "$extension")

    echo -e "${YELLOW}Processing: $filename${NC}"

    # Encode image to base64
    local base64_data=$(encode_to_base64 "$file_path")

    if [ -z "$base64_data" ]; then
        echo -e "${RED}Error: Failed to encode $filename to base64${NC}"
        return 1
    fi

    # Create JSON payload
    local json_payload=$(cat <<EOF
{
    "name": "$name_without_ext",
    "type": "$mime_type",
    "data": "$base64_data"
}
EOF
)

    # Make POST request
    local response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$json_payload" \
        "$API_URL")

    # Extract HTTP status code (last line)
    local http_code=$(echo "$response" | tail -n1)
    local response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 201 ]; then
        echo -e "${GREEN}✓ Successfully uploaded: $filename${NC}"
    else
        echo -e "${RED}✗ Failed to upload: $filename (HTTP $http_code)${NC}"
        echo -e "${RED}Response: $response_body${NC}"
        return 1
    fi
}

# Main script
main() {
    echo "Starting image upload process..."
    echo "Images directory: $IMAGES_DIR"
    echo "API endpoint: $API_URL"
    echo "----------------------------------------"

    # Check if images directory exists
    if [ ! -d "$IMAGES_DIR" ]; then
        echo -e "${RED}Error: Directory $IMAGES_DIR does not exist${NC}"
        exit 1
    fi

    # Check if curl is available
    if ! command -v curl &> /dev/null; then
        echo -e "${RED}Error: curl is not installed${NC}"
        exit 1
    fi

    # Check if base64 is available
    if ! command -v base64 &> /dev/null; then
        echo -e "${RED}Error: base64 is not installed${NC}"
        exit 1
    fi

    # Test API connectivity
    echo "Testing API connectivity..."
    if ! curl -s --connect-timeout 5 "$API_URL" > /dev/null; then
        echo -e "${RED}Error: Cannot connect to API at $API_URL${NC}"
        echo "Make sure your server is running"
        exit 1
    fi

    # Counter variables
    local total_files=0
    local successful_uploads=0
    local failed_uploads=0

    # Process all image files
    for file in "$IMAGES_DIR"/*.{jpg,jpeg,png,gif,bmp,webp,JPG,JPEG,PNG,GIF,BMP,WEBP}; do
        # Skip if no files match the pattern
        [ -e "$file" ] || continue

        total_files=$((total_files + 1))

        if upload_image "$file"; then
            successful_uploads=$((successful_uploads + 1))
        else
            failed_uploads=$((failed_uploads + 1))
        fi

        # Small delay to avoid overwhelming the server
        sleep 0.1
    done

    # Summary
    echo "----------------------------------------"
    echo "Upload process completed!"
    echo -e "Total files processed: ${YELLOW}$total_files${NC}"
    echo -e "Successful uploads: ${GREEN}$successful_uploads${NC}"
    echo -e "Failed uploads: ${RED}$failed_uploads${NC}"

    if [ $failed_uploads -eq 0 ]; then
        echo -e "${GREEN}All images uploaded successfully!${NC}"
        exit 0
    else
        echo -e "${RED}Some uploads failed. Check the output above for details.${NC}"
        exit 1
    fi
}

# Run main function
main "$@"
