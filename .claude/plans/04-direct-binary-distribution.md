# Direct Binary Distribution for Guardy - Zero Overhead Approach

## Overview

Provide direct binary downloads for maximum performance, eliminating the 5-10ms NPM wrapper overhead for competitive git hook performance.

## Performance Requirements

- **Zero startup overhead**: Direct binary execution
- **Competitive with lefthook**: Every millisecond matters in git hooks
- **No wrapper scripts**: Direct OS execution

## Distribution Methods

### 1. Direct Binary URLs (Primary)

**GitLab Release URLs:**
```bash
# Linux x64 (direct binary)
https://gitlab.com/deepbrain.space/guardy/-/releases/guardy-v0.2.2/downloads/guardy-x86_64-unknown-linux-gnu

# macOS ARM64 (direct binary)
https://gitlab.com/deepbrain.space/guardy/-/releases/guardy-v0.2.2/downloads/guardy-aarch64-apple-darwin
```

**Installation Script:**
```bash
#!/bin/bash
# install.sh - Zero overhead installation

VERSION=${1:-latest}
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)

# Map architecture
case $ARCH in
  x86_64) ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
esac

# Map OS
case $OS in
  linux) TARGET="${ARCH}-unknown-linux-gnu" ;;
  darwin) TARGET="${ARCH}-apple-darwin" ;;
  *) echo "Unsupported OS: $OS"; exit 1 ;;
esac

# Download direct binary
URL="https://gitlab.com/deepbrain.space/guardy/-/releases/guardy-v${VERSION}/downloads/guardy-${TARGET}"
curl -L "$URL" -o /usr/local/bin/guardy
chmod +x /usr/local/bin/guardy
```

### 2. Mise with UBI Backend (Tool Manager)

**Configuration:**
```toml
# .mise.toml
[tools]
"ubi:wizardsupreme/guardy" = "0.2.2"
```

**How it works:**
- Uses UBI (Universal Binary Installer) backend
- Downloads pre-built binaries from GitHub/GitLab releases
- No compilation, no Node.js wrapper
- Direct binary execution

### 3. Homebrew Tap (macOS/Linux)

**Installation:**
```bash
brew tap wizardsupreme/tap
brew install guardy
```

**Formula (homebrew-tap/Formula/guardy.rb):**
```ruby
class Guardy < Formula
  desc "Fast, secure git hooks in Rust"
  homepage "https://github.com/wizardsupreme/guardy"
  version "0.2.2"

  if OS.mac? && Hardware::CPU.arm?
    url "https://gitlab.com/.../guardy-aarch64-apple-darwin"
    sha256 "..."
  elsif OS.mac? && Hardware::CPU.intel?
    url "https://gitlab.com/.../guardy-x86_64-apple-darwin"
    sha256 "..."
  elsif OS.linux? && Hardware::CPU.intel?
    url "https://gitlab.com/.../guardy-x86_64-unknown-linux-gnu"
    sha256 "..."
  end

  def install
    bin.install "guardy"
  end
end
```

### 4. Direct Download Links

**On Release Page:**
```markdown
## Download Binaries

### Linux
- [x86_64 (Intel/AMD)](https://gitlab.com/.../guardy-x86_64-unknown-linux-gnu)
- [ARM64](https://gitlab.com/.../guardy-aarch64-unknown-linux-gnu)

### macOS
- [Apple Silicon (M1/M2/M3)](https://gitlab.com/.../guardy-aarch64-apple-darwin)
- [Intel](https://gitlab.com/.../guardy-x86_64-apple-darwin)

### Installation
```bash
# Download and install (Linux/macOS)
curl -L [URL] -o guardy
chmod +x guardy
sudo mv guardy /usr/local/bin/
```
```

## CI/CD Changes (Already Implemented)

**GitLab CI produces:**
1. Raw binaries: `guardy-<target>` (e.g., `guardy-x86_64-unknown-linux-gnu`)
2. Simple binary: `guardy` (for direct use)
3. Archives: `guardy-v0.2.2-<target>.tar.gz` (for backup/archive)

## Performance Comparison

| Method | Startup Overhead | Notes |
|--------|-----------------|-------|
| Direct Binary | 0ms | Native execution |
| Homebrew | 0ms | Installs direct binary |
| Mise + UBI | 0ms | Downloads direct binary |
| cargo install | 0ms | Compiles from source |
| NPM wrapper | 5-10ms | Node.js process overhead |

## Version Management

**With SHA embedded (already implemented):**
```bash
$ guardy --version
guardy 0.2.2 (6c0bb20)
```

Users can verify:
- Version number
- Exact commit SHA
- Build authenticity

## Security

**Checksums:**
- Generate SHA256 for each binary
- Include in release notes
- Allow verification:
```bash
curl -L [binary-url] -o guardy
curl -L [checksum-url] -o guardy.sha256
sha256sum -c guardy.sha256
```

## Implementation Priority

1. **Immediate** ✅: Direct binary URLs in GitLab releases
2. **Next**: Create install.sh script
3. **Later**: Submit to Homebrew core
4. **Future**: Windows MSI/exe installer

## Benefits

- **Zero overhead**: No wrapper scripts
- **Competitive performance**: On par with fastest git hooks
- **Simple installation**: One curl command
- **Version verification**: Embedded git SHA
- **Cross-platform**: Linux, macOS (Windows planned)

## Success Metrics

- Startup time: < 1ms (native binary speed)
- Installation time: < 5 seconds
- Binary size: < 15MB per platform
- Download success rate: > 99%