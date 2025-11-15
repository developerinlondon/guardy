# Development Tasks Documentation

This document tracks the organization and evolution of the repository's task management system.

## Overview

The Guardy repository uses two complementary task systems:

- **Moon**: Project-specific tasks (build, test, lint, publish per crate/site)
- **Mise**: Repository-level infrastructure tasks (Docker, CI, environment setup)

## Changelog

### 2025-11-15: Task Structure Refactoring

**Summary**: Reorganized both Moon scripts and Mise tasks into clean, namespaced folder structures
for better maintainability and discoverability.

#### Moon Scripts Reorganization

**Before**: Flat structure with 9 scripts in `.moon/scripts/`

**After**: Type-based organization in `.moon/scripts/{rust/,site/,quality/}`

```
.moon/scripts/
├── rust/           # Rust project scripts (5 scripts)
│   ├── publish
│   ├── publish-undo
│   ├── publish-test-undo
│   ├── release-binaries
│   └── run-examples
├── site/           # Cloudflare Pages site scripts (1 script)
│   └── publish
└── quality/        # Code quality scripts (2 scripts)
    ├── lint
    └── format
```

**Changes Made**:

- Organized scripts by TYPE (rust/, site/, quality/) not by project name
- Updated all Moon task files to use `$workspaceRoot/.moon/scripts/{type}/` paths
- Removed redundant `lint-static-site.sh` (duplicated `quality/lint --lang=static`)
- Added `stack: "backend"/"frontend"` metadata to all moon.yml files
- Updated `.moon/scripts/README.md` with comprehensive documentation

**Benefits**:

- No code duplication across projects of same type
- Both guardy.dev and guardy.run share the same `site/publish` script
- Scripts are reusable and accept `$project` parameter
- Clear separation of concerns by project type

**Files Modified**:

- `crates/guardy/moon.yml` - Added `stack: "backend"`
- `sites/guardy.dev/moon.yml` - Added `stack: "frontend"`, fixed language field
- `sites/guardy.run/moon.yml` - Added `stack: "frontend"`, fixed language field
- `.moon/tasks/tag-rust.yml` - Updated all script paths
- `.moon/tasks/tag-cf-nextjs.yml` - Updated all script paths
- `.moon/tasks/tag-cf-static.yml` - Updated all script paths
- `.moon/scripts/README.md` - Complete rewrite documenting new structure

#### Mise Tasks Migration

**Before**: Monolithic `.mise.toml` with 350 lines and 27 inline tasks

**After**: Folder-based structure with executable scripts in `.mise/tasks/`

```
.mise/tasks/
├── docker/         # Docker image management (8 tasks)
│   ├── buildx-setup, build, build-fresh
│   ├── push, login, test
│   └── ci, ci-fresh
├── env/            # Environment management (6 tasks)
│   ├── setup, versions
│   └── use-prod, use-dev, use-test, use-default
├── ci/             # GitLab CI operations (3 tasks)
│   ├── validate, status, list
├── dev/            # Development utilities (4 tasks)
│   ├── clean, update, watch, start
├── moon/           # Moon task delegation (4 tasks)
│   ├── test, lint, format, check
├── info            # Show environment information
└── help            # Show available tasks
```

**Changes Made**:

- Converted all 27 tasks from TOML to executable bash scripts
- Updated metadata syntax from `# mise` to `#MISE` (mise 2026.3.0 requirement)
- Fixed array syntax in dependencies: `depends=["task1", "task2"]` (comma-separated)
- Made all scripts executable (`chmod +x`)
- Created comprehensive `.mise/tasks/README.md` documentation
- Cleaned up `.mise.toml` to only contain `[tools]` and `[env]` sections

**Benefits**:

- Easy to navigate namespaced folders
- Each task is an independent, testable script
- Simple to add/modify tasks (just create/edit a file)
- Clear documentation per category
- Both colon and slash syntax work: `mise run docker:build` or `mise run docker/build`

**Files Modified**:

- `.mise.toml` - Removed all `[tasks.*]` sections (350 lines → ~60 lines)
- `.mise/tasks/README.md` - Comprehensive documentation created
- 27 executable script files created in `.mise/tasks/`

#### Task Responsibilities

**Mise Tasks** (repository-level infrastructure):

- Docker image build/push/test operations
- GitLab CI validation and monitoring
- Environment switching (prod/dev/test)
- Tool version management
- Repository-wide utilities

**Moon Tasks** (project-specific operations):

- Build, test, lint individual projects
- Affected detection: `moon run --affected :test`
- Per-project publishing and deployment
- Type-specific tasks (Rust, Node.js, static sites)

**Why Both Systems?**

- Moon's killer feature: `--affected` detection (only build/test changed projects)
- Mise cannot detect project boundaries or dependencies
- Scripts in `.moon/scripts/` are shared between both systems
- Clear separation: infrastructure (Mise) vs projects (Moon)

#### Migration Impact

**Developer Workflow**:

- ✅ **No breaking changes** - All existing Moon commands still work
- ✅ **Mise tasks now discoverable** - `mise tasks` shows organized list
- ✅ **Better documentation** - Each category has clear descriptions
- ✅ **Easier onboarding** - New developers can find tasks quickly

**CI/CD**:

- ✅ **No CI changes required** - GitLab CI uses Moon tasks (unaffected)
- ✅ **Docker tasks still work** - `mise run docker:ci` works as before
- ✅ **All scripts maintain same functionality**

**Testing Verified**:

```bash
mise tasks                    # ✅ Lists all 27+ tasks correctly
mise run env:versions         # ✅ Shows tool versions
moon run guardy:lint-check    # ✅ Uses new script paths
```

## Task Usage Examples

### Mise Repository Tasks

```bash
# Environment setup
mise run env:setup              # First-time development setup
mise run env:versions           # Check installed tool versions

# Docker operations
mise run docker:build           # Build CI Docker image
mise run docker:ci              # Build and push to registry
mise run docker:test            # Test Docker image locally

# CI operations
mise run ci:validate            # Validate GitLab CI config
mise run ci:status              # Check pipeline status

# Development
mise run dev:clean              # Clean build artifacts
mise run dev:update             # Update all tools
```

### Moon Project Tasks

```bash
# Lint and format
moon run guardy:lint-check      # Check linting (Rust)
moon run guardy.dev:format-fix  # Format code (Next.js site)

# Build and test
moon run guardy:build           # Build guardy CLI
moon run :test --affected       # Test only changed projects

# Publishing
moon run guardy:publish         # Publish guardy crate
moon run guardy.dev:publish     # Deploy guardy.dev site
```

## Adding New Tasks

### Adding a Mise Task

1. Create executable script in appropriate folder:
   ```bash
   touch .mise/tasks/category/task-name
   chmod +x .mise/tasks/category/task-name
   ```

2. Add MISE metadata headers:
   ```bash
   #!/usr/bin/env bash
   #MISE description="Your task description"
   #MISE alias="shortcut"
   #MISE depends=["category:dependency"]

   # Task implementation
   ```

3. Test and document:
   ```bash
   mise run category:task-name
   # Update .mise/tasks/README.md
   ```

### Adding a Moon Script

1. Determine which type folder (rust/, site/, quality/)
2. Create script in `.moon/scripts/{type}/script-name`
3. Make executable: `chmod +x .moon/scripts/{type}/script-name`
4. Update appropriate tag file in `.moon/tasks/tag-*.yml`
5. Update `.moon/scripts/README.md`

## Historical Context

**Why we moved away from monolithic files**:

- 350-line `.mise.toml` was hard to navigate
- Tasks were buried in TOML inline scripts
- No clear organization or discoverability
- Difficult to maintain and extend

**Design Principles**:

- One script = one file (easier to find and modify)
- Folder-based namespacing (natural categorization)
- Comprehensive documentation (READMEs in each system)
- Reusable scripts (shared between Moon and Mise)
- Type-based organization (avoid duplication)

## See Also

- `.moon/scripts/README.md` - Moon scripts documentation
- `.mise/tasks/README.md` - Mise tasks documentation
- `docs/gitlab-ci-setup.md` - GitLab CI/CD setup guide
- `.github/CI.md` - GitHub Actions CI documentation
