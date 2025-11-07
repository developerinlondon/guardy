#!/bin/bash

set -e

PROJECT_NAME="$1"
OVERRIDE_VERSION="$2"

if [ -z "$PROJECT_NAME" ]; then
    echo "❌ Usage: $0 <project-name> [version-override]"
    echo "   Example: $0 guardy"
    echo "   Example: $0 guardy 0.2.0"
    exit 1
fi

# Get version from Cargo.toml or use override
if [ -n "$OVERRIDE_VERSION" ]; then
    VERSION="$OVERRIDE_VERSION"
    echo "📝 Using override version: $VERSION"
else
    VERSION=$(cargo metadata --format-version 1 --no-deps | jq -r ".packages[] | select(.name == \"$PROJECT_NAME\") | .version")
    if [ -z "$VERSION" ]; then
        echo "❌ Could not find version for $PROJECT_NAME"
        exit 1
    fi
fi

# For test mode, the tag name uses test- prefix
TAG_NAME="test-$PROJECT_NAME-v$VERSION"

echo "🧹 Cleaning up test release: $TAG_NAME"
echo "📦 Package: $PROJECT_NAME"
echo "🏷️  Version: $VERSION"
echo ""

# Check if we're in the git root
cd "$(git rev-parse --show-toplevel)"

# 1. Delete GitLab release (if exists)
echo "🗑️  Deleting GitLab release..."
if glab release delete "$TAG_NAME" --yes 2>/dev/null; then
    echo "✅ GitLab release deleted"
else
    echo "⚠️  GitLab release not found (may already be deleted)"
fi

# 2. Delete remote tag (if exists)
echo "🌐 Deleting remote tag from GitLab..."
if git push --delete origin "$TAG_NAME" 2>/dev/null; then
    echo "✅ Remote tag deleted"
else
    echo "⚠️  Remote tag not found (may already be deleted)"
fi

# 3. Delete local tag (if exists)
echo "🏷️  Deleting local tag..."
if git tag -d "$TAG_NAME" 2>/dev/null; then
    echo "✅ Local tag deleted"
else
    echo "⚠️  Local tag not found (may already be deleted)"
fi

echo ""
echo "✅ Test release cleanup complete for $PROJECT_NAME v$VERSION"
echo ""
echo "💡 What was cleaned:"
echo "   ✓ GitLab release deleted"
echo "   ✓ Remote tag deleted from GitLab"
echo "   ✓ Local tag deleted"
echo ""
echo "⚠️  Note: Cargo publish cannot be undone (test mode uses --dry-run)"
