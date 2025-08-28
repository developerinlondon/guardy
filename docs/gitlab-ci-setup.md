# GitLab CI/CD Setup Guide

## Overview

This GitLab CI/CD configuration provides equivalent functionality to the GitHub Actions workflow, with dynamic parallel job generation based on affected crates detected by Moon.

## Key Features

- **Dynamic job generation**: Only runs CI for affected crates using Moon's change detection
- **Parallel execution**: All jobs for each crate run in parallel stages
- **Custom Docker image support**: Option to use pre-built image with all tools installed
- **GitLab Container Registry integration**: Store custom images in GitLab's registry
- **Git-crypt support**: Automatically unlocks encrypted files using `GIT_CRYPT_KEY`

## Architecture

The CI uses a parent-child pipeline approach:

1. **Parent Pipeline** (`.gitlab-ci.yml`):
   - Detects affected crates using Moon
   - Generates child pipeline configuration dynamically
   - Triggers the child pipeline

2. **Child Pipeline** (dynamically generated):
   - Runs build, test, quality, security, compliance, and coverage jobs
   - Jobs run in parallel for each affected crate

## Setup Instructions

### 1. Configure GitLab CI/CD Variables

In your GitLab project, go to Settings → CI/CD → Variables and add:

- `GIT_CRYPT_KEY`: Base64-encoded git-crypt key (already configured as mentioned)
- `CODECOV_TOKEN`: (Optional) For code coverage uploads

### 2. Docker Registry Authentication

GitLab automatically provides authentication for the Container Registry:
- `CI_REGISTRY`: Registry URL (registry.gitlab.com)
- `CI_REGISTRY_USER`: Automatic user for the pipeline
- `CI_REGISTRY_PASSWORD`: Automatic password for the pipeline
- `CI_REGISTRY_IMAGE`: Your project's registry path

These variables are automatically injected into every pipeline, so the Docker image build job can push to the registry without any manual configuration.

### 3. Custom Docker Image (Recommended)

To speed up CI runs, build and use the custom Docker image:

#### First Time Setup:

1. The pipeline will automatically build the image when `Dockerfile.ci` exists
2. The image is stored at: `registry.gitlab.com/<your-group>/guardy/ci:latest`

#### Manual Build:

```bash
# Build locally and push to GitLab Container Registry
docker login registry.gitlab.com
docker build -f Dockerfile.ci -t registry.gitlab.com/<your-group>/guardy/ci:latest .
docker push registry.gitlab.com/<your-group>/guardy/ci:latest
```

#### To trigger image rebuild:

```bash
# Option 1: When Dockerfile.ci changes, it rebuilds automatically

# Option 2: Manually trigger
glab ci run -b main --variables BUILD_CI_IMAGE=true
```

### 3. Using the Pipeline

The pipeline runs automatically on:
- Merge requests
- Pushes to main branch

#### View pipeline status:

```bash
glab ci status
```

#### View specific job logs:

```bash
glab ci trace <job-id>
```

## Differences from GitHub Actions

| GitHub Actions | GitLab CI | Notes |
|---|---|---|
| Matrix strategy with `fromJson()` | Dynamic child pipeline generation | GitLab doesn't support dynamic matrices directly |
| `actions/checkout` | Automatic in GitLab | GitLab clones the repo by default |
| `actions/cache` | Built-in cache keyword | Similar functionality, different syntax |
| Composite actions | Include templates | Reusable configurations |

## File Structure

```
.gitlab-ci.yml                 # Main pipeline configuration
.gitlab-ci-build-image.yml     # Docker image build pipeline
Dockerfile.ci                  # Custom CI Docker image definition
```

## Optimizations

1. **Custom Docker Image**: Reduces setup time from ~5 minutes to seconds
2. **Caching**: Cargo and Moon caches persist across runs
3. **Parallel Execution**: All crate jobs run simultaneously
4. **Change Detection**: Only affected crates are tested

## Troubleshooting

### Image not found

If the custom image isn't available yet:
1. The pipeline will fall back to `rust:1.88`
2. Check if the image build job completed: `glab ci view`
3. Verify registry access: `docker pull registry.gitlab.com/<your-group>/guardy/ci:latest`

### Git-crypt issues

Ensure `GIT_CRYPT_KEY` is properly set in CI/CD variables:
```bash
# Generate the key if needed
git-crypt export-key - | base64
```

### Moon not detecting changes

Check the fetch depth and branch comparison:
```bash
# The pipeline fetches full history for proper comparison
git fetch --unshallow
git fetch origin main:main
```

## Performance Comparison

| Setup Type | Initial Setup Time | Subsequent Runs |
|---|---|---|
| rust:1.88-slim + install | ~5 min | ~5 min |
| rust:1.88 (non-slim) | ~2 min | ~2 min |
| Custom image (pre-built) | ~10 sec | ~10 sec |

The custom image provides the best performance with all tools pre-installed.