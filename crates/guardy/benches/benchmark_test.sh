#!/bin/bash

set -e

# Use the release build of Guardy for fair comparison
GUARDY_BIN="/home/nsm/code/deepbrain/guardy/target/release/guardy"

if [ ! -f "$GUARDY_BIN" ]; then
    echo "❌ Release build not found at $GUARDY_BIN"
    echo "   Run: cargo build --release"
    exit 1
fi

echo "🚀 Guardy vs Lefthook Performance Benchmark"
echo "==========================================="
echo "Using Guardy: $GUARDY_BIN"

# Create test directory
BENCHMARK_DIR="/tmp/guardy_benchmark_$(date +%s)"
echo "📁 Creating test directory: $BENCHMARK_DIR"
mkdir -p "$BENCHMARK_DIR"
cd "$BENCHMARK_DIR"

# Initialize git repo
echo "🔧 Setting up git repository..."
git init
git config user.name "Benchmark Test"
git config user.email "benchmark@test.com"

# Create test Rust project
echo "📦 Creating Rust project..."
mkdir src
cat > Cargo.toml << 'EOF'
[package]
name = "test-project"
version = "0.1.0"
edition = "2024"

[dependencies]
EOF

cat > src/main.rs << 'EOF'
fn main() {
    println!("Hello, world!");
}

fn test_function() {
    let x = 1;
    let y = 2;
    println!("Sum: {}", x + y);
}
EOF

# Create Guardy configuration
echo "⚙️  Creating Guardy configuration..."
cat > guardy.yaml << 'EOF'
hooks:
  pre-commit:
    parallel: true
    commands:
      format-rust:
        run: cargo fmt --all
        glob: "*.rs"
        priority: 1
      clippy-check:
        run: cargo clippy -- -D warnings
        glob: "*.rs"
        priority: 2
      secret-scan:
        run: echo "Running Guardy security scan"
        priority: 3
EOF

# Create Lefthook configuration
echo "⚙️  Creating Lefthook configuration..."
cat > lefthook.yml << 'EOF'
pre-commit:
  parallel: true
  commands:
    format-rust:
      run: cargo fmt --all
      glob: "*.rs"
      priority: 1
    clippy-check:
      run: cargo clippy -- -D warnings
      glob: "*.rs"
      priority: 2
    secret-scan:
      run: echo "Running Lefthook security scan"
      priority: 3
EOF

# Initial commit
echo "📝 Making initial commit..."
git add .
git commit -m "Initial commit"

# Install Guardy hooks
echo "🔗 Installing Guardy hooks..."
"$GUARDY_BIN" hooks install --force

# Install Lefthook hooks (this overwrites Guardy hooks)
echo "🔗 Installing Lefthook hooks..."
lefthook install

# Make a change and stage it
echo "✏️  Making changes and staging..."
echo "// Added comment for testing" >> src/main.rs
git add src/main.rs

echo ""
echo "🏃 Running Benchmarks..."
echo "========================"

# Test Guardy (need to reinstall hooks since lefthook overwrote them)
echo ""
echo "🔧 Reinstalling Guardy hooks for testing..."
"$GUARDY_BIN" hooks install --force

echo ""
echo "=== Guardy Performance Test ==="
echo "Command output:"
time "$GUARDY_BIN" hooks run pre-commit
echo ""

# Test Lefthook (reinstall to be sure)
echo "🔧 Reinstalling Lefthook hooks for testing..."
lefthook install

echo ""
echo "=== Lefthook Performance Test ==="  
echo "Command output:"
time lefthook run pre-commit
echo ""

echo "🧹 Cleaning up..."
cd /
rm -rf "$BENCHMARK_DIR"

echo "✅ Benchmark complete!"
echo ""
echo "📋 Analysis:"
echo "- Check if both tools actually executed the same commands"
echo "- Look for cargo fmt and clippy output in both cases" 
echo "- Verify that both tools processed the staged .rs files"
echo "- Compare the actual work done, not just execution time"