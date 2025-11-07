#!/bin/bash

set -e

PROJECT_NAME="$1"

if [ -z "$PROJECT_NAME" ]; then
    echo "❌ Error: PROJECT_NAME not provided"
    echo "   This script is called by moon tasks"
    exit 1
fi

# Navigate to repo root FIRST
cd "$(git rev-parse --show-toplevel)"

# Check for VERSION environment variable (optional override)
if [ -n "$VERSION" ]; then
    echo "📋 Using VERSION from environment: $VERSION"
else
    # Auto-detect version from Cargo.toml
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

echo "🗑️  Undoing release for $PROJECT_NAME v$VERSION"
echo "🏷️  Tag: $TAG_NAME"
echo ""

# Delete GitLab release (if exists)
echo "🔍 Checking for GitLab release..."
if glab release view "$TAG_NAME" --repo deepbrain.space/guardy &>/dev/null; then
    echo "🗑️  Deleting GitLab release..."
    glab release delete "$TAG_NAME" --repo deepbrain.space/guardy --yes
    echo "✅ GitLab release deleted"
else
    echo "ℹ️  No GitLab release found for $TAG_NAME"
fi

# Delete local tag (if exists)
echo ""
echo "🔍 Checking for local tag..."
if git tag | grep -q "^${TAG_NAME}$"; then
    echo "🗑️  Deleting local tag..."
    git tag -d "$TAG_NAME"
    echo "✅ Local tag deleted"
else
    echo "ℹ️  No local tag found for $TAG_NAME"
fi

# Delete GitLab remote tag (if exists)
echo ""
echo "🔍 Checking for GitLab (origin) remote tag..."
if git ls-remote --tags origin | grep -q "refs/tags/${TAG_NAME}$"; then
    echo "🗑️  Deleting GitLab remote tag..."
    git push origin --delete "$TAG_NAME" --no-verify
    echo "✅ GitLab remote tag deleted"
else
    echo "ℹ️  No GitLab remote tag found for $TAG_NAME"
fi

# Delete GitHub remote tag (if exists)
echo ""
echo "🔍 Checking for GitHub remote tag..."
if git remote | grep -q "^github$"; then
    if git ls-remote --tags github | grep -q "refs/tags/${TAG_NAME}$"; then
        echo "🗑️  Deleting GitHub remote tag..."
        git push github --delete "$TAG_NAME" --no-verify
        echo "✅ GitHub remote tag deleted"
    else
        echo "ℹ️  No GitHub remote tag found for $TAG_NAME"
    fi
else
    echo "ℹ️  No github remote configured"
fi

echo ""
echo "✅ Successfully undone release for $PROJECT_NAME v$VERSION"
echo ""
echo "📝 Summary:"
echo "   - GitLab release: deleted (if existed)"
echo "   - Local tag: deleted (if existed)"
echo "   - GitLab remote tag: deleted (if existed)"
echo "   - GitHub remote tag: deleted (if existed)"
echo ""
echo "💡 Note: Crate on crates.io cannot be unpublished (this is intentional)"
echo ""
echo "📦 Next steps:"
echo "   1. Merge your fixes to main"
echo "   2. Re-run: moon run $PROJECT_NAME:publish"
echo "   3. The idempotent publish will skip crates.io (already published)"
echo "   4. New tag/release will be created with correct artifacts"
