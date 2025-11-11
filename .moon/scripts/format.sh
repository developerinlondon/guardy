#!/usr/bin/env bash
# Universal format checker with optional auto-fix mode
# Usage: format.sh [--fix] [--lang=rust|node|static]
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

# Rust formatting
if [ "$LANG" = "rust" ]; then
  echo "🦀 Running Rust formatting..."

  # cargo fmt for Rust code
  if [ "$FIX_MODE" = true ]; then
    echo "Running cargo fmt..."
    cargo fmt
  else
    echo "Running cargo fmt --check..."
    cargo fmt --check
  fi

  # dprint for config files (TOML, MD, JSON, YAML)
  if [ "$FIX_MODE" = true ]; then
    echo "Running dprint fmt for config files..."
    mise exec -- dprint fmt '**/*.{toml,md,json,yml,yaml}'
  else
    echo "Running dprint check for config files..."
    mise exec -- dprint check '**/*.{toml,md,json,yml,yaml}'
  fi

# Node/TypeScript formatting (dprint)
elif [ "$LANG" = "node" ]; then
  echo "📦 Running Node/TypeScript formatting..."

  if [ "$FIX_MODE" = true ]; then
    echo "Running dprint fmt..."
    mise exec -- dprint fmt
  else
    echo "Running dprint check..."
    mise exec -- dprint check
  fi

# Static site formatting (dprint)
elif [ "$LANG" = "static" ]; then
  echo "🌐 Running static site formatting..."

  if [ "$FIX_MODE" = true ]; then
    echo "Running dprint fmt..."
    mise exec -- dprint fmt
  else
    echo "Running dprint check..."
    mise exec -- dprint check
  fi

else
  echo "Error: Unsupported language: $LANG"
  echo "Supported: rust, node, static"
  exit 1
fi

echo "✅ Format check complete"