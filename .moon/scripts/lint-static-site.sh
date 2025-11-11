#!/usr/bin/env bash
# Lint script for static Cloudflare Pages sites
# Runs shellcheck on shell scripts and oxlint on JS files

set -euo pipefail

# Lint shell scripts if they exist
if ls *.sh 1> /dev/null 2>&1; then
  echo "Running shellcheck on shell scripts..."
  mise exec -- shellcheck *.sh
fi

# Lint with oxlint if JS files exist
if ls *.js 1> /dev/null 2>&1; then
  echo "Running oxlint on JavaScript files..."
  mise exec -- bunx oxlint .
fi

echo "✓ Linting complete"