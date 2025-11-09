import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import cloudflare from '@astrojs/cloudflare';

// https://astro.build/config
export default defineConfig({
  site: 'https://guardy.dev',
  integrations: [
    starlight({
      title: '🛡️  Guardy',
      description: 'Fast, secure git hooks with secret scanning',
      logo: {
        src: './src/assets/logo.svg',
        alt: '🛡️  Guardy',
        replacesTitle: false,
      },
      social: [
        { href: 'https://gitlab.com/deepbrain.space/guardy', icon: 'gitlab', label: 'GitLab' },
      ],
      editLink: {
        baseUrl: 'https://gitlab.com/deepbrain.space/guardy/-/edit/main/',
      },
      customCss: [
        './src/styles/custom.css',
      ],
      sidebar: [
        {
          label: 'Getting Started',
          autogenerate: { directory: 'getting-started' },
        },
      ],
      defaultLocale: 'en',
      locales: {
        en: {
          label: 'English',
        },
      },
    }),
  ],
  output: 'static',
  adapter: cloudflare(),
  vite: {
    ssr: {
      external: ['sharp'],
    },
  },
});