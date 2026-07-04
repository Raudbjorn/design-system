# @svnbjrn/design

A dark-first, developer-native **Svelte 5** component library — design tokens,
self-hosted fonts, and 13 components. Restrained by design: one primary accent
(teal `#4ec9b0`), one secondary (coral `#e06c75`), a near-black neutral ramp,
and a first-class syntax-highlighted `CodeBlock`.

- **Framework:** Svelte 5 (runes, snippets)
- **Styling:** CSS custom properties (`--sv-*`), light + dark via
  `prefers-color-scheme` and a `[data-theme]` override
- **Type:** Inter (UI) + Iosevka (code), self-hosted and subset

## Install

Not published to npm. Consume from source:

```bash
pnpm add github:Raudbjorn/design-system
```

## Usage

Import the stylesheet once (it carries the tokens, fonts, and theme), then use
components:

```svelte
<script>
  import '@svnbjrn/design/styles.css';
  import { Button, Card, CodeBlock, StatCard, Stack } from '@svnbjrn/design';
</script>

<Stack gap={4}>
  <Button variant="primary">Ship it</Button>
  <StatCard value="128" label="Deploys" tone="accent-2" />
  <CodeBlock code={`const x = 1;`} filename="demo.ts" />
</Stack>
```

### Theming

The library is dark by default. To force a theme, set `data-theme` on a root
element:

```html
<html data-theme="light"> … </html>
```

Everything is a token — override any `--sv-*` custom property to re-skin.
Library tokens live in the `sv.tokens` cascade layer, so consumer overrides
(layered later or unlayered) always win, whatever their specificity.

### Theming as data

For programmatic re-skins — hand-written presets or palettes extracted from
source material — build the override as data and let the library gate it:

```ts
import { applyTheme, defineTheme } from '@svnbjrn/design';

const result = defineTheme(
  { bg: '#16120c', text: '#e0d3bd', accent: '#ff9d45' },
  { base: 'dark' } // the palette it will layer over
);

if (result.ok) {
  const dispose = applyTheme(result.theme); // reversible; scoped via { selector }
} else {
  // Errors as values: unknown tokens, non-hex colors (CSS-injection guard),
  // and WCAG failures (AA 4.5:1 text, 3:1 UI — the same gates the built-in
  // palettes pass). Drop the named tokens and retry to clamp to the base.
  console.warn(result.issues);
}
```

`defineTheme` also takes an ordered array of layers — later layers win per
token, giving the strict `base → world → activity → user-override` precedence.
`swapTheme(theme, { dispose })` swaps themes with a View Transitions crossfade
where the browser supports it (instant otherwise), removing the old theme via
`dispose` inside the same frame and resolving to the next disposer:

```ts
const world = defineTheme([worldOverrides, userPrefs]); // later layer wins
if (world.ok) {
  dispose = await swapTheme(world.theme, { dispose }); // animated when supported
}
```

`themeCss(theme, selector?)` returns the raw CSS block if you'd rather ship it
yourself. The full token set is also exported as W3C DTCG JSON for other
renderers (Style Dictionary, QSS generators, …):

```ts
import tokens from '@svnbjrn/design/tokens.json';
```

### Vernacular

The few built-in UI strings are props with English defaults, so worlds can
re-voice them without forking components: `CodeBlock` takes `copyLabel`,
`copiedLabel`, `copyAriaLabel`; `NavBar` takes `navLabel`, `menuLabel`.
The `Vernacular` type packages these props as a world's frozen string catalog
for spreading into components (`<CodeBlock {...vernacular.codeBlock} … />`).

## Components

**Atoms:** Text, Heading, Button, Link, Badge, Icon, Kbd, Avatar
**Layout:** Stack
**Molecules:** Card, CodeBlock, NavBar, StatCard

`CodeBlock` renders **pre-tokenized** highlight HTML (from a build-time
highlighter such as Shiki, with token classes mapping to `--sv-syn-*`); it
ships no client-side highlighter. Copy-to-clipboard always copies the raw
`code`. `showLineNumbers` renders a line-number gutter, numbered from `code`.

## Develop

```bash
pnpm install
pnpm dev        # standalone Vite preview page (all components, dark/light)
pnpm test       # Vitest + @testing-library/svelte
pnpm check      # svelte-check (strict)
pnpm build      # regenerate tokens + fonts, then svelte-package -> dist/
```

Design tokens are generated from a single typed source
(`src/lib/tokens/palette.ts` + `scale.ts`) via `pnpm run tokens`, which emits
`colors.css`, `scale.css`, and the DTCG `tokens.json`; fonts are subset from
`assets/fonts-src/` via `pnpm run fonts`.

## License

Source code: **MIT** (see `LICENSE`).
Bundled fonts (Inter, Iosevka): **SIL OFL 1.1** (see `THIRD_PARTY_NOTICES.md`).
