#!/bin/sh
set -e

# Guardy installer - https://guardy.run
# Usage: curl https://guardy.run | sh

GUARDY_VERSION="${GUARDY_VERSION:-latest}"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
GITLAB_PROJECT="deepbrain.space/guardy"

# Colors
BLUE='\033[0;34m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

info() {
    echo "${BLUE}ℹ${NC} $1"
}

success() {
    echo "${GREEN}✓${NC} $1"
}

warn() {
    echo "${YELLOW}⚠${NC} $1"
}

error() {
    echo "${RED}✗${NC} $1"
    exit 1
}

# Detect OS
detect_os() {
    case "$(uname -s)" in
        Linux*)     echo "linux" ;;
        Darwin*)    echo "macos" ;;
        MINGW*|MSYS*|CYGWIN*) echo "windows" ;;
        *)          error "Unsupported operating system: $(uname -s)" ;;
    esac
}

# Detect architecture
detect_arch() {
    case "$(uname -m)" in
        x86_64|amd64)   echo "x86_64" ;;
        aarch64|arm64)  echo "aarch64" ;;
        *)              error "Unsupported architecture: $(uname -m)" ;;
    esac
}

# Get latest version from GitLab
get_latest_version() {
    if [ "$GUARDY_VERSION" = "latest" ]; then
        info "Fetching latest version..."
        # Try to get latest release tag from GitLab API
        LATEST=$(curl -s "https://gitlab.com/api/v4/projects/${GITLAB_PROJECT}/releases" | grep -o '"tag_name":"v[^"]*' | head -1 | cut -d'"' -f4)
        if [ -z "$LATEST" ]; then
            # Fallback to checking tags
            LATEST=$(curl -s "https://gitlab.com/api/v4/projects/${GITLAB_PROJECT}/repository/tags" | grep -o '"name":"v[^"]*' | head -1 | cut -d'"' -f4)
        fi
        if [ -z "$LATEST" ]; then
            error "Could not determine latest version"
        fi
        echo "$LATEST"
    else
        echo "$GUARDY_VERSION"
    fi
}

# Download and install
install_guardy() {
    OS=$(detect_os)
    ARCH=$(detect_arch)
    VERSION=$(get_latest_version)

    info "Installing Guardy ${VERSION} for ${OS}-${ARCH}..."

    # Construct download URL
    # Format: https://gitlab.com/deepbrain.space/guardy/-/releases/v0.2.3/downloads/guardy-linux-x86_64.tar.gz
    TARBALL="guardy-${OS}-${ARCH}.tar.gz"
    DOWNLOAD_URL="https://gitlab.com/${GITLAB_PROJECT}/-/releases/${VERSION}/downloads/${TARBALL}"

    info "Downloading from: ${DOWNLOAD_URL}"

    # Create temp directory
    TMP_DIR=$(mktemp -d)
    cd "$TMP_DIR"

    # Download
    if ! curl -L -o "$TARBALL" "$DOWNLOAD_URL"; then
        error "Failed to download guardy. Please check if version ${VERSION} exists."
    fi

    # Extract
    info "Extracting..."
    tar xzf "$TARBALL"

    # Create install directory if it doesn't exist
    mkdir -p "$INSTALL_DIR"

    # Install binary
    info "Installing to ${INSTALL_DIR}..."
    mv guardy "$INSTALL_DIR/guardy"
    chmod +x "$INSTALL_DIR/guardy"

    # Cleanup
    cd -
    rm -rf "$TMP_DIR"

    success "Guardy installed successfully!"

    # Check if in PATH
    if ! echo "$PATH" | grep -q "$INSTALL_DIR"; then
        warn "$INSTALL_DIR is not in your PATH"
        echo ""
        echo "Add this to your shell config (~/.bashrc, ~/.zshrc, etc.):"
        echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
        echo ""
    fi

    # Show next steps
    echo ""
    echo "${BLUE}Next steps:${NC}"
    echo "  1. Reload your shell or run: export PATH=\"\$PATH:$INSTALL_DIR\""
    echo "  2. Initialize in your project: ${GREEN}guardy init${NC}"
    echo "  3. Install git hooks: ${GREEN}guardy hooks install${NC}"
    echo ""
    echo "Documentation: https://guardy.dev/docs"
}

# Main
main() {
    echo ""
    echo "${BLUE}🛡️  Guardy Installer${NC}"
    echo ""

    install_guardy
}

main
