#!/bin/bash

set -e

# Use the release build of Guardy for fair comparison
GUARDY_BIN="/home/nsm/code/deepbrain/guardy/target/release/guardy"

if [ ! -f "$GUARDY_BIN" ]; then
    echo "❌ Release build not found at $GUARDY_BIN"
    echo "   Run: cargo build --release"
    exit 1
fi

echo "🚀 Simple Guardy vs Lefthook Performance Benchmark"
echo "================================================="
echo "Using Guardy: $GUARDY_BIN"

# Create test directory
BENCHMARK_DIR="/tmp/simple_benchmark_$(date +%s)"
echo "📁 Creating test directory: $BENCHMARK_DIR"
mkdir -p "$BENCHMARK_DIR"
cd "$BENCHMARK_DIR"

# Initialize git repo
echo "🔧 Setting up git repository..."
git init
git config user.name "Benchmark Test"
git config user.email "benchmark@test.com"

# Create test file
echo "📄 Creating test file..."
echo "fn main() { println!('test'); }" > test.rs

# Stage the file
git add test.rs

# Create Guardy configuration
echo "⚙️  Creating Guardy configuration..."
cat > guardy.yaml << 'EOF'
hooks:
  pre-commit:
    parallel: true
    commands:
      format:
        run: echo "Formatting files"
        priority: 1
      lint:
        run: echo "Running linter"
        priority: 2
      test:
        run: echo "Running tests"
        priority: 3
EOF

# Create Lefthook configuration
echo "⚙️  Creating Lefthook configuration..."
cat > lefthook.yml << 'EOF'
pre-commit:
  parallel: true
  commands:
    format:
      run: echo "Formatting files"
      priority: 1
    lint:
      run: echo "Running linter"
      priority: 2
    test:
      run: echo "Running tests"
      priority: 3
EOF

echo ""
echo "🏃 Running Benchmarks..."
echo "========================"

echo ""
echo "=== Guardy Performance Test ==="
echo "Time taken:"
time "$GUARDY_BIN" --config guardy.yaml hooks run pre-commit
echo ""

echo "=== Lefthook Performance Test ==="  
echo "Time taken:"
time lefthook run pre-commit
echo ""

echo "🧹 Cleaning up..."
cd /
rm -rf "$BENCHMARK_DIR"

echo "✅ Benchmark complete!"