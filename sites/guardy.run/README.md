# guardy.run

Simple Cloudflare Pages site that serves the Guardy installer script.

## Installation Command

```bash
curl https://guardy.run | sh
```

## Deployment

```bash
pnpm install
pnpm deploy
```

## How it Works

- `install.sh` - The installer script that detects OS/arch and downloads the appropriate binary
- `_redirects` - Cloudflare Pages redirect to serve install.sh at root path
- `_headers` - Sets proper content-type for shell script
- `wrangler.toml` - Cloudflare Pages configuration

## Domain Setup

Once deployed, configure the custom domain `guardy.run` in Cloudflare Pages dashboard.
