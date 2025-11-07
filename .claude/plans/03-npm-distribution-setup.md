# NPM Distribution Setup for Guardy

## Overview

Configure guardy for cross-platform distribution via npm, allowing users to install without Rust
toolchain.

## Goals

- Enable installation via `npm install -g guardy`
- Support all major platforms (Linux, macOS, Windows)
- Maintain single source of truth for versioning
- Zero runtime performance overhead
- Integrate with existing CI/CD pipeline

## Architecture

### Package Structure

```
packages/
├── npm/
│   ├── guardy/                     # Main package
│   │   ├── package.json
│   │   ├── index.js               # Binary wrapper
│   │   ├── postinstall.js         # Optional: download if needed
│   │   └── utils.js               # Platform detection
│   └── platform-packages/
│       ├── @guardy-linux-x64/
│       │   ├── package.json
│       │   └── guardy             # Binary added during CI
│       ├── @guardy-linux-arm64/
│       │   ├── package.json
│       │   └── guardy
│       ├── @guardy-darwin-x64/
│       │   ├── package.json
│       │   └── guardy
│       ├── @guardy-darwin-arm64/
│       │   ├── package.json
│       │   └── guardy
│       └── @guardy-win32-x64/
│           ├── package.json
│           └── guardy.exe
```

### Implementation Steps

## Phase 1: Package Setup

### 1.1 Create Main Package

```json
// packages/npm/guardy/package.json
{
  "name": "guardy",
  "version": "0.2.2", // Sync with Cargo.toml
  "description": "Fast, secure git hooks in Rust",
  "bin": {
    "guardy": "./index.js"
  },
  "scripts": {
    "postinstall": "node postinstall.js"
  },
  "optionalDependencies": {
    "@guardy/linux-x64": "0.2.2",
    "@guardy/linux-arm64": "0.2.2",
    "@guardy/darwin-x64": "0.2.2",
    "@guardy/darwin-arm64": "0.2.2",
    "@guardy/win32-x64": "0.2.2"
  }
}
```

### 1.2 Create Binary Wrapper

```javascript
// packages/npm/guardy/index.js
#!/usr/bin/env node
const { spawn } = require('child_process');
const { findGuardyBinary } = require('./utils');

const result = spawn(findGuardyBinary(), process.argv.slice(2), {
  stdio: 'inherit',
  shell: false
});

result.on('exit', (code) => {
  process.exit(code || 0);
});
```

### 1.3 Create Platform Detection

```javascript
// packages/npm/guardy/utils.js
const fs = require('fs');
const path = require('path');

function getPlatformPackage() {
  const platform = process.platform;
  const arch = process.arch;

  const mapping = {
    'darwin-x64': '@guardy/darwin-x64',
    'darwin-arm64': '@guardy/darwin-arm64',
    'linux-x64': '@guardy/linux-x64',
    'linux-arm64': '@guardy/linux-arm64',
    'win32-x64': '@guardy/win32-x64',
  };

  const key = `${platform}-${arch}`;
  return mapping[key];
}

function findGuardyBinary() {
  const pkg = getPlatformPackage();
  if (!pkg) {
    throw new Error(`Unsupported platform: ${process.platform}-${process.arch}`);
  }

  try {
    const pkgPath = require.resolve(`${pkg}/package.json`);
    const binName = process.platform === 'win32' ? 'guardy.exe' : 'guardy';
    const binPath = path.join(path.dirname(pkgPath), binName);

    if (!fs.existsSync(binPath)) {
      throw new Error(`Binary not found at ${binPath}`);
    }

    return binPath;
  } catch (err) {
    throw new Error(`Failed to find guardy binary: ${err.message}`);
  }
}

module.exports = { findGuardyBinary };
```

### 1.4 Create Platform Packages

Example for Linux x64:

```json
// packages/npm/platform-packages/@guardy-linux-x64/package.json
{
  "name": "@guardy/linux-x64",
  "version": "0.2.2",
  "description": "Linux x64 binary for guardy",
  "os": ["linux"],
  "cpu": ["x64"],
  "files": ["guardy"],
  "publishConfig": {
    "access": "public"
  }
}
```

## Phase 2: CI/CD Integration

### 2.1 Modify GitLab CI

Add npm publishing stage after binary builds:

```yaml
# .gitlab-ci.yml
stages:
  # ... existing stages ...
  - build-binaries
  - package-npm # NEW
  - release

# After build:linux and build:macos jobs...

package:npm:
  stage: package-npm
  needs:
    - build:linux
    - build:macos
    # - build:windows (when available)
  script:
    # Copy binaries to npm packages
    - ./scripts/package-npm-binaries.sh
  artifacts:
    paths:
      - packages/npm/
```

### 2.2 Create Packaging Script

```bash
#!/bin/bash
# scripts/package-npm-binaries.sh

# Extract binaries from tarballs and place in npm packages
for archive in dist/guardy/*.tar.gz; do
  target=$(basename $archive | sed 's/guardy-.*-v[0-9.]*//' | sed 's/.tar.gz//')

  # Map Rust target to npm package name
  case $target in
    x86_64-unknown-linux-gnu)
      pkg="@guardy-linux-x64"
      ;;
    aarch64-unknown-linux-gnu)
      pkg="@guardy-linux-arm64"
      ;;
    x86_64-apple-darwin)
      pkg="@guardy-darwin-x64"
      ;;
    aarch64-apple-darwin)
      pkg="@guardy-darwin-arm64"
      ;;
    x86_64-pc-windows-msvc)
      pkg="@guardy-win32-x64"
      ;;
  esac

  # Extract binary to package directory
  tar -xzf $archive -C packages/npm/platform-packages/$pkg/
done
```

### 2.3 Add NPM Publishing

```yaml
publish:npm:
  stage: publish
  only:
    - tags
  script:
    - npm config set //registry.npmjs.org/:_authToken $NPM_TOKEN
    # Publish platform packages first
    - for pkg in packages/npm/platform-packages/*; do
      (cd $pkg && npm publish)
      done
    # Then publish main package
    - cd packages/npm/guardy && npm publish
```

## Phase 3: Version Synchronization

### 3.1 Moon Task for Version Sync

```yaml
# .moon/tasks.yml
sync-npm-version:
  command: "../../scripts/sync-npm-version.sh $project $VERSION"
  description: "Sync NPM package versions with Cargo.toml"
```

### 3.2 Version Sync Script

```bash
#!/bin/bash
# scripts/sync-npm-version.sh

VERSION=$(grep '^version = ' crates/guardy/Cargo.toml | cut -d'"' -f2)

# Update all package.json files
for pkg in packages/npm/guardy packages/npm/platform-packages/*; do
  jq ".version = \"$VERSION\"" $pkg/package.json > tmp.json
  mv tmp.json $pkg/package.json
done
```

## Phase 4: Testing

### 4.1 Local Testing

```bash
# Build release binary
cargo build --release

# Copy to test package
cp target/release/guardy packages/npm/platform-packages/@guardy-linux-x64/

# Test npm package locally
cd packages/npm/guardy
npm link
guardy --version
```

### 4.2 Integration Testing

- Test installation on different platforms
- Verify binary execution
- Check version management
- Test with different package managers (npm, yarn, pnpm, bun)

## Phase 5: Documentation

### 5.1 Update README

Add npm installation instructions:

````markdown
## Installation

### Using npm (recommended for JavaScript projects)

```bash
npm install -g guardy
# or as dev dependency
npm install --save-dev guardy
```
````

### Using Cargo (requires Rust)

```bash
cargo install guardy
```

````
### 5.2 Add to package.json scripts
Example for users:
```json
{
  "scripts": {
    "prepare": "guardy hooks install"
  }
}
````

## Benefits

1. **No Rust Required**: Users don't need Rust toolchain
2. **Fast Installation**: Pre-built binaries, no compilation
3. **Cross-Platform**: Works on all major platforms
4. **Version Management**: npm handles versioning
5. **CI/CD Friendly**: Easy integration with JS toolchains
6. **Multiple Installation Methods**: npm, cargo, brew, mise

## Performance Considerations

- **Startup Overhead**: ~5-10ms for Node.js wrapper
- **Runtime Performance**: Zero overhead (native binary execution)
- **Package Size**: Each platform package ~5-10MB
- **Installation Size**: Only installs platform-specific binary

## Migration Path

1. Start with manual npm releases
2. Automate with GitLab CI
3. Add GitHub Actions when unblocked
4. Consider CDN distribution for postinstall downloads

## Success Metrics

- npm weekly downloads > 100
- Installation success rate > 99%
- Performance overhead < 10ms
- Platform coverage > 90% of npm users

## Timeline

- **Hour 1-2**: Create package structure and JavaScript wrappers
- **Hour 3-4**: Set up CI/CD integration and packaging scripts
- **Hour 5-6**: Test locally and fix any issues
- **Hour 7-8**: Documentation and initial release to npm
- **Total**: ~1 day of implementation

## Open Questions

1. Should we use a scope like `@guardy/cli` or just `guardy`?
2. Should we support postinstall downloads as fallback?
3. How to handle Apple Silicon universal binaries?
4. Should we publish canary/beta versions?

## References

- [esbuild npm approach](https://github.com/evanw/esbuild/tree/main/npm)
- [Moon's implementation](https://github.com/moonrepo/moon/tree/master/packages)
- [SWC distribution](https://github.com/swc-project/swc/tree/main/packages)
- [npm platform packages](https://docs.npmjs.com/cli/v8/configuring-npm/package-json#os)
