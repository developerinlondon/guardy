#!/usr/bin/env bash
# Universal lint checker with optional auto-fix mode
# Usage: lint.sh [--fix] [--lang=rust|node|static]
# Auto-detects language if not specified

set -euo pipefail

FIX_MODE=false
LANG=""

# Parse arguments
for arg in "$@"; do
  case $arg in
    --fix)
      FIX_MODE=true
      shift
      ;;
    --lang=*)
      LANG="${arg#*=}"
      shift
      ;;
    *)
      # Unknown argument
      ;;
  esac
done

# Auto-detect language if not specified
if [ -z "$LANG" ]; then
  if [ -f "Cargo.toml" ]; then
    LANG="rust"
  elif [ -f "package.json" ]; then
    LANG="node"
  elif ls *.html >/dev/null 2>&1 || ls *.sh >/dev/null 2>&1; then
    LANG="static"
  else
    echo "Error: Could not auto-detect language. Use --lang=rust|node|static"
    exit 1
  fi
  echo "🔍 Auto-detected language: $LANG"
fi

# Rust linting
if [ "$LANG" = "rust" ]; then
  echo "🦀 Running Rust linting..."

  # Clippy is the main linter for Rust
  if [ "$FIX_MODE" = true ]; then
    echo "Running clippy --fix..."
    cargo clippy --all-features --fix --allow-dirty -- -D warnings
  else
    echo "Running clippy..."
    cargo clippy --all-features -- -D warnings
  fi

# Node/TypeScript linting
elif [ "$LANG" = "node" ]; then
  echo "📦 Running Node/TypeScript linting..."

  # oxlint is the main linter (biome successor)
  # Note: oxlint doesn't support --fix yet, so we only run check mode
  if [ "$FIX_MODE" = true ]; then
    echo "Running oxlint (no auto-fix support)..."
    mise exec -- oxlint .
    echo "⚠️  Note: oxlint doesn't support auto-fix yet"
  else
    echo "Running oxlint..."
    mise exec -- oxlint .
  fi

# Static site linting
elif [ "$LANG" = "static" ]; then
  echo "🌐 Running static site linting..."

  # Lint shell scripts if they exist
  if ls *.sh >/dev/null 2>&1; then
    echo "Running shellcheck on shell scripts..."
    mise exec -- shellcheck *.sh
  fi

  # Lint JavaScript files if they exist
  if ls *.js >/dev/null 2>&1; then
    echo "Running oxlint on JavaScript files..."
    if [ "$FIX_MODE" = true ]; then
      mise exec -- oxlint .
      echo "⚠️  Note: oxlint doesn't support auto-fix yet"
    else
      mise exec -- oxlint .
    fi
  fi

else
  echo "Error: Unsupported language: $LANG"
  echo "Supported: rust, node, static"
  exit 1
fi

echo "✅ Lint check complete"