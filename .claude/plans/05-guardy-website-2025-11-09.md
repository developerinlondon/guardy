# Guardy.dev Website Plan

**Date**: November 9, 2025
**Purpose**: Create a documentation website for Guardy with AI-powered search
**Status**: Planning Phase

## 1. Requirements

### Must Have (MVP)
- Documentation site with clean navigation
- Installation instructions
- Configuration examples
- API reference
- AI-powered search
- Works on Cloudflare Pages
- Local preview capability
- Integration with Moon/Mise build system

## 2. Technology Decision

### Framework Comparison Matrix

| Framework | Cloudflare Support | Bundle Size | Doc Features | Build Time | Edge Limitations | DX |
|-----------|-------------------|-------------|--------------|------------|------------------|-----|
| **Next.js 15** | ⭐⭐⭐ Good | 150-200KB | ⭐⭐⭐⭐⭐ Fumadocs | 30-60s | Many (RSC, middleware) | ⭐⭐⭐⭐⭐ |
| **Astro 4.0** | ⭐⭐⭐⭐⭐ Perfect | 10-30KB | ⭐⭐⭐⭐⭐ Starlight | 10-20s | None | ⭐⭐⭐⭐ |
| **Remix** | ⭐⭐⭐⭐⭐ Native | 80-120KB | ⭐⭐⭐ Basic | 20-30s | None | ⭐⭐⭐⭐ |
| **Hono** | ⭐⭐⭐⭐⭐ Native | 5-15KB | ⭐⭐ None | 5-10s | None | ⭐⭐⭐ |
| **VitePress** | ⭐⭐⭐ Good | 60-100KB | ⭐⭐⭐⭐ Great | 10-20s | Static only | ⭐⭐⭐ |

### Documentation Engine Comparison

| Feature | Fumadocs (Next.js) | Starlight (Astro) | VitePress | Docusaurus |
|---------|-------------------|-------------------|-----------|------------|
| **MDX Support** | ✅ Excellent | ✅ Excellent | ❌ MD only | ✅ Good |
| **TypeScript** | ✅ Full | ✅ Full | ✅ Full | ✅ Full |
| **Bundle Size** | 150-200KB | 10-30KB | 60-80KB | 200-300KB |
| **AI/RAG Ready** | ✅ API routes | ✅ Endpoints | ⚠️ External | ⚠️ Complex |
| **Search** | Orama/Algolia | Pagefind | Local | Algolia |
| **Build Time** | 30-60s | 10-20s | 10-20s | 40-60s |

### Final Choice: Astro + Starlight

**Why Astro over Next.js:**
- **Bundle Size**: 10-30KB vs 150-200KB (critical for Cloudflare's 1MB limit)
- **Cloudflare Compatibility**: Native support, no workarounds needed
- **Build Speed**: 10-20s vs 30-60s
- **Purpose-Built**: Starlight is specifically for documentation sites
- **No Edge Limitations**: Next.js has issues with RSC, middleware on Workers

**Key Capabilities:**
- Full TypeScript support
- MDX for content (same as Fumadocs)
- React components when needed (optional)
- API endpoints for AI integration

### AI/RAG Clarification

Both Astro and Next.js have **identical AI capabilities**:
- Both can create API endpoints
- Both can call Cloudflare AI
- Both work with R2 + AutoRAG

The only difference is efficiency - Astro delivers the same functionality with less overhead.

### Cloudflare-Specific Considerations

**Next.js on Cloudflare Issues:**
```javascript
// Common problems:
- Function size exceeds 1MB limit
- No Node.js APIs (fs, path, crypto)
- No middleware support
- Script startup CPU timeout
- Requires complex adapter setup
```

**Astro on Cloudflare:**
```javascript
// Just works:
- Native edge support
- No adapter complexity
- Under size limits
- Fast cold starts
```

## 3. Content Architecture

### Single Source Strategy

To avoid maintaining documentation in multiple places:

```
Source: content/docs/*.mdx
           ↓
    Build Process
           ↓
Outputs:
├── guardy.dev (full docs)
├── README.md (summary for GitHub)
├── crates/guardy/README.md (summary for Cargo)
├── R2 Bucket (for AI/RAG indexing)
└── docs.rs (from Rust doc comments - separate)
```

### Content Distribution

| Location | What It Contains | Generated From |
|----------|-----------------|----------------|
| guardy.dev | Full documentation, guides, examples | MDX files (full) |
| GitHub README | Quick start, link to full docs | MDX files (extracted) |
| Cargo README | Installation, basic usage | MDX files (extracted) |
| docs.rs | API reference only | Rust doc comments |
| R2/RAG | Everything for AI queries | MDX files (indexed) |

## 4. Project Structure

```
guardy/
├── sites/
│   └── guardy.dev/
│       ├── src/
│       │   ├── content/
│       │   │   └── docs/        # MDX documentation
│       │   │       ├── getting-started.mdx
│       │   │       ├── installation.mdx
│       │   │       └── configuration.mdx
│       │   └── pages/
│       │       ├── index.astro  # Landing page
│       │       └── api/
│       │           └── search.ts # AI search endpoint
│       ├── astro.config.mjs
│       └── package.json
├── scripts/
│   ├── generate-readme.ts       # Creates README files
│   └── sync-to-r2.ts            # Uploads to R2 for RAG
└── .moon/
    └── tasks/
        └── guardy-dev.yml       # Moon task definitions
```

## 5. AI Search Implementation

### How It Works

1. **Documentation Storage**:
   - MDX files → Build → HTML (for browsing)
   - MDX files → Build → R2 Bucket → Cloudflare AutoRAG (for AI)

2. **Query Flow**:
   ```
   User Query → API Endpoint → Cloudflare AI → RAG Response
                     ↑
   Can be called from:
   - Website search box
   - Future Guardy MCP
   - Direct API calls
   ```

3. **Implementation** (same endpoint for all):
   ```typescript
   // src/pages/api/search.ts
   export async function POST({ request }) {
     const { query } = await request.json();

     const response = await env.AI.run(
       '@cf/meta/llama-2',
       {
         prompt: query,
         context: 'guardy-docs' // R2 bucket
       }
     );

     return new Response(JSON.stringify(response));
   }
   ```

## 6. Development Workflow

### Local Development
```bash
cd sites/guardy.dev
bun run dev              # Preview at localhost:4321
```

### Moon Integration
```yaml
# .moon/tasks/guardy-dev.yml
fileGroups:
  - id: 'site'
    files: ['sites/guardy.dev/**/*']

tasks:
  dev:
    command: 'bun run dev'
    inputs: ['site']

  build:
    command: 'bun run build'
    inputs: ['site']
    outputs: ['sites/guardy.dev/dist']

  deploy:
    command: 'wrangler pages deploy dist'
    deps: ['build']
```

### Content Updates
1. Edit MDX files in `src/content/docs/`
2. Run `moon run guardy-dev:build`
3. Script auto-generates README files
4. Script syncs to R2 for RAG
5. Deploy to Cloudflare Pages

## 7. Implementation Phases

### Phase 1: Basic Site (2-3 hours)
- [ ] Initialize Astro + Starlight
- [ ] Create landing page
- [ ] Add 3-4 documentation pages
- [ ] Setup local preview
- [ ] Configure Moon tasks

### Phase 2: Deployment (1 hour)
- [ ] Setup Cloudflare Pages
- [ ] Configure domain
- [ ] Test deployment pipeline

### Phase 3: Content Generation (2 hours)
- [ ] Create README generation script
- [ ] Setup automated sync
- [ ] Test content distribution

### Phase 4: AI Integration (2-3 hours)
- [ ] Setup R2 bucket
- [ ] Configure AutoRAG
- [ ] Create search endpoint
- [ ] Add search UI

## 8. Key Decisions Summary

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Framework | Astro + Starlight | Lighter, faster, built for docs |
| Content Format | MDX | Portable, supports components |
| Hosting | Cloudflare Pages | Edge-native, free tier sufficient |
| AI/Search | Cloudflare AI + R2 | Integrated, no external dependencies |
| Build System | Moon | Already in monorepo |
| Package Manager | Bun | 10-100x faster than npm, better DX |
| Language | TypeScript | Type safety, better DX |

## 9. Questions to Resolve

Before starting implementation:

1. **Domain Setup**: Is guardy.dev already registered and pointed to Cloudflare?
2. **Cloudflare Account**: Do we have access to Cloudflare dashboard?
3. **Content Priority**: Which documentation pages are most important for MVP?
4. **Branding**: Any specific colors, fonts, or design preferences?
5. **AI Model**: Which Cloudflare AI model to use? (Llama 2, Mistral, etc.)

## 10. Success Criteria

MVP is complete when:
- [ ] Site is live at guardy.dev
- [ ] Users can browse documentation
- [ ] Installation instructions are clear
- [ ] AI search returns relevant results
- [ ] README files are auto-generated
- [ ] Local development works smoothly

---

**Next Step**: Confirm the plan is clear and comprehensive, then begin Phase 1 implementation.