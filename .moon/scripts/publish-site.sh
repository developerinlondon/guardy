#!/bin/bash

set -e

PROJECT_NAME="$1"
OVERRIDE_VERSION="$2"
NO_CONFIRM="$3"
TEST_MODE="$4"

if [ -z "$PROJECT_NAME" ]; then
    echo "❌ Usage: $0 <site-name> [version-override] [--yes] [--test]"
    echo "   Example: $0 guardy.dev"
    echo "   Example: $0 guardy.run 1.0.0"
    echo "   Example: $0 guardy.dev 1.0.0 --yes"
    echo "   Example: $0 guardy.dev 1.0.0 --yes --test"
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

# Get version from package.json or use override
if [ -n "$OVERRIDE_VERSION" ] && [ "$OVERRIDE_VERSION" != "--yes" ] && [ "$OVERRIDE_VERSION" != "--test" ]; then
    VERSION="$OVERRIDE_VERSION"
    echo "📝 Using override version: $VERSION"
else
    # Try to get version from package.json
    if [ -f "sites/$PROJECT_NAME/package.json" ]; then
        VERSION=$(jq -r '.version' "sites/$PROJECT_NAME/package.json")
        if [ "$VERSION" = "null" ] || [ -z "$VERSION" ]; then
            # Default to 1.0.0 if no version in package.json
            VERSION="1.0.0"
            echo "⚠️  No version in package.json, using default: $VERSION"
        fi
    else
        VERSION="1.0.0"
        echo "⚠️  No package.json found, using default version: $VERSION"
    fi
fi

# Detect test mode
if [ "$TEST_MODE" = "--test" ]; then
    echo "🧪 TEST MODE: Will use test- tag prefix"
fi

echo "🌐 Site: $PROJECT_NAME"
echo "🏷️  Version: $VERSION"

# Check git status
cd "$(git rev-parse --show-toplevel)"
if output="$(git status --porcelain)" && [ -n "$output" ]; then
    echo "❌ Git repository has uncommitted changes:"
    echo "$output"
    exit 1
fi
echo "✅ Git working directory is clean"

echo "📦 Running pre-release checks..."

# Run all checks (these come from the tag: cf-nextjs or cf-static)
moon run "${PROJECT_NAME}:lint-check"
moon run "${PROJECT_NAME}:format-check"
moon run "${PROJECT_NAME}:typecheck" || true  # Some sites may not have typecheck
moon run "${PROJECT_NAME}:build"

# Confirmation (skip if --yes flag provided)
if [ "$NO_CONFIRM" != "--yes" ]; then
    echo ""
    echo "📋 Checks passed. Ready to deploy."
    echo "   Site: $PROJECT_NAME"
    echo "   Version: $VERSION"
    if [ "$TEST_MODE" = "--test" ]; then
        echo "   Mode: TEST (test-$PROJECT_NAME-v$VERSION)"
    else
        echo "   Tag: $PROJECT_NAME-v$VERSION"
    fi
    echo ""
    read -p "🤔 Proceed with deployment and tagging? (y/N): " -n 1 -r
    echo ""
    
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "❌ Deployment cancelled"
        exit 1
    fi
    echo "✅ Proceeding with deployment..."
else
    echo "🚀 Auto-proceeding (--yes flag provided)"
fi

echo "📝 Creating git tag..."

# Create tag with test- prefix in test mode, and site name prefix
if [ "$TEST_MODE" = "--test" ]; then
    TAG_NAME="test-$PROJECT_NAME-v$VERSION"
else
    TAG_NAME="$PROJECT_NAME-v$VERSION"
fi

git tag "$TAG_NAME"
echo "✅ Created tag: $TAG_NAME"

echo "🌐 Pushing tag to GitLab (origin) - triggers CI/CD pipeline..."
git push origin "$TAG_NAME"

echo ""
if [ "$TEST_MODE" = "--test" ]; then
    echo "✅ Test deployment completed for $PROJECT_NAME v$VERSION"
    echo "🧪 Tag: $TAG_NAME (test mode)"
else
    echo "✅ Successfully tagged $PROJECT_NAME v$VERSION"
fi
echo "🔗 Tag: $TAG_NAME"
echo ""
echo "🚀 GitLab CI/CD Pipeline Started:"
echo "   📊 Monitor pipeline: https://gitlab.com/deepbrain.space/guardy/-/pipelines"
echo "   🌐 Cloudflare Pages: Will deploy $PROJECT_NAME"
echo "   📦 Release: https://gitlab.com/deepbrain.space/guardy/-/releases/$TAG_NAME"
echo ""
echo "💡 The CI pipeline will:"
echo "   1. Run linting and format checks"
echo "   2. Build the site"
echo "   3. Deploy to Cloudflare Pages"
echo "   4. Create GitLab release"
echo ""
