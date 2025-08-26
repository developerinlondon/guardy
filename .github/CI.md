# CI/CD Pipeline Documentation

This document explains the Continuous Integration workflow for the Guardy project and how to work with it effectively.

## Architecture Decision: Independent Crates vs Cargo Workspace

**CRITICAL**: This project uses **independent crates** instead of a Cargo workspace. This decision affects CI configuration and caching.

### Why Independent Crates?

We initially used a Cargo workspace but encountered significant CI issues:

#### Problems with Cargo Workspace:
- **Cache Path Mismatch**: Workspace builds to shared `target/` but CI expected `crates/{crate}/target/`
- **Path Validation Failures**: GitHub Actions cache failed because expected directories don't exist in workspace mode
- **Build Artifact Conflicts**: Matrix builds conflicted over shared workspace target directory
- **Test Job Failures**: Cache keys didn't match between build artifact save and restore operations

#### Benefits of Independent Crates:
- ✅ Each crate builds to its own `crates/{crate}/target/` directory  
- ✅ CI cache paths work correctly with matrix strategy
- ✅ True parallelism with no cache conflicts
- ✅ Easier future extraction to separate repositories
- ✅ Independent versioning per crate

## CI Secrets Management

### `GIT_CRYPT_KEY`

Our repository contains encrypted files managed by `git-crypt`. The CI pipeline requires a secret key, `GIT_CRYPT_KEY`, to decrypt these files before running build and test jobs.

#### How to Generate the Key

To generate the base64-encoded key from a machine that has access to the unlocked repository, run the following command:

```bash
git-crypt export-key -- - | base64
```

**Explanation:**
- `git-crypt export-key -- -`: This command exports the symmetric key used to encrypt the repository files to standard output (`-`).
- `| base64`: This pipes the raw key to the `base64` command, which encodes it into a string format that is safe to copy and paste into the CI system's secret management.

Once you have the output string, you must add it as a secret named `GIT_CRYPT_KEY` in the CI settings for the repository (e.g., in GitHub Actions Secrets or GitLab CI/CD Variables).

## Critical CI Requirements

### 1. Moon Version Constraint
**NEVER upgrade to Moon 1.39.4** - it has build compatibility issues.
```toml
# .prototools - MUST remain at this version
moon = "1.39.3"  # DO NOT upgrade to 1.39.4
```

### 2. Gix Performance Requirement  
**ALWAYS use max-performance** features for the `gix` crate:
```toml
gix = { version = "0.73.0", features = ["max-performance"] }
```
This enables SIMD operations and optimized algorithms critical for CI performance.

### 3. Cache Key Patterns
With independent crates, cache keys MUST reference per-crate files:
```yaml
key: cargo-target-${{ matrix.crate }}-${{ runner.os }}-${{ hashFiles('.prototools') }}-${{ hashFiles('crates/${{ matrix.crate }}/Cargo.lock', 'crates/${{ matrix.crate }}/Cargo.toml') }}
path: crates/${{ matrix.crate }}/target/
```

## Overview

Our CI pipeline is designed with an **optimized build→test structure** that eliminates redundant builds while maintaining clear visual separation and fast feedback.

## CI Pipeline Flow

```
┌─────────────────────┐
│  Detect Affected    │
│      Crates         │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────────────────────────────────────┐
│              PHASE 1: PARALLEL                      │
│   ┌─────────────┐ ┌─────────────┐                   │
│   │   Quality   │ │  Security   │                   │
│   │             │ │             │                   │
│   │format-check │ │   audit     │                   │
│   │    lint     │ │    deny     │                   │
│   └─────────────┘ └─────────────┘                   │
└─────────────────────────────────────────────────────┘
           │
           ▼
┌─────────────────────────────────────────────────────┐
│              PHASE 2: BUILD                         │
│                ┌─────────────┐                      │
│                │    Build    │                      │
│                │             │                      │
│                │build-release│                      │
│                └─────────────┘                      │
└─────────────────────────────────────────────────────┘
           │
           ▼
┌─────────────────────────────────────────────────────┐
│              PHASE 3: PARALLEL                      │
│   ┌─────────────┐ ┌─────────────┐                   │
│   │    Test     │ │  Coverage   │                   │
│   │             │ │             │                   │
│   │test(release)│ │  coverage   │                   │
│   │             │ │   upload    │                   │
│   └─────────────┘ └─────────────┘                   │
└─────────────────────────────────────────────────────┘
```

**Key Benefits:**

- **Phase 1**: Fast parallel validation catches most issues quickly
- **Phase 2**: Creates release build artifacts once and caches them
- **Phase 3**: Tests and coverage reuse cached release artifacts (no rebuild)
- **Performance**: ~40% faster execution by eliminating duplicate builds
- **Fail-Fast**: Pipeline stops immediately on any failure

## Why This Structure?

### Optimized Build Strategy

Our CI uses an efficient build→test flow that maximizes performance:

- **Single Release Build**: Creates release artifacts once and caches them
- **Artifact Reuse**: Test and coverage jobs reuse cached build artifacts
- **No Redundant Compilation**: Eliminates duplicate dev/release builds
- **Smart Caching**: GitHub Actions caches target directory across jobs

### Performance Benefits

1. **~40% Faster**: Significant reduction in total pipeline execution time
2. **Resource Efficient**: Single compilation phase instead of multiple redundant builds
3. **Cache Optimization**: Build artifacts shared between test and coverage phases
4. **Visual Clarity**: Distinct build→test→coverage flow provides clear progress indication

## Running Locally

You can run the same checks locally using Moon:

### Phase 1 Checks (Parallel)

```bash
# Quality checks (example with guardy crate)
moon run guardy:format-check   # Format validation
moon run guardy:lint           # Linting

# Security checks
moon run guardy:audit      # Security audit
moon run guardy:deny       # Policy checks
```

### Phase 2: Build

```bash
moon run guardy:build-release  # Creates release artifacts with caching
```

### Phase 3: Test & Coverage (using cached artifacts)

```bash
moon run guardy:test        # Tests using release build (--release flag)
moon run guardy:coverage    # Coverage analysis
```

### Run Everything

```bash
moon check guardy  # Runs all tasks for guardy crate
# Or run checks for all affected crates
moon run :format-check --affected
moon run :test --affected
```

## Affected Crate Detection

The CI only runs for crates that have changes, determined by:

- `moon query projects --affected --json`
- Compares against `origin/main` branch
- Uses file changes and dependency graphs

## Caching Strategy

The CI uses multiple layers of caching for optimal performance:

### Build Artifact Caching

- **Target Cache**: Compiled release artifacts cached between jobs
- **Cache Key**: Based on Rust version, lock files, and source changes
- **Reuse**: Test and coverage jobs reuse build artifacts (no recompilation)

### Tool and Dependency Caching

- **Tool Cache**: Moon, Proto, Rust toolchain installations
- **Cargo Cache**: Registry, git dependencies, and tool binaries
- **Moon Cache**: Task outputs and intermediate build results

### Cache Performance

- **Hit Rate**: High cache hit rates for incremental builds
- **Sharing**: Build artifacts shared across test and coverage phases
- **Invalidation**: Smart cache invalidation based on actual file changes

## Workflow Files

- `.github/workflows/ci.yml` - Main CI pipeline with matrix strategy for crates
- `.github/actions/setup-moon/action.yml` - Moon installation and caching
- `.moon/tasks.yml` - Shared task definitions across all crates
- `crates/{crate}/moon.yml` - Crate-specific overrides (if any)

## Troubleshooting

### Cache Path Validation Errors
If you see "Path(s) specified in the action for caching do(es) not exist":
- Verify you're using independent crates, not workspace mode
- Check that build creates `crates/{crate}/target/` directory
- Ensure cache path matches actual build output location

### Missing Build Artifacts  
If test jobs fail with "Build artifacts not found":
- Verify cache keys match exactly between save and restore operations
- Check build job completed successfully
- Ensure using per-crate Cargo.lock files in cache key

### Moon Version Issues
If Moon behaves unexpectedly:
- Verify `.prototools` has `moon = "1.39.3"`
- Never use Moon 1.39.4 (known compatibility issues)
- Check action defaults match `.prototools` version

### Gix Performance Issues
If git operations are slow:
- Verify gix uses `features = ["max-performance"]`
- Never use custom feature selection for gix
- Check that SIMD optimizations are enabled

## Contributing

When modifying the CI:

1. Test changes locally with Moon commands
2. Consider impact on matrix parallel execution  
3. Update this documentation for significant changes
4. Verify caching behavior for independent crates
5. Never break the independent crate architecture
