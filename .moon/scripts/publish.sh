#!/bin/bash

set -e

PROJECT_NAME="$1"
OVERRIDE_VERSION="$2"
NO_CONFIRM="$3"
TEST_MODE="$4"

if [ -z "$PROJECT_NAME" ]; then
    echo "❌ Usage: $0 <project-name> [version-override] [--yes] [--test]"
    echo "   Example: $0 guardy"
    echo "   Example: $0 guardy 0.2.0"
    echo "   Example: $0 guardy 0.2.0 --yes"
    echo "   Example: $0 guardy 0.2.0 --yes --test"
    exit 1
fi

# Parse flags (--yes and --test can be in any position)
for arg in "$@"; do
    if [ "$arg" = "--yes" ]; then
        NO_CONFIRM="--yes"
    elif [ "$arg" = "--test" ]; then
        TEST_MODE="--test"
    fi
done

# In test mode, prefix project name with "test-"
if [ "$TEST_MODE" = "--test" ]; then
    ACTUAL_PROJECT_NAME="$PROJECT_NAME"
    PROJECT_NAME="test-$PROJECT_NAME"
    echo "🧪 TEST MODE: Using project name '$PROJECT_NAME'"
fi

# Get version from Cargo.toml or use override
if [ -n "$OVERRIDE_VERSION" ]; then
    VERSION="$OVERRIDE_VERSION"
    echo "📝 Using override version: $VERSION"
else
    # Use actual project name for Cargo metadata lookup
    LOOKUP_NAME="${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}"
    VERSION=$(cargo metadata --format-version 1 --no-deps | jq -r ".packages[] | select(.name == \"$LOOKUP_NAME\") | .version")
    if [ -z "$VERSION" ]; then
        echo "❌ Could not find version for $LOOKUP_NAME"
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
    echo "   1. Use version override: .moon/scripts/publish.sh ${ACTUAL_PROJECT_NAME:-$PROJECT_NAME} <new-version>"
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

# Run all checks (use actual project name, not test- prefixed name)
moon run "${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}:build-release"
moon run "${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}:test"
moon run "${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}:lint"
moon run "${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}:format-check"

echo "🧪 Running dry run..."
cd "crates/${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}"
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
TAG_NAME="$PROJECT_NAME-v$VERSION"
git tag "$TAG_NAME"
echo "✅ Created tag: $TAG_NAME"

echo "📡 Publishing to crates.io..."
cd "crates/${ACTUAL_PROJECT_NAME:-$PROJECT_NAME}"
if [ "$TEST_MODE" = "--test" ]; then
    echo "🧪 Using --dry-run (test mode)"
    cargo publish --dry-run
else
    cargo publish
fi

echo "🌐 Pushing tag to GitLab (origin) - triggers CI/CD pipeline..."
cd ../..
git push origin "$TAG_NAME"

echo ""
if [ "$TEST_MODE" = "--test" ]; then
    echo "✅ Test release completed for ${ACTUAL_PROJECT_NAME} v$VERSION"
    echo "🧪 Cargo publish: DRY-RUN (not actually published)"
else
    echo "✅ Successfully released $PROJECT_NAME v$VERSION"
    echo "📦 Published to: https://crates.io/crates/$PROJECT_NAME"
fi
echo "🔗 Tag: $TAG_NAME"
echo ""
echo "🚀 GitLab CI/CD Pipeline Started:"
echo "   📊 Monitor pipeline: https://gitlab.com/deepbrain.space/guardy/-/pipelines"
echo "   🔧 Linux binary: Built on local runner (runnerkit)"
echo "   🍎 macOS binary (ARM64): Built on GitLab SaaS runner (paid)"
echo "   📦 Release: https://gitlab.com/deepbrain.space/guardy/-/releases/$TAG_NAME"
echo ""
echo "💡 The CI pipeline will:"
if [ "$TEST_MODE" = "--test" ]; then
    echo "   1. Publish to crates.io: DRY-RUN (test tag detected)"
else
    echo "   1. Publish to crates.io: Idempotent (skips if already published)"
fi
echo "   2. Build Linux binary (local runner, parallel)"
echo "   3. Build macOS binary ARM64 (GitLab SaaS runner, parallel)"
echo "   4. Create GitLab release with both binaries"
echo ""
echo "Note: GitHub tag push skipped (GitHub Actions are blocked)"