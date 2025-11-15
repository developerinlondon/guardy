# Mise Tasks Documentation

Repository-level infrastructure tasks organized by category. These tasks handle Docker, CI/CD,
environment setup, and delegate to Moon for project-specific operations.

## Directory Structure

```
.mise/tasks/
├── docker/         # Docker image management
├── env/            # Environment and tool version management
├── ci/             # GitLab CI operations
├── dev/            # Development utilities
├── moon/           # Moon monorepo task delegation
├── info            # Show environment information
└── help            # Show available tasks
```

## Task Namespacing

Tasks use folder-based namespacing. Run with either slash or colon syntax:

```bash
mise run docker/build    # or mise run docker:build
mise run env/setup       # or mise run env:setup
```

## Docker Tasks

**docker/buildx-setup** - Setup Docker buildx builder (hidden dependency task)

**docker/build** (alias: `db`)

- Build CI Docker image with buildx
- Auto-tags with: latest, rust version, date, git hash
- Depends on: `docker:buildx-setup`
- Sources: `Dockerfile.ci`

**docker/build-fresh** (alias: `dbf`)

- Build CI Docker image without cache
- Depends on: `docker:buildx-setup`

**docker/push** (alias: `dp`)

- Push Docker images to GitLab Container Registry
- Pushes all tags: latest, version, date, hash

**docker/login**

- Login to GitLab Container Registry
- Uses `$REGISTRY` environment variable

**docker/test** (alias: `dt`)

- Test the Docker image locally
- Verifies tool installations
- Depends on: `docker:build`

**docker/ci**

- Complete CI workflow - build and push
- Depends on: `docker:build`, `docker:push`

**docker/ci-fresh**

- Fresh CI build and push (no cache)
- Depends on: `docker:build-fresh`, `docker:push`

**Usage:**

```bash
# Build image
mise run docker:build

# Build and push
mise run docker:ci

# Fresh build (no cache)
mise run docker:build-fresh
```

## Environment Tasks

**env/setup**

- Initial setup for development
- Installs Rust, Node.js, all tools
- Sets up Moon monorepo
- Installs Guardy git hooks

**env/versions** (alias: `v`)

- Show current tool versions
- Displays: Rust, Moon, Guardy, Wrangler, gh, glab
- Shows active environment

**env/use-prod** (alias: `prod`)

- Switch to production versions (stable, pinned)

**env/use-dev** (alias: `dev`)

- Switch to development versions (latest stable)

**env/use-test** (alias: `test-env`)

- Switch to testing versions (beta/next)

**env/use-default** (alias: `default`)

- Switch back to default versions

**Usage:**

```bash
# First-time setup
mise run env:setup

# Check versions
mise run env:versions

# Switch environments
mise run env:use-prod
mise run env:use-dev
```

## CI Tasks

**ci/validate** (alias: `cv`)

- Validate GitLab CI configuration
- Uses `glab ci lint`

**ci/status** (alias: `cs`)

- Check CI pipeline status

**ci/list** (alias: `cl`)

- List recent CI pipelines (5 most recent)

**Usage:**

```bash
# Validate CI config
mise run ci:validate

# Check pipeline status
mise run ci:status

# List recent pipelines
mise run ci:list
```

## Development Tasks

**dev/clean**

- Clean build artifacts
- Runs Moon cleanup
- Prunes Docker buildx cache

**dev/update**

- Update all tools to latest versions
- Runs `mise up` and `moon upgrade`

**dev/watch**

- Watch Dockerfile.ci and rebuild on changes
- Uses `mise watch`

**dev/start**

- Start development mode
- Runs `moon run :dev`

**Usage:**

```bash
# Clean artifacts
mise run dev:clean

# Update tools
mise run dev:update

# Start dev server
mise run dev:start
```

## Moon Delegation Tasks

These tasks delegate to Moon for project-specific operations.

**moon/test**

- Run tests via Moon
- Command: `moon run :test`

**moon/lint**

- Run linting via Moon
- Command: `moon run :lint`

**moon/format**

- Format code via Moon
- Command: `moon run :format`

**moon/check**

- Run all checks (lint + test)
- Depends on: `moon:lint`, `moon:test`

**Usage:**

```bash
# Run tests
mise run moon:test

# Lint all projects
mise run moon:lint

# Run all checks
mise run moon:check
```

## Utility Tasks

**info**

- Show environment information
- Displays: Rust, Moon, Guardy, Docker versions
- Shows project path and image tags
- Lists all installed tools

**help**

- Show available tasks
- Command: `mise tasks`

**Usage:**

```bash
# Show environment info
mise run info

# List all available tasks
mise run help
# or just: mise tasks
```

## Environment Variables

Defined in `.mise.toml` `[env]` section:

**Build Configuration:**

- `CARGO_TERM_COLOR=always`
- `DOCKER_BUILDKIT=1`
- `RUST_BACKTRACE=1`

**Docker Registry:**

- `REGISTRY=registry.gitlab.com`
- `PROJECT_PATH=deepbrain.space/guardy`
- `IMAGE_NAME=ci`
- `RUST_VERSION=1.89`

**Computed Image Tags:**

- `IMAGE_BASE=$REGISTRY/$PROJECT_PATH/$IMAGE_NAME`
- `IMAGE_LATEST=$IMAGE_BASE:latest`
- `IMAGE_VERSION=$IMAGE_BASE:$RUST_VERSION`

Dynamic tags (computed in tasks):

- `IMAGE_DATE=$IMAGE_BASE:$(date +%Y%m%d)`
- `IMAGE_HASH=$IMAGE_BASE:$(git rev-parse --short HEAD)`

## Task Metadata

Tasks use special comments for Mise metadata:

```bash
#!/usr/bin/env bash
# mise description="Task description"
# mise alias="short-alias"
# mise depends=["task:dependency1" "task:dependency2"]
# mise sources=["file-to-watch.txt"]
# mise hide=true
```

## Common Workflows

**First-time setup:**

```bash
mise run env:setup
```

**Daily development:**

```bash
# Start dev server
mise run dev:start

# Run checks before commit
mise run moon:check
```

**Docker CI workflow:**

```bash
# Login (first time)
mise run docker:login

# Build and test
mise run docker:build
mise run docker:test

# Build and push to registry
mise run docker:ci
```

**Environment switching:**

```bash
# Switch to development versions
mise run env:use-dev

# Check versions
mise run env:versions

# Back to default
mise run env:use-default
```

## Mise vs Moon Responsibility

**Mise Tasks** (repository-level infrastructure):

- Docker image management
- CI/CD operations
- Environment and tool version management
- Repository-wide utilities

**Moon Tasks** (project-specific operations):

- Build, test, lint individual projects
- Affected detection (`moon run --affected :test`)
- Per-project publishing and deployment
- Type-specific tasks (Rust, Node, static sites)

**Why both?**

- Moon's killer feature: `--affected` detection (only build/test changed projects)
- Mise cannot detect project boundaries
- Scripts are shared between both systems (stored in `.moon/scripts/`)

## Adding New Tasks

1. Create executable script in appropriate folder:
   ```bash
   touch .mise/tasks/category/task-name
   chmod +x .mise/tasks/category/task-name
   ```

2. Add mise metadata comments:
   ```bash
   #!/usr/bin/env bash
   # mise description="Your task description"
   # mise alias="shortcut"

   # Task implementation
   ```

3. Test the task:
   ```bash
   mise run category:task-name
   ```

4. Update this README with the new task documentation.
