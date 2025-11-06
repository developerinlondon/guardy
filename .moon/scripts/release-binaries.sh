#!/bin/bash

set -e

PROJECT_NAME="$1"
VERSION="$2"

if [ -z "$PROJECT_NAME" ] || [ -z "$VERSION" ]; then
    echo "❌ Usage: $0 <project-name> <version>"
    echo "   Example: $0 guardy 0.2.2"
    exit 1
fi

TAG_NAME="$PROJECT_NAME-v$VERSION"

echo "📦 Package: $PROJECT_NAME"
echo "🏷️  Version: $VERSION"
echo "🔗 Tag: $TAG_NAME"
echo ""

# Navigate to repo root
cd "$(git rev-parse --show-toplevel)"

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

# Check if tag exists locally
if ! git tag -l "$TAG_NAME" | grep -q "$TAG_NAME"; then
    echo "❌ Tag $TAG_NAME does not exist locally"
    echo "   Create it first: git tag $TAG_NAME"
    exit 1
fi

# Check if tag exists on GitHub
if ! git ls-remote --tags github 2>&1 | grep -q "$TAG_NAME"; then
    echo "⚠️  Tag $TAG_NAME not found on GitHub remote 'github'"
    echo "   Push it first: git push github $TAG_NAME"
    exit 1
fi

# Check if dist is installed
if ! command -v dist &> /dev/null; then
    echo "📥 Installing cargo-dist..."
    curl --proto '=https' --tlsv1.2 -LsSf https://github.com/axodotdev/cargo-dist/releases/download/v0.30.2/cargo-dist-installer.sh | sh
fi

# Determine targets based on platform
TARGETS=""
case "$OS_TYPE" in
    linux)
        TARGETS="--target=x86_64-unknown-linux-gnu --target=aarch64-unknown-linux-gnu"
        echo "🔨 Building Linux binaries (x64 + ARM64)..."
        ;;
    macos)
        TARGETS="--target=x86_64-apple-darwin --target=aarch64-apple-darwin"
        echo "🔨 Building macOS binaries (Intel + Apple Silicon)..."
        ;;
    windows)
        TARGETS="--target=x86_64-pc-windows-msvc"
        echo "🔨 Building Windows binaries..."
        ;;
esac

# Build binaries
cd "crates/$PROJECT_NAME"
echo "Running: dist build --tag=$TAG_NAME --artifacts=local $TARGETS"
dist build --tag="$TAG_NAME" --artifacts=local $TARGETS

echo ""
echo "📦 Built artifacts:"
find target/distrib -type f \( -name "*.tar.gz" -o -name "*.tar.xz" -o -name "*.zip" \) -ls 2>/dev/null || echo "No archives found"

cd ../..

# Check if GitHub release exists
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

# Upload artifacts
echo ""
echo "📤 Uploading $OS_TYPE binaries to release..."
cd "crates/$PROJECT_NAME"

UPLOADED=0
for artifact in target/distrib/*/*/*.{tar.gz,tar.xz,zip} 2>/dev/null; do
    if [ -f "$artifact" ]; then
        echo "  Uploading: $(basename "$artifact")"
        gh release upload "$TAG_NAME" "$artifact" --repo wizardsupreme/guardy --clobber
        UPLOADED=$((UPLOADED + 1))
    fi
done

# Also try installers if they exist
for installer in target/distrib/*/$PROJECT_NAME-installer.{sh,ps1} 2>/dev/null; do
    if [ -f "$installer" ]; then
        echo "  Uploading: $(basename "$installer")"
        gh release upload "$TAG_NAME" "$installer" --repo wizardsupreme/guardy --clobber
        UPLOADED=$((UPLOADED + 1))
    fi
done

cd ../..

if [ $UPLOADED -eq 0 ]; then
    echo "⚠️  No artifacts were uploaded (none found in target/distrib)"
else
    echo "✅ Uploaded $UPLOADED artifact(s)"
fi

echo ""
echo "✅ Successfully processed $OS_TYPE binaries for $PROJECT_NAME v$VERSION"
echo "🔗 Release: https://github.com/wizardsupreme/guardy/releases/tag/$TAG_NAME"
