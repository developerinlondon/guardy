# Guardy.dev Website

Documentation website for Guardy built with Astro + Starlight.

## Tech Stack

- **Framework**: Astro 4.0
- **Documentation**: Starlight
- **Hosting**: Cloudflare Pages
- **Package Manager**: Bun
- **Linter**: Oxlint (200x faster than ESLint)
- **Formatter**: Dprint

## Development

```bash
# Install dependencies
bun install

# Start dev server
bun run dev

# Build for production
bun run build

# Preview production build
bun run preview
```

## Project Structure

```
sites/guardy.dev/
├── src/
│   ├── content/
│   │   └── docs/        # MDX documentation files
│   └── pages/
│       ├── index.astro  # Landing page
│       └── api/
│           └── search.ts # AI-powered search endpoint
├── astro.config.mjs     # Astro configuration
└── package.json         # Project dependencies
```

## Moon Integration

This site is integrated with Moon for monorepo task management. Use:

```bash
# From repository root
moon run guardy-dev:dev    # Start dev server
moon run guardy-dev:build  # Build site
moon run guardy-dev:deploy # Deploy to Cloudflare
```

## Deployment

Automatically deployed to Cloudflare Pages on push to main branch.
