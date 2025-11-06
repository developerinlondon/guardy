# Guardy DX Modernization Plan

## **Date**: 2025-10-28 **Status**: In Progress (Phase 2 Complete, Testing Phase 3) **Goal**: Modernize DX architecture by migrating from Proto to Mise, simplifying tooling, and dogfooding Guardy

## **Work Completed** ✅

### **Phase 1: Version Management Consolidation** (Completed)

- ✅ Updated `.mise.toml` to use Rust 1.89.0 (latest stable, user preference)
- ✅ Kept Moon at 1.39.3 (1.39.4 has build compatibility issues)
- ✅ Updated `rust-toolchain.toml` to match Mise (1.89.0)
- ✅ Deleted `.prototools` (replaced by Mise)
- ✅ Verified tool installation works with `mise install`

### **Phase 2: Makefile Simplification** (Completed)

- ✅ Simplified Makefile from 88 lines to 43 lines
- ✅ Makefile now only bootstraps Mise installation
- ✅ Added `sure` target that installs Mise + runs setup
- ✅ Eliminated code duplication (sure depends on install)
- ✅ All Docker and CI tasks moved to `.mise.toml`
- ✅ Tested `make sure` command successfully

### **Moon Configuration Updates** (Completed)

- ✅ Updated `.moon/toolchain.yml` to use Rust 1.89.0
- ✅ Changed comment from "proto" to "Mise"
- ✅ All configuration files now aligned (Mise, Moon, rust-toolchain)

### **Testing Status** (In Progress)

- ✅ `make sure` tested and working
- 🔄 Moon tasks testing (next step)
- ⏳ Mise task delegation (pending)
- ⏳ Moon affected crate detection (pending)

### **Decision Log**

1. **Rust Version**: Chose 1.89.0 (latest stable) instead of 1.88.0 (user preference for latest)
2. **Moon Version**: Kept 1.39.3 due to 1.39.4 build compatibility issues
3. **Makefile Strategy**: Minimal bootstrap only (install Mise, then Mise handles rest)

---
## **Current State Analysis**
### **Problems Identified**
1. **Version Conflicts**:
  - `.prototools`: Rust 1.88.0, Moon 1.39.3 (CI uses this)
  - `.mise.toml`: Rust 1.89, Moon 1.40.0 (local dev uses this)
  - Result: Code may work locally but fail in CI
2. **Tool Redundancy**:
  - Proto (.prototools) + Mise (.mise.toml) both manage versions
  - Makefile + Mise both define tasks
  - Tasks scattered across 4 files (Moon, Mise, Makefile, Lefthook)
3. **Docker Image Complexity**:
  - Custom CI Docker image adds build/maintenance overhead
  - Dockerfile.ci needs updates when tools change
  - Image registry management (push/pull/tag)
4. **Not Dogfooding**:
  - Guardy project uses Lefthook instead of Guardy itself
  - Missing opportunity to test Guardy in production
5. **Monorepo Not Ready**:
  - Only guardy crate exists
  - Future guardy.dev website will need proper monorepo setup
---

## **Target Architecture**

```
┌─────────────────────────────────────────────────────────┐
│  Bootstrap: Makefile (minimal)                          │
│  - Install Mise only                                    │
│  - One-time setup command                               │
└─────────────────────────────────────────────────────────┘
                           ↓
┌─────────────────────────────────────────────────────────┐
│  Version Management: Mise (.mise.toml)                  │
│  - Single source of truth for all tool versions         │
│  - Rust, Moon, cargo tools, wrangler, etc.              │
│  - Used by both local dev and CI                        │
└─────────────────────────────────────────────────────────┘
                           ↓
┌─────────────────────────────────────────────────────────┐
│  Monorepo Orchestration: Moon (.moon/)                  │
│  - Affected crate detection                             │
│  - Build/test/lint task definitions                     │
│  - Dependency graph management                          │
│  - Used by CI, local dev, and git hooks                 │
└─────────────────────────────────────────────────────────┘
                           ↓
┌─────────────────────────────────────────────────────────┐
│  Git Hooks: Guardy (guardy.yaml)                        │
│  - Secret scanning                                      │
│  - Protected file sync                                  │
│  - Format/lint enforcement                              │
│  - Dogfooding our own tool!                             │
└─────────────────────────────────────────────────────────┘
                           ↓
┌─────────────────────────────────────────────────────────┐
│  CI/CD: GitLab + GitHub (.gitlab-ci.yml)                │
│  - Uses Mise for tool installation                      │
│  - Caches Mise tools (no Docker image needed)           │
│  - Moon for affected crate detection                    │
│  - Dynamic child pipeline generation                    │
└─────────────────────────────────────────────────────────┘
```

---
## **Migration Tasks**
### **Phase 1: Version Management Consolidation** ✅
**Status**: Not Started **Goal**: Make Mise the single source of truth for all tool versions
#### **Task 1.1: Align Tool Versions in .mise.toml**
**Current**:
```toml
[tools]
rust = "1.89"
"npm:@moonrepo/cli" = "1.40.0"
```
**Target**:
```toml
[tools]
rust = "1.88" # Match .prototools (CI requirement)
"npm:@moonrepo/cli" = "1.39.3" # Match .prototools (stable version)
"cargo:guardy" = "latest" # Already correct
"cargo:cargo-watch" = "latest" # Already correct
"cargo:cargo-outdated" = "latest" # Already correct
"cargo:cargo-audit" = "latest" # Already correct
"cargo:cargo-llvm-cov" = "latest" # Already correct
```
**Actions**:
- [ ] Update Rust version from 1.89 → 1.88
- [ ] Update Moon version from 1.40.0 → 1.39.3
- [ ] Test that all builds work with aligned versions
- [ ] Document why Moon 1.39.3 is pinned (compatibility issue with 1.40.x)
**Files Modified**:
- `.mise.toml`
**Verification**:
```bash
mise install
mise exec -- rustc --version  # Should show 1.88
mise exec -- moon --version   # Should show 1.39.3
```
---

#### **Task 1.2: Add Missing Tools to .mise.toml**

**Current**: Some tools in `.prototools` not in `.mise.toml` **Target**: All tools from
`.prototools` migrated to `.mise.toml`

```toml
[tools]
# Core toolchain
rust = "1.88"
"npm:@moonrepo/cli" = "1.39.3"
# Development tools (already present)
"cargo:guardy" = "latest"
"cargo:cargo-watch" = "latest"
"cargo:cargo-outdated" = "latest"
"cargo:cargo-audit" = "latest"
"cargo:cargo-llvm-cov" = "latest"
# Additional tools from .prototools
direnv = "latest" # Environment variable management (if used)
hurl = "latest" # HTTP testing (if used)
hyperfine = "latest" # Benchmarking (if used)
```

**Actions**:

- [ ] Check if direnv, hurl, hyperfine are actually used
- [ ] Add only used tools to .mise.toml
- [ ] Remove unused tools from .prototools
- [ ] Test all tools install correctly **Files Modified**:
- `.mise.toml` **Verification**:

```bash
mise ls  # Should show all tools with correct versions
```

---
#### **Task 1.3: Add rust-toolchain.toml Components to Mise**
**Current**: `rust-toolchain.toml` specifies components separately
```toml
[toolchain]
channel = "1.88.0"
components = ["llvm-tools-preview", "rustfmt", "clippy"]
```
**Note**: Mise doesn't manage Rust components directly - keep `rust-toolchain.toml` for this
purpose.
**Actions**:
- [ ] Keep rust-toolchain.toml as-is (Mise delegates to rustup)
- [ ] Verify components install correctly via rustup
- [ ] Document that rust-toolchain.toml is still needed
**Files Modified**: None (keep rust-toolchain.toml)
---

### **Phase 2: Makefile Simplification** 🔄

**Status**: Not Started **Goal**: Reduce Makefile to minimal bootstrap only

#### **Task 2.1: Create Minimal Makefile**

**Current Makefile** (88 lines):

- Docker buildx setup
- Docker build/push/test
- CI validation
- Proto installation **Target Makefile** (~15 lines):

```makefile
.PHONY: help install
.DEFAULT_GOAL := help
help:  ## Show this help message
	@echo "Guardy Development Setup"
	@echo ""
	@echo "Available targets:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'
install:  ## Install Mise (one-time setup)
	@if command -v mise >/dev/null 2>&1; then \
		echo "✓ Mise already installed: $$(mise --version)"; \
	else \
		echo "Installing Mise..."; \
		curl https://mise.run | sh; \
		echo "✓ Mise installed. Run 'mise install' to install project tools."; \
	fi
```

**Actions**:

- [ ] Back up current Makefile to `Makefile.old`
- [ ] Create new minimal Makefile (above)
- [ ] Test installation on clean environment
- [ ] Update README to reference new Makefile **Files Modified**:
- `Makefile` (complete rewrite) **Verification**:

```bash
make install  # Should install Mise
mise install  # Should install all tools
```

---
#### **Task 2.2: Migrate Docker Tasks to Mise**
**Current**: Docker tasks in Makefile
**Target**: Move to `.mise.toml` tasks
```toml
# Add to .mise.toml tasks section
[tasks.docker-build]
description = "Build CI Docker image with buildx"
depends = ["docker-buildx-setup"]
run = """
#!/usr/bin/env bash
set -euo pipefail
IMAGE_DATE="$IMAGE_BASE:$(date +%Y%m%d)"
IMAGE_HASH="$IMAGE_BASE:$(git rev-parse --short HEAD)"
echo "🐳 Building CI Docker image with buildx..."
docker buildx build \
  -f Dockerfile.ci \
  -t $IMAGE_LATEST \
  -t $IMAGE_VERSION \
  -t $IMAGE_DATE \
  -t $IMAGE_HASH \
  --platform linux/amd64 \
  --load \
  --progress=plain \
  .
echo "✅ Docker image built successfully!"
"""
```
**Actions**:
- [ ] Already done in current .mise.toml (verify it works)
- [ ] Remove docker tasks from old Makefile
- [ ] Test `mise run docker-build`
**Files Modified**:
- `.mise.toml` (already has docker tasks)
- `Makefile` (remove docker tasks)
**Verification**:
```bash
mise tasks | grep docker  # Should show docker tasks
mise run docker-build     # Should build image
```
---

### **Phase 3: CI/CD Migration to Mise** 🚀

**Status**: Not Started **Goal**: Replace Proto with Mise in CI, eliminate Docker image dependency

#### **Task 3.1: Update .gitlab-ci.yml - Remove Docker Image**

**Current**:

```yaml
image:
  name: ${CI_IMAGE}
  fallback: ${CI_IMAGE_FALLBACK}
```

**Target**:

```yaml
image: rust:1.88-slim # Minimal base image
```

**Actions**:

- [ ] Change default image to rust:1.88-slim
- [ ] Remove CI_IMAGE and CI_IMAGE_FALLBACK variables
- [ ] Remove docker-build-ci job (no longer needed)
- [ ] Test pipeline runs with new image **Files Modified**:
- `.gitlab-ci.yml`

---
#### **Task 3.2: Create Mise Setup Template**
**Current**: `.setup_moon` template installs Proto
**Target**: New `.setup_mise` template installs Mise
```yaml
.setup_mise: &setup_mise
  before_script:
    - |
        # Install Mise if not present
        if ! command -v mise &> /dev/null; then
          echo "Installing Mise..."
          curl https://mise.run | sh
          export PATH="$HOME/.local/bin:$PATH"
        fi
        # Configure Mise
        mise trust
        # Install all project tools from .mise.toml
        mise install
        # Verify installations
        mise list
        # Use mise-installed tools for rest of pipeline
        eval "$(mise activate bash)"
```
**Actions**:
- [ ] Create new `.setup_mise` template in `.gitlab-ci.yml`
- [ ] Replace all `.setup_moon` references with `.setup_mise`
- [ ] Test in CI pipeline
**Files Modified**:
- `.gitlab-ci.yml`
---

#### **Task 3.3: Add Mise Tool Caching**

**Current**: Caches Proto tools **Target**: Cache Mise tools

```yaml
variables:
  MISE_DATA_DIR: "${CI_PROJECT_DIR}/.mise"
  MISE_CACHE_DIR: "${CI_PROJECT_DIR}/.mise/cache"
.cache_mise: &cache_mise
  cache:
    key: mise-${CI_COMMIT_REF_SLUG}
    paths:
      - .mise/installs/ # Installed tools
      - .mise/downloads/ # Downloaded archives
    policy: pull-push
# Use in jobs
test:
  <<: *setup_mise
  <<: *cache_mise
  script:
    - mise exec -- moon run :test
```

**Actions**:

- [ ] Add Mise cache configuration to `.gitlab-ci.yml`
- [ ] Test cache hit/miss in pipeline
- [ ] Measure pipeline speed improvement **Files Modified**:
- `.gitlab-ci.yml` **Expected Result**: Pipeline ~2-3x faster with warm cache (no tool downloads)

---
#### **Task 3.4: Update GitHub Actions**
**Current**: Custom `setup-moon` action installs Proto
**Target**: Update action to use Mise
**Files to Update**:
- `.github/actions/setup-moon/action.yml` → Rename to `setup-mise/action.yml`
- `.github/workflows/ci.yml` → Use new action
**New Action** (setup-mise/action.yml):
```yaml
name: "Setup Mise"
description: "Install Mise and project tools"
runs:
  using: "composite"
  steps:
    - name: Cache Mise
      uses: actions/cache@v4
      with:
        path: |
          ~/.local/share/mise
          ~/.local/bin/mise
        key: mise-${{ runner.os }}-${{ hashFiles('.mise.toml') }}
        restore-keys: |
          mise-${{ runner.os }}-
    - name: Install Mise
      shell: bash
      run: |
        if ! command -v mise &> /dev/null; then
          curl https://mise.run | sh
        fi
        echo "$HOME/.local/bin" >> $GITHUB_PATH
    - name: Install Tools
      shell: bash
      run: |
        mise trust
        mise install
        eval "$(mise activate bash)"
        mise list
```
**Actions**:
- [ ] Create new `setup-mise` action
- [ ] Update workflows to use new action
- [ ] Test GitHub Actions pipeline
- [ ] Delete old `setup-moon` action
**Files Modified**:
- `.github/actions/setup-mise/action.yml` (new)
- `.github/workflows/ci.yml`
- Delete: `.github/actions/setup-moon/` (old)
---

### **Phase 4: Replace Lefthook with Guardy** 🛡️

**Status**: Not Started **Goal**: Dogfood Guardy by using it for git hooks

#### **Task 4.1: Analyze Current Lefthook Configuration**

**Current**: `lefthook.yml` (127 lines) with: **Pre-commit hooks**:

- git-crypt-check
- whitespace-fix
- rust-format (cargo fmt)
- rust-lint (cargo clippy)
- python-fmt (black)
- python-lint (ruff)
- js-fmt (prettier)
- dprint-fmt
- yaml-fmt **Pre-push hooks**:
- check-clean-and-sync
- rust-format-check
- rust-outdated **Commit-msg hooks**:
- conventional-commit **Actions**:
- [ ] Document which hooks are essential
- [ ] Identify which hooks Guardy already supports
- [ ] Identify which hooks need to be added to Guardy **Files Analyzed**:
- `lefthook.yml`
- `guardy.yaml` (current self-test config)

---
#### **Task 4.2: Enhance Guardy Configuration**
**Current**: `guardy.yaml` is minimal (57 lines)
**Target**: Full hook configuration matching Lefthook functionality
```yaml
# guardy.yaml - Full production configuration
hooks:
  pre-commit:
    # Secret scanning (Guardy's core feature)
    - name: secret-scan
      scan:
        patterns: entropy,keywords,regex
        exclude:
          - "*.lock"
          - ".git/"
    # Format and lint (delegate to Moon)
    - name: format-rust
      run: moon run --affected :format
      stage_fixed: true
    - name: lint-rust
      run: moon run --affected :lint
    # Whitespace cleanup
    - name: fix-whitespace
      run: |
        git diff --cached --name-only | \
        xargs sed -i 's/[[:space:]]*$//'
      stage_fixed: true
  pre-push:
    # Verify Cargo.lock is in sync
    - name: cargo-lock-sync
      run: |
        cargo metadata --locked --format-version=1 > /dev/null || \
        (echo "Cargo.lock is out of sync. Run 'cargo build'." && exit 1)
    # Check for outdated dependencies
    - name: cargo-outdated
      run: mise exec -- cargo outdated --exit-code 1
      allow_failure: true
  commit-msg:
    # Validate conventional commit format
    - name: conventional-commit
      run: |
        commit_msg=$(cat "$1")
        echo "$commit_msg" | guardy validate commit-msg
```
**Actions**:
- [ ] Check if Guardy supports `stage_fixed` (auto-stage formatted files)
- [ ] Check if Guardy supports `allow_failure` option
- [ ] Check if Guardy has built-in conventional commit validation
- [ ] If not, add these features to Guardy or use simple scripts
**Files Modified**:
- `guardy.yaml`
---

#### **Task 4.3: Test Guardy Hooks**

**Actions**:

- [ ] Install Guardy hooks: `guardy hooks install`
- [ ] Test pre-commit hook: Make a commit with secrets, formatting issues
- [ ] Test pre-push hook: Push with out-of-sync Cargo.lock
- [ ] Test commit-msg hook: Commit with non-conventional message
- [ ] Verify hooks are fast (< 2s for pre-commit) **Verification**:

```bash
# Test secret detection
echo "AWS_KEY=AKIAIOSFODNN7EXAMPLE" > test.txt
git add test.txt
git commit -m "test"  # Should fail with secret detected
# Test formatting
# Make formatting changes, commit should auto-format
# Test conventional commit
git commit -m "bad message"  # Should fail
git commit -m "feat: add feature"  # Should pass
```

---
#### **Task 4.4: Remove Lefthook**
**Actions**:
- [ ] Uninstall Lefthook hooks: `lefthook uninstall`
- [ ] Remove `lefthook.yml`
- [ ] Remove Lefthook from any installation scripts
- [ ] Update documentation to reference Guardy
**Files Modified**:
- Delete: `lefthook.yml`
- Update: `README.md`
- Update: `.mise.toml` (remove any lefthook tasks)
---

### **Phase 5: Documentation & Cleanup** 📚

**Status**: Not Started **Goal**: Update all documentation and remove obsolete files

#### **Task 5.1: Update README.md**

**Sections to Update**:

1. **Getting Started**:

````markdown
## Getting Started

### Prerequisites

- Git
- Make (for initial setup)

### Installation

```bash
# 1. Clone the repository
git clone https://github.com/deepbrainspace/guardy.git
cd guardy
# 2. Install Mise (one-time setup)
make install
# 3. Install project tools
mise install
# 4. Install git hooks
mise exec -- guardy hooks install
# 5. Verify setup
mise run versions
```
````

2. **Development Commands**:

````markdown
## Development Commands

### Common Tasks

```bash
# Run tests
mise run test              # or: moon run :test
# Run linting
mise run lint              # or: moon run :lint
# Format code
mise run format            # or: moon run :format
# Build release
moon run :build-release
# Run coverage
moon run :coverage
```
````

### Docker (CI Image)

```bash
# Build CI image
mise run docker-build
# Push to registry
mise run docker-push
# Test image locally
mise run docker-test
```

### CI/CD

```bash
# Validate GitLab CI config
mise run ci-validate
# Check pipeline status
mise run ci-status
```

````
3. **Tool Versions**:
```markdown
## Tool Versions
All tool versions are managed by Mise (`.mise.toml`):
- Rust 1.88.0
- Moon 1.39.3 (pinned due to compatibility)
- Guardy (latest from crates.io)
To switch versions:
```bash
mise use rust@1.89          # Use different Rust version
mise use npm:@moonrepo/cli@1.40.0  # Use different Moon version
````

````
**Actions**:
- [ ] Rewrite README.md sections above
- [ ] Remove references to Proto
- [ ] Remove references to Lefthook
- [ ] Add Mise and Guardy instructions
- [ ] Update CI badge URLs if needed
**Files Modified**:
- `README.md`
---
#### **Task 5.2: Update CI Documentation**
**Files to Update**:
- `.github/CI.md` (250+ lines)
- `gitlab-ci.md` (74 lines)
**Changes Needed**:
1. Replace Proto installation instructions with Mise
2. Update caching strategy (Proto → Mise)
3. Update tool version management section
4. Document Mise cache configuration
5. Remove Docker image build instructions
**Actions**:
- [ ] Update `.github/CI.md` with Mise instructions
- [ ] Update `gitlab-ci.md` with Mise setup
- [ ] Add section on Mise caching benefits
- [ ] Document how to troubleshoot Mise in CI
**Files Modified**:
- `.github/CI.md`
- `gitlab-ci.md`
---
#### **Task 5.3: Create DX Architecture Documentation**
**New File**: `.claude/docs/dx-architecture.md`
```markdown
# Guardy DX Architecture
## Tool Stack
````

Makefile (bootstrap) ↓ Mise (version management + tasks) ↓ Moon (monorepo orchestration) ↓ Guardy
(git hooks) ↓ CI/CD (automated validation)

````
## Tool Responsibilities
### Mise (.mise.toml)
- **Version Management**: Single source of truth for all tool versions
- **Task Runner**: Convenience commands for development and CI
- **Environment**: Sets environment variables (RUST_BACKTRACE, etc.)
- **Used By**: Developers, CI pipelines
### Moon (.moon/)
- **Monorepo Orchestration**: Detects affected crates, manages dependencies
- **Task Definitions**: Build, test, lint, coverage tasks
- **Intelligent Execution**: Only runs tasks for changed crates
- **Used By**: Mise tasks, git hooks, CI pipelines
### Guardy (guardy.yaml)
- **Git Hooks**: Pre-commit, pre-push, commit-msg validation
- **Secret Scanning**: Entropy analysis, keyword detection
- **Code Quality**: Format/lint enforcement
- **Used By**: Git (automatically on commit/push)
### Makefile (minimal)
- **Bootstrap Only**: Installs Mise on first clone
- **Not Used**: After initial setup, use `mise` commands
## Running Tasks
| Task | Command | Description |
|------|---------|-------------|
| Install tools | `mise install` | Install all tools from .mise.toml |
| Run tests | `mise run test` | Run tests for all/affected crates |
| Run lints | `mise run lint` | Run clippy for all/affected crates |
| Format code | `mise run format` | Format with cargo fmt |
| Build release | `moon run :build-release` | Build optimized binaries |
| Coverage | `moon run :coverage` | Generate coverage report |
| Install hooks | `guardy hooks install` | Install git hooks |
| Docker build | `mise run docker-build` | Build CI Docker image |
| Validate CI | `mise run ci-validate` | Validate .gitlab-ci.yml |
## Version Management
Tool versions are defined in `.mise.toml` only:
```toml
[tools]
rust = "1.88"                      # Rust toolchain
"npm:@moonrepo/cli" = "1.39.3"    # Moon CLI
"cargo:guardy" = "latest"          # Guardy (dogfooding!)
# ... more tools
````

**Do not**:

- Manually install Rust, Moon, or other tools
- Use different versions than specified in .mise.toml
- Edit .prototools (deprecated, will be removed)

## Monorepo Structure

```
guardy/
├── crates/
│   ├── guardy/          # Main CLI tool
│   ├── supercli/        # CLI utilities
│   └── system-profile/  # System profiling
├── .mise.toml           # Version management + tasks
├── .moon/               # Monorepo configuration
│   ├── workspace.yml    # Crate detection
│   ├── tasks.yml        # Task definitions
│   └── toolchain.yml    # Rust toolchain
├── guardy.yaml          # Git hooks configuration
└── Makefile             # Bootstrap only
```

**Future**:

- `apps/guardy.dev/` - Marketing website
- `apps/docs/` - Documentation site
- `crates/guardy-web/` - WASM bindings

## CI/CD Pipeline

### GitLab CI (.gitlab-ci.yml)

1. **Detect**: Detect affected crates using Moon
2. **Generate**: Generate dynamic child pipeline
3. **Build**: Build each affected crate
4. **Test**: Run tests for each crate
5. **Quality**: Format, lint, security checks
6. **Coverage**: Upload to Codecov

### Caching Strategy

- **Mise Tools**: Cached in `.mise/` (2-3x faster pipelines)
- **Cargo Registry**: Cached in `.cargo/` (faster dependency downloads)
- **Target Directories**: Per-crate caching for incremental builds

### Image Strategy

- **Base**: `rust:1.88-slim` (minimal)
- **No Custom Image**: Mise installs tools on-demand with caching
- **Faster**: Cache hit eliminates tool installation time

## Troubleshooting

### "Tool not found in CI"

```bash
# Check .mise.toml has the tool
mise ls
# CI: Check cache is working
cat .gitlab-ci.yml | grep -A 5 cache
# CI: Manually install
mise install
```

### "Version mismatch between local and CI"

```bash
# Check versions
mise ls              # Local
cat .mise.toml       # Source of truth
# Align local to CI
mise install         # Reinstall from .mise.toml
```

### "Moon tasks not running"

```bash
# Verify Moon is installed
mise exec -- moon --version
# Run Moon directly
mise exec -- moon run :test
# Check Moon configuration
cat .moon/workspace.yml
```

````
**Actions**:
- [ ] Create `.claude/docs/dx-architecture.md` with above content
- [ ] Add to project documentation index
**Files Created**:
- `.claude/docs/dx-architecture.md` (new)
---
#### **Task 5.4: Remove Obsolete Files**
**Files to Delete**:
- `.prototools` (replaced by .mise.toml)
- `Makefile.old` (if created during migration)
- `lefthook.yml` (replaced by guardy.yaml)
- `Dockerfile.ci` (no longer needed without custom CI image)
- `.gitlab-ci-build-image.yml` (Docker image build config)
**Files to Archive** (move to `.archive/`):
- Original Makefile (for reference)
- Original .gitlab-ci.yml (before Mise migration)
**Actions**:
- [ ] Create `.archive/` directory
- [ ] Move old Makefile → `.archive/Makefile.proto-based`
- [ ] Move old CI config → `.archive/gitlab-ci.proto-based.yml`
- [ ] Delete .prototools
- [ ] Delete lefthook.yml
- [ ] Delete Dockerfile.ci
- [ ] Delete .gitlab-ci-build-image.yml
- [ ] Update .gitignore to exclude .archive/
**Files Modified**:
- Delete: `.prototools`, `lefthook.yml`, `Dockerfile.ci`, `.gitlab-ci-build-image.yml`
- Create: `.archive/` directory
- Update: `.gitignore`
---
### **Phase 6: Verification & Testing** ✅
**Status**: Not Started
**Goal**: Verify entire migration works correctly
#### **Task 6.1: Local Development Testing**
**Test Scenarios**:
1. **Fresh Clone**:
   ```bash
   git clone https://github.com/deepbrainspace/guardy.git test-guardy
   cd test-guardy
   make install        # Should install Mise
   mise install        # Should install all tools
   mise run test       # Should run tests
````

2. **Version Switching**:
   ```bash
   mise use rust@1.89
   mise use npm:@moonrepo/cli@1.40.0
   mise ls             # Should show new versions
   mise use            # Revert to .mise.toml versions
   ```
3. **Git Hooks**:
   ```bash
   guardy hooks install
   echo "secret=AKIAIOSFODNN7EXAMPLE" > test.txt
   git add test.txt
   git commit -m "test"  # Should fail
   ```

**Actions**:

- [ ] Test fresh clone scenario
- [ ] Test version switching
- [ ] Test git hooks
- [ ] Test all mise tasks work
- [ ] Document any issues found

---
#### **Task 6.2: CI/CD Testing**
**Test Scenarios**:
1. **GitLab CI Pipeline**:
   - Push to feature branch
   - Verify Mise installs correctly
   - Verify cache is working (check pipeline logs)
   - Verify affected crate detection works
   - Verify all quality gates pass
2. **GitHub Actions**:
   - Push to feature branch
   - Verify setup-mise action works
   - Verify matrix jobs run correctly
   - Verify artifacts are uploaded
**Actions**:
- [ ] Create test branch
- [ ] Push test commit
- [ ] Monitor GitLab pipeline
- [ ] Monitor GitHub Actions
- [ ] Verify cache hit rate
- [ ] Verify pipeline speed (should be faster with cache)
**Success Criteria**:
- Pipeline completes successfully
- Cache hit rate > 80%
- Pipeline time < 5 minutes (with warm cache)
---

#### **Task 6.3: Moon Monorepo Testing**

**Test Moon's Affected Detection**:

1. **Single Crate Change**:
   ```bash
   # Modify guardy/src/main.rs
   echo "// test comment" >> crates/guardy/src/main.rs
   git add .
   git commit -m "test: modify guardy"
   # Check affected detection
   moon query projects --affected --json
   # Should show only "guardy"
   ```
2. **Shared Dependency Change**:
   ```bash
   # Modify supercli (used by guardy)
   echo "// test" >> crates/supercli/src/lib.rs
   git add .
   git commit -m "test: modify supercli"
   # Check affected detection
   moon query projects --affected --json
   # Should show "supercli" AND "guardy" (dependent)
   ```
3. **Multiple Crate Changes**:
   ```bash
   # Modify multiple crates
   echo "// test" >> crates/guardy/src/main.rs
   echo "// test" >> crates/system-profile/src/lib.rs
   git add .
   git commit -m "test: modify multiple"
   # Check affected detection
   moon query projects --affected --json
   # Should show "guardy", "system-profile"
   ```

**Actions**:

- [ ] Test single crate change
- [ ] Test shared dependency change
- [ ] Test multiple crate changes
- [ ] Verify CI only runs jobs for affected crates
- [ ] Document how dependency detection works

---
#### **Task 6.4: Prepare for Monorepo Expansion**
**Goal**: Ensure infrastructure ready for guardy.dev website
**Current Structure**:
```
guardy/
├── crates/
│   ├── guardy/
│   ├── supercli/
│   └── system-profile/
```
**Target Structure**:
```
guardy/
├── crates/
│   ├── guardy/          # CLI tool
│   ├── supercli/        # CLI utilities
│   ├── system-profile/  # System profiling
│   └── guardy-web/      # WASM bindings (future)
├── apps/
│   ├── guardy.dev/      # Marketing site (future)
│   └── docs/            # Documentation (future)
```
**Moon Configuration**:
Update `.moon/workspace.yml`:
```yaml
projects:
  - "crates/*" # Rust crates
  - "apps/*" # Applications (websites, etc.)
```
**Actions**:
- [ ] Create `apps/` directory
- [ ] Update `.moon/workspace.yml` to include apps/
- [ ] Test Moon detects new project structure
- [ ] Document how to add new apps/crates
**Files Modified**:
- `.moon/workspace.yml`
- Create: `apps/.gitkeep` (placeholder)
---

### **Phase 7: Rollout Plan** 🚀

**Status**: Not Started **Goal**: Safely roll out changes with rollback capability

#### **Task 7.1: Pre-Rollout Checklist**

**Before Merging**:

- [ ] All Phase 1-6 tasks completed
- [ ] All tests passing locally
- [ ] CI pipeline passing on feature branch
- [ ] Documentation updated
- [ ] Team reviewed changes (if applicable)
- [ ] Rollback plan documented **Rollback Plan**:

```bash
# If migration fails, revert to Proto
git revert <commit-hash>
git push
# Reinstall Proto
curl -fsSL https://moonrepo.dev/install/proto.sh | bash
proto use
# Reinstall Lefthook
npm install -g lefthook
lefthook install
```

---
#### **Task 7.2: Migration Branch Strategy**
**Branch**: `feature/dx-modernization-mise`
**Commits**:
1. `chore: align tool versions in .mise.toml`
2. `chore: simplify Makefile to bootstrap only`
3. `feat: migrate CI from Proto to Mise`
4. `feat: replace Lefthook with Guardy`
5. `docs: update README and CI documentation`
6. `chore: remove obsolete files (Proto, Lefthook)`
**Actions**:
- [ ] Create feature branch
- [ ] Make commits incrementally
- [ ] Test after each commit
- [ ] Push to remote for CI validation
- [ ] Create merge request
---

#### **Task 7.3: Post-Rollout Verification**

**After Merging to Main**:

- [ ] Monitor main branch CI pipeline
- [ ] Check Mise cache is working
- [ ] Verify git hooks work for all developers
- [ ] Check pipeline speed improvement
- [ ] Monitor for any issues over 1 week **Metrics to Track**: | Metric | Before (Proto) | After
      (Mise) | Target | | -------------------------- | -------------- | ------------ |
      ----------------- | | Pipeline time (warm cache) | ~10 min | ? | < 5 min | | Tool installation
      time | ~2 min | ? | < 30 sec (cached) | | Cache hit rate | ~60% | ? | > 80% |

---
## **Dependencies & Risks**
### **Dependencies**
1. **Mise Stability**: Mise must support all required tools
   - ✅ Rust: Supported via rust backend
   - ✅ Moon: Supported via npm backend
   - ✅ Cargo tools: Supported via cargo backend
   - ⚠️ git-crypt: May need manual installation
2. **Guardy Feature Parity**: Guardy must match Lefthook capabilities
   - ✅ Secret scanning: Core feature
   - ❓ Auto-staging: Need to verify support
   - ❓ Conventional commit validation: Need to add
   - ❓ Parallel hook execution: Need to verify
3. **CI Platform Support**: GitLab and GitHub must support Mise
   - ✅ Both support shell scripts
   - ✅ Mise has official installation script
   - ✅ Caching supported on both platforms
### **Risks**
| Risk                     | Impact | Probability | Mitigation                                           |
| ------------------------ | ------ | ----------- | ---------------------------------------------------- |
| Mise breaks CI           | High   | Low         | Test on feature branch first, maintain rollback plan |
| Guardy missing features  | Medium | Medium      | Keep Lefthook until feature parity confirmed         |
| Cache size bloat         | Low    | Medium      | Monitor cache size, set expiration policies          |
| Tool version conflicts   | Medium | Low         | Pin all versions in .mise.toml                       |
| Team adoption resistance | Low    | Low         | Document benefits, provide training                  |
---

## **Success Metrics**

### **Primary Metrics**

- ✅ CI pipeline uses Mise (no Proto)
- ✅ Local dev uses Mise (no Proto)
- ✅ Git hooks use Guardy (no Lefthook)
- ✅ No Docker image needed for CI
- ✅ All tests passing

### **Performance Metrics**

- 🎯 CI pipeline time reduced by 50% (with warm cache)
- 🎯 Cache hit rate > 80%
- 🎯 Tool installation time < 30 seconds (cached)

### **Code Quality Metrics**

- ✅ All lints passing
- ✅ All tests passing
- ✅ Coverage maintained or improved
- ✅ No secrets leaked (Guardy scanning)

### **Developer Experience Metrics**

- ✅ Fresh clone setup < 5 minutes
- ✅ Single command setup (`make install && mise install`)
- ✅ Clear documentation
- ✅ Fast git hooks (< 2 seconds)

---
## **Timeline Estimate**
| Phase                            | Estimated Time         | Dependencies    |
| -------------------------------- | ---------------------- | --------------- |
| Phase 1: Version Consolidation   | 2 hours                | None            |
| Phase 2: Makefile Simplification | 1 hour                 | Phase 1         |
| Phase 3: CI Migration            | 4 hours                | Phase 1, 2      |
| Phase 4: Guardy Hooks            | 3 hours                | None (parallel) |
| Phase 5: Documentation           | 2 hours                | All phases      |
| Phase 6: Testing                 | 3 hours                | All phases      |
| Phase 7: Rollout                 | 1 hour                 | Phase 6         |
| **Total**                        | **16 hours** (~2 days) |                 |
---

## **Next Steps**

1. **Review this plan** with team/stakeholders
2. **Get approval** to proceed
3. **Start Phase 1**: Version consolidation (low risk, high value)
4. **Test incrementally**: Each phase should be testable independently
5. **Document learnings**: Update this plan as we discover issues

---
## **Questions to Answer Before Starting**
- [ ] Is Rust 1.88 required, or can we upgrade to 1.89?
- [ ] Why is Moon pinned to 1.39.3? Is 1.40.0 broken?
- [ ] Do we need direnv, hurl, hyperfine? (from .prototools)
- [ ] Is git-crypt usage documented? (affects Guardy hooks)
- [ ] Who else works on this repo? (affects rollout communication)
- [ ] What's the plan for guardy.dev website? (affects monorepo setup)
---

**Plan Status**: Ready for Review **Last Updated**: 2025-10-28 **Next Action**: Get approval and
start Phase 1
