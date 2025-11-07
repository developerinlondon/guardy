#!/bin/bash

set -e

PROJECT_NAME="$1"
VERSION="$2"

# Navigate to repo root first
cd "$(git rev-parse --show-toplevel)"

# Auto-detect project name from current directory if not provided
if [ -z "$PROJECT_NAME" ]; then
    # If we're in a crate directory, get the name from there
    if [ -f "Cargo.toml" ]; then
        PROJECT_NAME=$(grep '^name = ' Cargo.toml | head -1 | cut -d'"' -f2)
    else
        echo "❌ Could not auto-detect project name"
        echo "   Usage: $0 <project-name> [version]"
        echo "   Example: $0 guardy"
        exit 1
    fi
fi

# Auto-detect version from Cargo.toml if not provided
if [ -z "$VERSION" ]; then
    CARGO_TOML="crates/$PROJECT_NAME/Cargo.toml"
    if [ ! -f "$CARGO_TOML" ]; then
        echo "❌ Could not find $CARGO_TOML"
        exit 1
    fi
    VERSION=$(grep '^version = ' "$CARGO_TOML" | head -1 | cut -d'"' -f2)
    if [ -z "$VERSION" ]; then
        echo "❌ Could not auto-detect version from $CARGO_TOML"
        exit 1
    fi
    echo "📋 Auto-detected version: $VERSION from $CARGO_TOML"
fi

TAG_NAME="$PROJECT_NAME-v$VERSION"

echo "📦 Package: $PROJECT_NAME"
echo "🏷️  Version: $VERSION"
echo "🔗 Tag: $TAG_NAME"
echo ""

# This script should only run in CI
if [ -z "$CI" ]; then
    echo "❌ This script is designed for CI environments only"
    echo "   For local development, use: cargo build --release"
    exit 1
fi

# Navigate to repo root - use CI_PROJECT_DIR in GitLab CI
if [ -n "$CI_PROJECT_DIR" ]; then
    cd "$CI_PROJECT_DIR"
else
    # Fallback for other CI systems (GitHub Actions uses GITHUB_WORKSPACE)
    cd "$(git rev-parse --show-toplevel)"
fi

# Detect platform
OS_TYPE="unknown"
if [[ "$OSTYPE" == "linux-gnu"* ]] || [[ "$OSTYPE" == "linux-musl"* ]]; then
    OS_TYPE="linux"
    echo "🐧 Detected Linux"
elif [[ "$OSTYPE" == "darwin"* ]]; then
    OS_TYPE="macos"
    echo "🍎 Detected macOS"
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "win32" ]]; then
    OS_TYPE="windows"
    echo "🪟 Detected Windows"
else
    echo "❌ Unsupported platform: $OSTYPE"
    exit 1
fi

# Skip tag checks in CI environment (tags are created by the CI pipeline)
echo "📋 Running in CI environment - skipping local tag checks"

# Determine native target for current platform
NATIVE_TARGET=$(rustc -vV | grep host | cut -d' ' -f2)
echo "🔨 Building for native target: $NATIVE_TARGET"

# Get the absolute path to repo root - use CI_PROJECT_DIR in GitLab CI
if [ -n "$CI_PROJECT_DIR" ]; then
    REPO_ROOT="$CI_PROJECT_DIR"
else
    # Fallback for other CI systems
    REPO_ROOT="$(git rev-parse --show-toplevel)"
fi

# Build release binary
echo "Building: cargo build --release --target $NATIVE_TARGET"
cd "$REPO_ROOT/crates/$PROJECT_NAME"
cargo build --release --target "$NATIVE_TARGET"

# Create root-level dist directory using absolute path
mkdir -p "$REPO_ROOT/dist/$PROJECT_NAME"

# Copy simple binary (direct download)
echo ""
echo "📋 Copying binary for direct download..."
BINARY_NAME="$PROJECT_NAME"
if [[ "$OS_TYPE" == "windows" ]]; then
    BINARY_NAME="${BINARY_NAME}.exe"
fi
cp "$REPO_ROOT/crates/$PROJECT_NAME/target/$NATIVE_TARGET/release/$PROJECT_NAME" "$REPO_ROOT/dist/$PROJECT_NAME/$BINARY_NAME"
echo "Created: $REPO_ROOT/dist/$PROJECT_NAME/$BINARY_NAME"

# Create archive (extracts to simple binary name)
echo ""
echo "📦 Creating archive..."
ARCHIVE_NAME="$PROJECT_NAME-$TAG_NAME-$NATIVE_TARGET.tar.gz"
tar czf "$REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME" -C "$REPO_ROOT/crates/$PROJECT_NAME/target/$NATIVE_TARGET/release" "$PROJECT_NAME"
echo "Created: $REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME (extracts to '$PROJECT_NAME')"

# Generate SHA256 checksums for security
echo ""
echo "🔒 Generating SHA256 checksums..."
cd "$REPO_ROOT/dist/$PROJECT_NAME"

# Generate checksum for binary
sha256sum "$BINARY_NAME" > "$BINARY_NAME.sha256"
echo "Created: $BINARY_NAME.sha256"

# Generate checksum for archive
sha256sum "$ARCHIVE_NAME" > "$ARCHIVE_NAME.sha256"
echo "Created: $ARCHIVE_NAME.sha256"

# Create combined checksums file
cat > checksums.txt << EOF
# SHA256 Checksums for $PROJECT_NAME v$VERSION
# Generated on $(date -u '+%Y-%m-%d %H:%M:%S UTC')
# Verify with: sha256sum -c checksums.txt

EOF
cat "$BINARY_NAME.sha256" >> checksums.txt
cat "$ARCHIVE_NAME.sha256" >> checksums.txt
echo "Created: checksums.txt (combined checksums file)"

cd "$REPO_ROOT"

# Check if running in GitLab CI
if [ -n "$GITLAB_CI" ]; then
    echo ""
    echo "🔧 Running in GitLab CI"
    echo "📦 Binary archive created at: $REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME"
    echo "✅ Successfully built $OS_TYPE binary for $PROJECT_NAME v$VERSION"
    exit 0
fi

# GitHub Actions handling (when GitHub Actions are unblocked)
echo ""
echo "🔍 Checking for GitHub release..."
RELEASE_EXISTS=false
if gh release view "$TAG_NAME" --repo wizardsupreme/guardy &>/dev/null; then
    RELEASE_EXISTS=true
    echo "✅ Release $TAG_NAME already exists"
else
    echo "📝 Release $TAG_NAME does not exist - creating..."

    # Create release with notes
    gh release create "$TAG_NAME" \
        --repo wizardsupreme/guardy \
        --title "$PROJECT_NAME v$VERSION" \
        --notes "Release $PROJECT_NAME v$VERSION

## Installation

### Using Homebrew (macOS/Linux)
\`\`\`bash
brew install wizardsupreme/tap/$PROJECT_NAME
\`\`\`

### Using Shell installer (Linux/macOS)
\`\`\`bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/wizardsupreme/guardy/releases/download/$TAG_NAME/$PROJECT_NAME-installer.sh | sh
\`\`\`

### Using PowerShell (Windows)
\`\`\`powershell
irm https://github.com/wizardsupreme/guardy/releases/download/$TAG_NAME/$PROJECT_NAME-installer.ps1 | iex
\`\`\`

### Using cargo
\`\`\`bash
cargo install $PROJECT_NAME
\`\`\`

See [crates.io](https://crates.io/crates/$PROJECT_NAME) for more details."

    RELEASE_EXISTS=true
fi

# Upload archive and checksums to GitHub
echo ""
echo "📤 Uploading binary archive and checksums to GitHub release..."

if [ -f "$REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME" ]; then
    echo "  Uploading: $REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME"
    gh release upload "$TAG_NAME" "$REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME" --repo wizardsupreme/guardy --clobber
    echo "✅ Uploaded $REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME"

    # Upload checksums
    echo "  Uploading: checksums.txt"
    gh release upload "$TAG_NAME" "$REPO_ROOT/dist/$PROJECT_NAME/checksums.txt" --repo wizardsupreme/guardy --clobber
    echo "✅ Uploaded checksums.txt"

    # Upload individual checksum files
    echo "  Uploading: individual checksum files"
    gh release upload "$TAG_NAME" "$REPO_ROOT/dist/$PROJECT_NAME/*.sha256" --repo wizardsupreme/guardy --clobber
    echo "✅ Uploaded individual .sha256 files"
else
    echo "⚠️  Archive not found: $REPO_ROOT/dist/$PROJECT_NAME/$ARCHIVE_NAME"
    exit 1
fi

echo ""
echo "✅ Successfully processed $OS_TYPE binaries for $PROJECT_NAME v$VERSION"
echo "🔗 Release: https://github.com/wizardsupreme/guardy/releases/tag/$TAG_NAME"
