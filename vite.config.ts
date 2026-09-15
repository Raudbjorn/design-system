import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { themeBootScript } from './src/lib/theme/boot.ts';
import { devAmberBootScript } from './src/dev-theme.ts';

// Pre-paint theme restore for the standalone preview page: the same inline
// themeBootScript consumers paste into app.html, then the page's own amber
// choice. Only index.html gets it; Storybook's iframe keeps its theme decorator.
const devThemeBoot = (): Plugin => ({
  name: 'sv-dev-theme-boot',
  transformIndexHtml(_html, ctx) {
    if (ctx.path !== '/index.html') return;
    return [
      { tag: 'script', children: `${themeBootScript}\n${devAmberBootScript}`, injectTo: 'head-prepend' }
    ];
  }
});

export default defineConfig({ plugins: [devThemeBoot(), svelte()] });
