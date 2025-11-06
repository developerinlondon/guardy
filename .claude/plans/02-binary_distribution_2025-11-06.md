# Binary Distribution Plan for Guardy

**Date:** 2025-11-06 **Status:** Planning **Goal:** Distribute guardy as pre-built binaries for Mac
and Linux - **NO RUST TOOLCHAIN REQUIRED**

## Executive Summary

Implement automated binary distribution using **cargo-dist + mise (ubi backend)**, which provides:

- Cross-platform binary builds (Linux x64/ARM64, macOS Intel/Apple Silicon)
- Automated GitHub Releases integration
- **mise integration via ubi backend** (PRIMARY: no Rust required!)
- Homebrew custom tap (no Rust required)
- curl installer script (no Rust required)
- Checksums and signatures for security
- Zero-maintenance after initial setup

## Why This Approach?

### cargo-dist (Build Automation)

Modern standard for Rust binary distribution:

1. **Fully automated** - One configuration, automatic releases
2. **Platform support** - Linux, macOS (Intel + Apple Silicon)
3. **GitHub native** - Seamless GitHub Actions + Releases integration
4. **Zero maintenance** - Runs automatically on git tags

### mise + ubi Backend (Primary Distribution)

**This is our PRIMARY installation method** because:

1. **No Rust toolchain required** - Downloads pre-built binaries
2. **Universal** - Works on Linux and macOS
3. **Developer-friendly** - mise is the modern tool version manager (replaces asdf)
4. **Automatic updates** - mise handles version management
5. **Simple command** - `mise use guardy` (after registry submission)

## Current State

- ✅ guardy published to crates.io (v0.2.1)
- ✅ GitHub account: `github.com/wizardsupreme`
- ✅ Moon-based build system
- ✅ CI/CD with GitLab (will add GitHub Actions for cargo-dist)
- ❌ No binary distribution yet
- ❌ `wizardsupreme/homebrew-tap` not created yet (will be auto-created by cargo-dist)

## Implementation Plan

### Phase 1: Install and Initialize cargo-dist

1. **Install cargo-dist**
   ```bash
   cargo install cargo-dist
   ```

2. **Initialize in workspace**
   ```bash
   cd crates/guardy
   cargo dist init
   ```

   This will:
   - Add cargo-dist configuration to Cargo.toml
   - Create `.github/workflows/release.yml`
   - Set up installers and platforms

3. **Configuration choices during init:**
   - Platforms: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`,
     `aarch64-apple-darwin`
   - Installers: `shell`, `powershell`, `homebrew`
   - CI: GitHub Actions (cargo-dist generates workflow)
   - Checksum: SHA256 (automatic)

### Phase 2: Configure Cargo.toml

cargo-dist will add configuration to `crates/guardy/Cargo.toml`:

```toml
[workspace.metadata.dist]
# cargo-dist version
cargo-dist-version = "0.22.1"

# CI backends to support
ci = "github"

# The installers to generate
installers = ["shell", "powershell", "homebrew"]

# Target platforms (Linux + macOS, x64 + ARM64)
targets = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
]

# PR behavior
pr-run-mode = "plan"

# No auto-updater (mise handles updates)
install-updater = false

# Homebrew tap configuration
[workspace.metadata.dist.homebrew]
tap = "wizardsupreme/homebrew-tap"
```

**Key configuration:**

- Custom Homebrew tap: `wizardsupreme/homebrew-tap`
- Four platforms for comprehensive coverage
- Shell script installer for curl usage

### Phase 3: GitHub Actions Workflow

cargo-dist automatically generates `.github/workflows/release.yml`:

**Trigger:** Git tags matching `guardy-v*.*.*`

**Process:**

1. Detects version tag push
2. Builds binaries for all platforms in parallel
3. Creates GitHub Release with:
   - Pre-built binaries (`guardy-{version}-{arch}-{os}.tar.gz`)
   - Installation scripts (`guardy-installer.sh`)
   - Checksums (SHA256)
   - Release notes from CHANGELOG

**Example trigger:**

```yaml
on:
  push:
    tags:
      - "guardy-v*.*.*"
```

### Phase 4: mise Integration (ubi Backend)

**Immediate usage (no setup needed):**

Once GitHub releases exist with pre-built binaries, users can immediately use:

```bash
mise use ubi:wizardsupreme/guardy
```

This command:

- ✅ Downloads pre-built binary from GitHub releases
- ✅ No Rust toolchain required
- ✅ Automatic platform detection (Linux/macOS, x64/ARM64)
- ✅ Installs to mise-managed directory

**Submit to mise registry (one-time PR):**

To enable `mise use guardy` without the `ubi:` prefix:

1. Fork https://github.com/jdx/mise
2. Edit `registry.toml`
3. Add:
   ```toml
   [tools.guardy]
   backends = ["ubi"]

   [tools.guardy.ubi]
   owner = "wizardsupreme"
   repo = "guardy"
   # cargo-dist naming convention
   exe = "guardy"
   ```
4. Submit PR

After merge, users can use:

```bash
mise use guardy  # Even simpler!
```

### Phase 5: Integration with Existing Release Process

Update `.moon/scripts/publish.sh`:

1. After `cargo publish` succeeds
2. Create tag: `guardy-v$VERSION`
3. **Push tag to GitHub** (triggers cargo-dist)
4. GitHub Actions builds binaries automatically
5. GitHub Release is created with all artifacts

**Changes needed in publish.sh:**

```bash
# After successful cargo publish...

# Ensure GitHub remote exists
if ! git remote get-url github >/dev/null 2>&1; then
    git remote add github https://github.com/wizardsupreme/guardy.git
fi

# Push tag to GitHub (triggers cargo-dist)
git push github "$PROJECT_NAME-v$VERSION"

# Optionally push to GitLab too for mirroring
git push origin "$PROJECT_NAME-v$VERSION"
```

### Phase 6: Documentation Updates

Update `crates/guardy/README.md`:

````markdown
## Installation

### Pre-built Binaries (Recommended - No Rust Required!)

**mise (Recommended):**

```bash
# Immediate usage (works now with releases):
mise use ubi:wizardsupreme/guardy

# After registry submission:
mise use guardy
```
````

**Homebrew (macOS and Linux):**

```bash
brew tap wizardsupreme/homebrew-tap
brew install guardy
```

**curl Installer (macOS and Linux):**

```bash
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/wizardsupreme/guardy/releases/latest/download/guardy-installer.sh | sh
```

**Direct Download:** Visit the [releases page](https://github.com/wizardsupreme/guardy/releases) and
download the binary for your platform.

### From Source (Requires Rust)

```bash
cargo install guardy
```

````
## Installation Methods Comparison

| Method | Command | Rust Required? | Platform | Notes |
|--------|---------|----------------|----------|-------|
| **mise (ubi)** | `mise use ubi:wizardsupreme/guardy` | ❌ No | Linux, macOS | **PRIMARY - Best UX** |
| **mise (registry)** | `mise use guardy` | ❌ No | Linux, macOS | After registry PR |
| **Homebrew** | `brew install wizardsupreme/guardy` | ❌ No | macOS, Linux | Requires Homebrew |
| **curl script** | `curl ... \| sh` | ❌ No | Linux, macOS | Quick one-liner |
| **Direct download** | Manual from GitHub | ❌ No | All | Manual process |
| **cargo install** | `cargo install guardy` | ✅ Yes | All | Requires Rust toolchain |
| **cargo-binstall** | `cargo binstall guardy` | ✅ Yes | All | **Still requires cargo!** |

**Note:** cargo-binstall requires `cargo` to be installed, which means the Rust toolchain is still needed. It does NOT solve the "no Rust" requirement.

## About asdf vs mise

**asdf is the legacy predecessor to mise.** You do NOT need to support both:

- **mise** - Modern Rust rewrite, faster, better UX (we support this)
- **asdf** - Original bash implementation, slower (backwards compatible with mise)

Since mise is backwards compatible with asdf plugins and tools, supporting mise automatically covers asdf users. We do NOT need to create separate asdf plugins.

## About Nix Distribution

**Nix/NixOS** is a popular package manager with a large community.

**Status: Optional / Future Enhancement**

**Pros:**
- Large user base (NixOS users, Nix for macOS users)
- Reproducible builds and deployments
- Automatic updates via nixpkgs
- Good for enterprise/CI environments

**Cons:**
- Requires maintaining Nix flake or derivation
- Slower adoption (PR to nixpkgs can take time)
- More complex than Homebrew/mise
- Additional learning curve

**Recommendation:**
- Skip for initial launch (mise + Homebrew covers most users)
- Add later if users request it
- Community members can contribute Nix packages independently

If added later, typical process:
1. Create `flake.nix` in repo
2. Submit PR to nixpkgs
3. Maintain derivation over time

## Implementation Checklist

### Setup (One-time)
- [ ] Install cargo-dist: `cargo install cargo-dist`
- [ ] Initialize: `cd crates/guardy && cargo dist init`
- [ ] Configure Homebrew tap: `wizardsupreme/homebrew-tap`
- [ ] Review generated Cargo.toml config
- [ ] Review generated `.github/workflows/release.yml`
- [ ] Add GitHub remote to local git config
- [ ] Update `.moon/scripts/publish.sh` to push to GitHub

### Testing
- [ ] Create test tag: `guardy-v0.2.2-test`
- [ ] Push to GitHub and monitor Actions
- [ ] Verify GitHub Release created with all artifacts
- [ ] Test mise: `mise use ubi:wizardsupreme/guardy@0.2.2-test`
- [ ] Test curl installer on Linux x86_64
- [ ] Test curl installer on macOS (Intel)
- [ ] Test curl installer on macOS (Apple Silicon)
- [ ] Test Homebrew tap installation
- [ ] Clean up test release

### Documentation
- [ ] Update README.md with all installation methods
- [ ] Add "Download" badge linking to releases
- [ ] Update CONTRIBUTING.md with release process
- [ ] Document GitHub + GitLab workflow

### mise Registry Submission
- [ ] Fork https://github.com/jdx/mise
- [ ] Edit `registry.toml` with guardy config
- [ ] Submit PR to mise repository
- [ ] Wait for merge and release
- [ ] Update README after merge

## Testing the Release

### 1. Create Test Release

```bash
# Tag and push to GitHub
git tag guardy-v0.2.2-test
git push github guardy-v0.2.2-test
````

### 2. Monitor Build

- Navigate to GitHub Actions tab
- Watch `release` workflow execution
- Verify all platform builds succeed (Linux x64, Linux ARM64, macOS Intel, macOS ARM)
- Check that GitHub Release is created

### 3. Test Installations

**Test mise (ubi):**

```bash
mise use ubi:wizardsupreme/guardy@0.2.2-test
guardy --version  # Should show 0.2.2-test
```

**Test curl installer:**

```bash
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/wizardsupreme/guardy/releases/download/guardy-v0.2.2-test/guardy-installer.sh | sh
guardy --version
```

**Test Homebrew:**

```bash
brew tap wizardsupreme/homebrew-tap
brew install guardy
guardy --version
```

**Test direct download:**

```bash
# Download appropriate binary for platform
wget https://github.com/wizardsupreme/guardy/releases/download/guardy-v0.2.2-test/guardy-0.2.2-test-x86_64-unknown-linux-gnu.tar.gz
tar xzf guardy-*.tar.gz
./guardy --version
```

### 4. Verify Checksums

```bash
# Download checksum file
wget https://github.com/wizardsupreme/guardy/releases/download/guardy-v0.2.2-test/guardy-0.2.2-test-x86_64-unknown-linux-gnu.tar.gz.sha256

# Verify
sha256sum -c guardy-*.sha256
```

### 5. Clean Up

If test successful, delete test release or keep for reference.

## Post-Implementation Benefits

### For Users

- ✅ One-command installation with mise
- ✅ No Rust toolchain required
- ✅ Fast downloads (pre-built binaries)
- ✅ Multiple installation options
- ✅ Version management via mise
- ✅ Automatic platform detection

### For Maintainers

- ✅ Zero maintenance after setup
- ✅ Fully automated on git tag push
- ✅ No manual build/upload steps
- ✅ Consistent process across platforms
- ✅ Download metrics via GitHub

### For Project

- ✅ Lower barrier to entry
- ✅ Faster adoption
- ✅ Professional distribution
- ✅ Better user experience
- ✅ Community contributions easier

## Cost Analysis

- **Setup Time:** 2-3 hours (including testing)
- **Maintenance:** None (fully automated)
- **CI Minutes:** ~10-15 minutes per release (free for public repos)
- **Storage:** GitHub Releases storage (free)
- **Cost:** $0

## Risks and Mitigations

| Risk                        | Impact | Mitigation                                |
| --------------------------- | ------ | ----------------------------------------- |
| GitHub Actions quota        | Low    | Public repo = unlimited minutes           |
| Build failures              | Medium | cargo-dist validates in PR before release |
| cargo-dist breaking changes | Low    | Pin version, stable API                   |
| Platform support issues     | Low    | Well-tested platforms, active community   |
| GitHub outage               | Low    | Users can still compile from source       |

## Success Metrics

After implementation, measure:

- ✅ Installation works on all 4 target platforms
- ✅ Installation completes in <30 seconds
- ✅ Zero manual steps in release process
- ✅ mise installation works without Rust
- ✅ Homebrew tap installation works
- ✅ Download counts > 0 on GitHub Releases
- ✅ No installation support issues filed

## Configuration Examples

### Adding Windows Support (Future)

```toml
[workspace.metadata.dist]
targets = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
  "x86_64-pc-windows-msvc", # Add Windows
]
```

### Custom Install Path

```toml
[workspace.metadata.dist]
install-path = "CARGO_HOME" # Default: ~/.cargo/bin
# Or system paths:
# install-path = ["$HOME/.local/bin"]
```

### Enable Auto-Updates

```toml
[workspace.metadata.dist]
install-updater = true # Adds update command
```

## Additional Resources

- [cargo-dist Documentation](https://opensource.axo.dev/cargo-dist/)
- [cargo-dist Book](https://opensource.axo.dev/cargo-dist/book/)
- [mise Documentation](https://mise.jdx.dev/)
- [mise ubi Backend](https://mise.jdx.dev/backends/ubi.html)
- [mise Registry](https://github.com/jdx/mise/blob/main/registry.toml)
- [Example: ripgrep with cargo-dist](https://github.com/BurntSushi/ripgrep)
- [GitHub Actions for Rust](https://doc.rust-lang.org/cargo/guide/continuous-integration.html)

## Alternative Approaches Considered

### 1. Manual Cross-Compilation with `cross`

- ❌ Requires manual CI configuration
- ❌ Complex maintenance
- ❌ No installer generation
- **Why rejected:** Too much manual work

### 2. Homebrew Only

- ❌ Limited to Homebrew users
- ❌ macOS/Linux only
- ❌ Requires Homebrew installation
- **Why rejected:** Not universal enough

### 3. Distribution Packages (.deb, .rpm)

- ❌ Multiple package formats to maintain
- ❌ Complex repository setup
- ❌ Update lag in distributions
- **Why rejected:** Too much maintenance

### 4. Docker Only

- ❌ Overkill for CLI tool
- ❌ Poor user experience
- ❌ Large download size
- **Why rejected:** Wrong tool for the job

### 5. cargo-binstall Only

- ❌ Still requires Rust toolchain (`cargo` command)
- ❌ Doesn't solve "no Rust" requirement
- **Why rejected:** Defeats the purpose

## Next Steps After Implementation

### Immediate (After Setup)

1. ✅ Test all installation methods
2. ✅ Update all documentation
3. ✅ Announce in README and social media
4. ✅ Submit to mise registry

### Short-term (1-2 months)

1. Monitor download metrics
2. Gather user feedback
3. Fix any platform-specific issues
4. Consider Windows support if requested

### Long-term (3-6 months)

1. Evaluate Nix package if users request
2. Consider official Homebrew core submission if popular
3. Add cargo-dist auto-updater if desired
4. Explore additional distribution channels

## Questions Resolved

### 1. GitHub vs GitLab for releases?

**Decision:** Use GitHub for binary releases (cargo-dist native), mirror repo to GitLab if needed.

### 2. Which platforms to support?

**Decision:** Linux (x64, ARM64), macOS (Intel, Apple Silicon) - covers 99% of users.

### 3. Homebrew tap name?

**Decision:** `wizardsupreme/homebrew-tap` - using personal GitHub account for full control.

### 4. Primary installation method?

**Decision:** mise with ubi backend - best "no Rust" experience.

### 5. Support asdf separately?

**Decision:** No - mise is backwards compatible with asdf.

### 6. Include Nix initially?

**Decision:** No - add later if users request it.

### 7. Include Windows initially?

**Decision:** No - add later if users request it.

### 8. cargo-binstall as "no Rust" option?

**Decision:** No - cargo-binstall requires `cargo`, which requires Rust toolchain.

## Summary

**Optimal distribution strategy for guardy:**

1. **cargo-dist** - Automates binary builds and GitHub Releases
2. **mise (ubi backend)** - PRIMARY installation method, no Rust required
3. **Homebrew tap** - For Homebrew users, no Rust required
4. **curl script** - Quick one-liner installation
5. **cargo install** - Fallback for Rust developers

This approach provides the best user experience with zero ongoing maintenance.
