# Guardy Sites CI/CD Integration Plan

**Date**: November 11, 2025
**Purpose**: Complete CI/CD integration for guardy.run and guardy.dev sites in the monorepo
**Status**: In Progress

## Current State Analysis

### What Exists
1. **guardy.run** - Static landing/download site
   - Location: `sites/guardy.run/`
   - Tech: Static HTML/CSS/JS with install script
   - Has: `wrangler.toml`, `package.json` with deploy script
   - Missing: Moon configuration

2. **guardy.dev** - Documentation site
   - Location: `sites/guardy.dev/`
   - Tech: Next.js 16 + Fumadocs (not Astro as originally planned)
   - Has: Full Next.js app, `package.json` with build scripts
   - Missing: `wrangler.toml`, Moon configuration

3. **GitLab CI/CD**
   - Exists: `.gitlab-ci.yml` with comprehensive pipeline for Rust binary builds
   - Has stages: check, build, test, security, quality, publish, release
   - Missing: Site deployment jobs

4. **Moon Workspace**
   - Current projects: `crates/*` only
   - Missing: `sites/*` projects

### What's Missing

1. **Moon Configuration**
   - No `moon.yml` files for either site
   - Sites not registered in workspace projects

2. **CI/CD Integration**
   - No deployment jobs for sites in `.gitlab-ci.yml`
   - No Cloudflare Pages deployment automation

3. **Build Orchestration**
   - No Moon tasks to build/deploy sites
   - No integration with main release workflow

## Architecture Decision

### Framework Choice for guardy.dev

**Current Reality**: Already using **Next.js 16 + Fumadocs** (not Astro)

This is actually fine because:
- Fumadocs is specifically built for documentation
- Next.js 16 has better Cloudflare support than v15
- Already set up and working locally
- We can optimize later if needed

**Cloudflare Deployment Strategy for Next.js**:
- Use `@cloudflare/next-on-pages` adapter
- Deploy to Cloudflare Pages (not Workers)
- Static export + Edge Functions hybrid approach

## Implementation Plan

### Phase 1: Moon Configuration (1 hour)

#### 1.1 Update Moon Workspace
```yaml
# .moon/workspace.yml
projects:
  - "crates/*"
  - "sites/*"  # Add this
```

#### 1.2 Create guardy.run Moon Config
```yaml
# sites/guardy.run/moon.yml
type: "application"
language: "unknown"  # Static site
platform: "node"

tasks:
  deploy:
    command: "bun run deploy"
    inputs:
      - "@globs(sources)"
      - "wrangler.toml"
    env:
      CLOUDFLARE_ACCOUNT_ID: "@token(CLOUDFLARE_ACCOUNT_ID)"
      CLOUDFLARE_API_TOKEN: "@token(CLOUDFLARE_API_TOKEN)"
```

#### 1.3 Create guardy.dev Moon Config
```yaml
# sites/guardy.dev/moon.yml
type: "application"
language: "javascript"
platform: "node"

dependsOn:
  - "guardy"  # Depends on CLI binary for docs

fileGroups:
  sources:
    - "app/**/*"
    - "components/**/*"
    - "content/**/*"
    - "lib/**/*"
    - "public/**/*"
  configs:
    - "*.config.*"
    - "tsconfig.json"

tasks:
  dev:
    command: "bun run dev"
    local: true
    inputs:
      - "@globs(sources)"
      - "@globs(configs)"

  build:
    command: "bun run build"
    inputs:
      - "@globs(sources)"
      - "@globs(configs)"
      - "package.json"
    outputs:
      - ".next/**/*"
      - "out/**/*"  # If using static export

  lint:
    command: "bun run lint"
    inputs:
      - "@globs(sources)"

  format:
    command: "bun run format"
    inputs:
      - "@globs(sources)"

  format-check:
    command: "bun run format:check"
    inputs:
      - "@globs(sources)"

  deploy:
    command: "bun run deploy"
    deps:
      - "~:build"
    inputs:
      - ".next/**/*"
      - "wrangler.toml"
    env:
      CLOUDFLARE_ACCOUNT_ID: "@token(CLOUDFLARE_ACCOUNT_ID)"
      CLOUDFLARE_API_TOKEN: "@token(CLOUDFLARE_API_TOKEN)"
```

### Phase 2: Cloudflare Configuration (30 mins)

#### 2.1 Create wrangler.toml for guardy.dev
```toml
# sites/guardy.dev/wrangler.toml
name = "guardy-dev"
compatibility_date = "2024-01-01"
pages_build_output_dir = ".next"
```

#### 2.2 Add Cloudflare Adapter for Next.js
```json
// sites/guardy.dev/package.json - add to devDependencies
{
  "devDependencies": {
    "@cloudflare/next-on-pages": "^1.0.0",
    "wrangler": "^3.0.0"
  },
  "scripts": {
    "deploy": "wrangler pages deploy .next --project-name=guardy-dev"
  }
}
```

#### 2.3 Update next.config.ts for Cloudflare
```typescript
// sites/guardy.dev/next.config.ts
import { setupDevPlatform } from "@cloudflare/next-on-pages/next-dev";
import { createMDX } from "fumadocs-mdx/next";
import type { NextConfig } from "next";

if (process.env.NODE_ENV === "development") {
  await setupDevPlatform();
}

const withMDX = createMDX();

const nextConfig: NextConfig = {
  reactStrictMode: true,
  // Enable edge runtime for Cloudflare
  experimental: {
    runtime: "edge",
  },
};

export default withMDX(nextConfig);
```

### Phase 3: CI/CD Pipeline Integration (1 hour)

Add new stages and jobs to `.gitlab-ci.yml`:

```yaml
stages:
  - check
  - build
  - test
  - security
  - quality
  - publish
  - release
  - deploy-sites  # New stage

# ============================================================================
# Site Deployment - Runs on main branch or tags
# ============================================================================

# Deploy guardy.run (landing page)
deploy:guardy.run:
  stage: deploy-sites
  script:
    - echo "🌐 Deploying guardy.run..."
    - cd sites/guardy.run
    - bun install
    - moon run guardy-run:deploy
  rules:
    - if: $CI_COMMIT_BRANCH == "main"
    - if: $CI_COMMIT_TAG =~ /^v\d+\.\d+\.\d+$/
  environment:
    name: production/guardy-run
    url: https://guardy.run

# Deploy guardy.dev (documentation)
deploy:guardy.dev:
  stage: deploy-sites
  script:
    - echo "📚 Deploying guardy.dev..."
    - cd sites/guardy.dev
    - bun install
    - moon run guardy-dev:build
    - moon run guardy-dev:deploy
  rules:
    - if: $CI_COMMIT_BRANCH == "main"
    - if: $CI_COMMIT_TAG =~ /^v\d+\.\d+\.\d+$/
  environment:
    name: production/guardy-dev
    url: https://guardy.dev
```

### Phase 4: Environment Variables (15 mins)

#### Set up in GitLab CI/CD Settings:
1. `CLOUDFLARE_ACCOUNT_ID` - Your Cloudflare account ID
2. `CLOUDFLARE_API_TOKEN` - API token with Pages:Edit permission

#### Get these values:
```bash
# Account ID
wrangler whoami

# API Token
# Create at: https://dash.cloudflare.com/profile/api-tokens
# Template: "Edit Cloudflare Workers"
# Permissions: Account.Cloudflare Pages:Edit
```

### Phase 5: Testing & Validation (30 mins)

#### Local Testing
```bash
# Test guardy.run deployment
cd sites/guardy.run
mise exec -- moon run guardy-run:deploy

# Test guardy.dev build
cd sites/guardy.dev
bun install
mise exec -- moon run guardy-dev:build
mise exec -- moon run guardy-dev:deploy
```

#### CI/CD Testing
1. Create test branch
2. Make minor change to a site
3. Push and verify CI pipeline runs
4. Merge to main
5. Verify sites deploy automatically

## Implementation Checklist

### Phase 1: Moon Configuration
- [ ] Update `.moon/workspace.yml` to include `sites/*`
- [ ] Create `sites/guardy.run/moon.yml`
- [ ] Create `sites/guardy.dev/moon.yml`
- [ ] Test: `moon project-graph` shows both sites

### Phase 2: Cloudflare Setup
- [ ] Create `sites/guardy.dev/wrangler.toml`
- [ ] Add `@cloudflare/next-on-pages` to guardy.dev
- [ ] Update `next.config.ts` for Cloudflare compatibility
- [ ] Add deploy script to `package.json`

### Phase 3: CI/CD Integration
- [ ] Add `deploy-sites` stage to `.gitlab-ci.yml`
- [ ] Create `deploy:guardy.run` job
- [ ] Create `deploy:guardy.dev` job
- [ ] Configure environment URLs

### Phase 4: Environment Setup
- [ ] Get Cloudflare Account ID
- [ ] Create Cloudflare API Token
- [ ] Add `CLOUDFLARE_ACCOUNT_ID` to GitLab CI/CD variables
- [ ] Add `CLOUDFLARE_API_TOKEN` to GitLab CI/CD variables
- [ ] Mark as protected and masked

### Phase 5: Testing
- [ ] Test local builds for both sites
- [ ] Test local deployments (dry-run)
- [ ] Create test branch and trigger CI
- [ ] Verify deployment on main branch
- [ ] Verify sites are accessible

## Key Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| **guardy.dev Framework** | Next.js 16 + Fumadocs | Already implemented, good Cloudflare support |
| **Deployment Target** | Cloudflare Pages | Native edge, free tier, automatic HTTPS |
| **Build Tool** | Moon | Consistent with monorepo, dependency management |
| **Package Manager** | Bun | Fast, already in use |
| **CI/CD Trigger** | Main branch + tags | Deploy on merge or release |

## Next Steps

1. Start with Phase 1 (Moon configuration)
2. Get user approval for Cloudflare credentials setup
3. Implement Phase 2-3 once credentials are ready
4. Test thoroughly before enabling on main

## Questions to Resolve

1. **Cloudflare Account**: Do we have account credentials ready?
2. **Domain Setup**: Are guardy.run and guardy.dev already configured in Cloudflare?
3. **Deployment Strategy**: Should sites deploy on every main commit or only on releases?
4. **Build Artifacts**: Should we cache Next.js build output between CI jobs?

## Success Criteria

MVP is complete when:
- [ ] Both sites have Moon configurations
- [ ] `moon project-graph` shows all projects
- [ ] CI/CD pipeline has site deployment jobs
- [ ] Sites deploy automatically on main branch
- [ ] Sites are accessible at guardy.run and guardy.dev
- [ ] Local development workflow documented

---

**Current Status**: Phase 1 ready to begin
**Next Action**: Create Moon configurations for both sites