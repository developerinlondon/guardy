#!/bin/bash

set -e

PROJECT_NAME="$1"
OVERRIDE_VERSION="$2"
NO_CONFIRM="$3"

if [ -z "$PROJECT_NAME" ]; then
    echo "❌ Usage: $0 <project-name> [version-override] [--yes]"
    echo "   Example: $0 superffi"
    echo "   Example: $0 superffi 0.2.0"
    echo "   Example: $0 superffi 0.2.0 --yes"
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

echo "📦 Package: $PROJECT_NAME"
echo "🏷️  Version: $VERSION"

# Check if version already exists on crates.io
echo "🔍 Checking if version already exists on crates.io..."
if curl -s "https://crates.io/api/v1/crates/$PROJECT_NAME" | jq -e ".versions[] | select(.num == \"$VERSION\")" > /dev/null 2>&1; then
    echo "⚠️  WARNING: Version $VERSION is already published on crates.io"
    echo "   You can:"
    echo "   1. Use version override: .moon/scripts/publish.sh $PROJECT_NAME <new-version>"
    echo "   2. Update version in Cargo.toml and try again"
    exit 1
fi
echo "✅ Version $VERSION is available for publishing"
echo ""

# Confirmation prompt (skip if --yes flag provided)
if [ "$NO_CONFIRM" != "--yes" ]; then
    read -p "🤔 Do you want to release $PROJECT_NAME v$VERSION? (y/N): " -n 1 -r
    echo ""
    
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "❌ Release cancelled"
        exit 1
    fi
else
    echo "🚀 Auto-confirming release (--yes flag provided)"
fi

echo "🚀 Releasing $PROJECT_NAME v$VERSION"


cd "$(git rev-parse --show-toplevel)"
if output="$(git status --porcelain)" && [ -n "$output" ]; then
    echo "❌ Git repository has uncommitted changes:"
    echo "$output"
    exit 1
fi
echo "✅ Git working directory is clean"

echo "📦 Running pre-release checks..."

# Run all checks
moon run "$PROJECT_NAME:build-release"
moon run "$PROJECT_NAME:test"
moon run "$PROJECT_NAME:lint"
moon run "$PROJECT_NAME:format-check"

echo "🧪 Running dry run..."
cd "crates/$PROJECT_NAME"
cargo publish --dry-run

# Second confirmation after dry run (skip if --yes flag provided)
if [ "$NO_CONFIRM" != "--yes" ]; then
    echo ""
    echo "📋 Dry run completed. Review the output above."
    read -p "🤔 Proceed with actual publish and tagging? (y/N): " -n 1 -r
    echo ""
    
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "❌ Publish cancelled after dry run"
        exit 1
    fi
    echo "✅ Proceeding with publish..."
else
    echo "🚀 Auto-proceeding (--yes flag provided)"
fi

echo "📝 Creating git tag..."
cd ../..
git tag "$PROJECT_NAME-v$VERSION"

echo "📡 Publishing to crates.io..."
cd "crates/$PROJECT_NAME"
cargo publish

echo "🌐 Pushing tag to GitLab (origin) - triggers CI/CD pipeline..."
cd ../..
git push origin "$PROJECT_NAME-v$VERSION"

echo ""
echo "✅ Successfully released $PROJECT_NAME v$VERSION"
echo "🔗 Tag: $PROJECT_NAME-v$VERSION"
echo "📦 Published to: https://crates.io/crates/$PROJECT_NAME"
echo ""
echo "🚀 GitLab CI/CD Pipeline Started:"
echo "   📊 Monitor pipeline: https://gitlab.com/deepbrain.space/guardy/-/pipelines"
echo "   🔧 Linux binary: Built on local runner (runnerkit)"
echo "   🍎 macOS binary: Built on GitLab SaaS runner (paid)"
echo "   📦 Release: https://gitlab.com/deepbrain.space/guardy/-/releases/$PROJECT_NAME-v$VERSION"
echo ""
echo "💡 The CI pipeline will:"
echo "   1. Build Linux binary (local runner)"
echo "   2. Build macOS binary (GitLab SaaS runner)"
echo "   3. Create GitLab release with both binaries"
echo ""
echo "Note: GitHub tag push skipped (GitHub Actions are blocked)"