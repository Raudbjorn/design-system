# @svnbjrn/design

[![Covered by Argos Visual Testing](https://argos-ci.com/badge.svg)](https://app.argos-ci.com/argos-ci-2/design-system/reference)

A dark-first, developer-native **Svelte 5** component library with design
tokens, self-hosted fonts, 28 core components, and two opt-in visual languages.
The core stays restrained: one primary accent (teal `#4ec9b0`), one secondary
(coral `#e06c75`), a near-black neutral ramp, and a first-class
syntax-highlighted `CodeBlock`.

- **Framework:** Svelte 5 (runes, snippets)
- **Styling:** CSS custom properties (`--sv-*`), light + dark via
  `prefers-color-scheme` and a `[data-theme]` override
- **Type:** Inter (UI) + Iosevka (code), self-hosted and subset

## Install

Not published to npm. Consume from source:

```bash
pnpm add github:Raudbjorn/design-system
```

The package requires Node.js 22.18.0 or newer and has Svelte 5 as a peer dependency.

### Native TUI

The Crepus/Ratatui counterparts for all 28 components and the Homelab terminal
gallery are documented in [docs/tui-gallery.md](docs/tui-gallery.md). Launch
the real terminal renderer with:

```bash
pnpm run tui:gallery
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
  <CodeBlock code={`const x = 1;`} filename="demo.ts" showLineNumbers />
</Stack>
```

### Package entry points

| Import | Purpose |
| --- | --- |
| `@svnbjrn/design` | 28 core Svelte components, palettes, `defineTheme`, and common vernacular helpers |
| `@svnbjrn/design/styles.css` | Core tokens, bundled fonts, cascade layers, and dark, light, and explicit amber themes |
| `@svnbjrn/design/tokens` | Typed core palettes and token names |
| `@svnbjrn/design/theme` | Framework-agnostic world-theme parser, CSS emitter, runtime appliers, mode persistence, and boot script |
| `@svnbjrn/design/theme/svelte` | Svelte world-theme wrapper |
| `@svnbjrn/design/generate` | Deterministic seed-to-theme generator API |
| `@svnbjrn/design/vernacular` | Untrusted catalog parser, resolver, terminology checks, escaping, and pseudo-localization |
| `@svnbjrn/design/vernacular/svelte` | Svelte vernacular context |
| `@svnbjrn/design/vermis` + `/vermis/styles.css` | Opt-in occult-ornate Vermis component and token system |
| `@svnbjrn/design/carter` + `/carter/styles.css` | Opt-in modern-mystery Carter component and token system |
| `@svnbjrn/design/astro` | Astro integration: token CSS, pre-paint boot script, build-time world themes |
| `@svnbjrn/design/astro/components` | Native `.astro` ports of the 17 zero-JS components |
| `@svnbjrn/design/qss/*.qss` | Generated dark, light, and explicit amber Qt Style Sheets |
| `@svnbjrn/design/qt` | QPalette JSON emitter (`emitQtPalette`, `QT_ROLES`) |
| `@svnbjrn/design/qt/*.json` | Generated QPalette role maps per theme (dark, light, amber) |
| `@svnbjrn/design/tokens/*.json` | Resolved cross-platform token maps |

### Theming

The library is dark by default. To force a theme, set `data-theme` on a root
element:

```html
<html data-theme="light"> … </html>
```

Everything is a token — override any `--sv-*` custom property to re-skin.
Token declarations live in cascade layers ordered
`sv.base < sv.theme < sv.world < sv.user`; your own **unlayered** overrides
beat all of them (that keeps existing consumers working). To override tokens
that a runtime world theme should still be able to beat, write into
`@layer sv.base`; to beat world themes, use `@layer sv.user` or stay
unlayered.

### Theming as data (programmatic overrides)

For quick programmatic re-skins — hand-written presets or palettes extracted
from source material — build the override as data and let the library gate it:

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
  // and component-aware WCAG failures. Drop the named tokens and retry to
  // clamp to the selected base palette.
  console.warn(result.issues);
}
```

The component-aware gates check the pairs components render: text on each
surface and on filled buttons at rest (`contrastGates`), plus button text on
each fill's hover mix, 15% toward `mix-target` (`hoverContrastGates`). A hover
failure comes back as a `contrast` issue with `state: 'hover'`.

`defineTheme` also takes an ordered array of layers — later layers win per
token, giving the strict `base → world → activity → user-override` precedence
— and `swapTheme` applies a theme through the View Transitions API when
available (instant fallback otherwise), resolving to the next disposer.

### World theming (runtime theme packages)

Themes are also **data**: a world-theme package is a JSON manifest plus
sparse DTCG token overrides (see `docs/theme-packages.md`). The runtime
engine validates every value against a strict grammar, contrast-gates the
result against WCAG AA on the effective palette, and applies it in
`@layer sv.world`:

```ts
import { parseWorldTheme, switchWorldTheme, themeBootScript } from '@svnbjrn/design/theme';

const parsed = parseWorldTheme(packageJson); // Result<WorldTheme, ThemeIssue[]>
if (parsed.ok) await switchWorldTheme(parsed.value); // View Transitions when available
```

- Scoped previews: `applyWorldTheme(theme, { scope: element })` themes a
  subtree via `data-sv-world`; multiple previews coexist.
- FOUC: paste `themeBootScript` into an inline `<script>` in `app.html`
  **before** stylesheet links — it restores the persisted mode and the
  validated, localStorage-cached world CSS pre-paint. For SSR-known themes
  render `worldThemeToCss(theme)` into `<svelte:head>` instead.
- Svelte wrapper: `createWorldTheme()` from `@svnbjrn/design/theme/svelte`.

### Generating themes from content

`@svnbjrn/design/generate` turns extracted seed colors (e.g. K-Means
dominants from uploaded art) into a complete package whose every pairing
meets WCAG AA **by construction** — contrast targets are inputs to the
solver, not an audit afterward:

After installation, the package exposes the `design-generate` binary:

```bash
pnpm exec design-generate --seeds "#c9a227,#b5473a" --name grimdark-hive --hints grimdark
```

The same API runs in the browser (see the Storybook **Theme Lab** story).

### Qt / QSS

The token build also emits per-theme Qt artifacts for PySide6/Qt consumers:
`@svnbjrn/design/qss/{dark,light,amber}.qss` style sheets,
`@svnbjrn/design/qt/{dark,light,amber}.palette.json` QPalette role maps (from
the `@svnbjrn/design/qt` emitter), plus `bin/sv_design_qt.py` — a stdlib-only
runtime helper that validates the palette and applies Fusion → palette → QSS —
and `bin/qt-theme-install.sh`, a copy-only vendoring installer for Python
projects. See `docs/qt-integration.md` (and `docs/bones-integration.md` for
the resolved-token-map use).

### ExtJS / Proxmox

The same build emits ExtJS override sheets — `@svnbjrn/design/extjs/theme-sv-dark.css`,
`…-light.css`, and `…-amber.css` — that restyle ExtJS 7's own widgets from the `--sv-*` tokens.
They install into Proxmox VE / PBS / PMG with `bin/proxmox-theme-install.sh`, and
`design-generate --extjs <file>` emits one for a generated world theme. No Svelte
components are involved. See `docs/extjs-integration.md`.

### Astro

`@svnbjrn/design/astro` is an integration: one entry in `astro.config.mjs` wires
the token stylesheet, the pre-paint boot script (Astro has no `app.html`, so
otherwise every layout hand-wires it), and a **build-time** world theme —
parsed, contrast-gated, and turned into CSS during Astro's `astro:config:setup`
hook, instead of applied after hydration. `@svnbjrn/design/astro/components`
carries native `.astro` ports of the 17 components that have no state and no
handlers, plus `Button` as a documented exception (ported without its Svelte
`onclick` prop), so they ship zero JS; the 11 interactive ones stay Svelte and
take a `client:` directive. A parity test renders both implementations and
compares them. See `docs/astro-integration.md`.

### Vernacular (world-flavored UI strings)

`@svnbjrn/design/vernacular` ingests an **untrusted** per-world string catalog
(machine/LLM-generated), parses it like hostile input (NFC, rejects control /
bidirectional-override / invisible-format characters, length-caps per slot),
and resolves it into component props with a world → English fallback and a
plain-language toggle. Producer/CI helpers: `checkTerminology` (coverage /
drift), `pseudoLocalize`, and `vernacularToJson()` for plain native and
accessibility sinks. Escape only at an actual HTML sink with `escapeHtml`; Qt
widgets should use `Qt::PlainText`. A single world bundle may carry both
`tokens` and `strings`; each parser reads its own half. Svelte consumers can
share the resolved catalog through `@svnbjrn/design/vernacular/svelte`.

### Alternative design languages

Vermis and Carter are intentionally separate from the core `--sv-*` system.
Each has its own component barrel and required stylesheet, so opting into one
cannot silently restyle core components:

```svelte
<script>
  import '@svnbjrn/design/vermis/styles.css';
  import { VermisButton, VermisCard } from '@svnbjrn/design/vermis';

  import '@svnbjrn/design/carter/styles.css';
  import { CarterCaseFile, CarterStatusTag } from '@svnbjrn/design/carter';
</script>

<VermisCard>
  <VermisButton>Descend</VermisButton>
</VermisCard>

<div data-carter-theme="dossier">
  <CarterCaseFile>
    <CarterStatusTag status="open" />
  </CarterCaseFile>
</div>
```

Vermis ships the `--layform-*` token surface. Carter ships `--carter-*` tokens
and two `[data-carter-theme]` modes: `field` (dark, default) and `dossier`
(light).

### Verified decisions

From the 2026 world-theming research pass:

- **OKLCH gamut mapping** uses CSS Color 4 **MINDE** (`gamutMapOklch`), matching
  what browsers paint for out-of-gamut extracted seeds (verified against
  culori's `toGamut`).

Non-goals confirmed by the same pass:

- **APCA / WCAG 3 contrast** — APCA was pulled from the WCAG 3 draft (2023) and
  is still not the standard as of April 2026. The gate stays **WCAG 2 AA**; no
  APCA gate is added.
- **View Transitions API** — ~89% global support; the existing `swapTheme` /
  `switchWorldTheme` transition is used as-is, no fallback shim needed.

## Components

The default entry point exports **28 core components**:

- **Atoms:** Text, Heading, Button, Link, Badge, Icon, Kbd, Avatar, Input,
  Select, Checkbox, Radio, Switch, Alert, Tooltip, Spinner, Progress
- **Layout:** Stack
- **Molecules:** Card, CodeBlock, NavBar, StatCard, Tabs, Table, Timeline,
  Breadcrumb, Modal, Sheet

The opt-in Vermis and Carter barrels add their own atoms, layouts, molecules,
and templates; they are not included in the core count.

`CodeBlock` renders **pre-tokenized** highlight HTML (from a build-time
highlighter such as Shiki, with token classes mapping to `--sv-syn-*`); it
ships no client-side highlighter. Copy-to-clipboard always copies the raw
`code`. `showLineNumbers` renders a gutter derived from `code`, ignores one
trailing newline, and emits a development warning when supplied `html` does
not preserve that line count. `copyLabel` and `copiedLabel` localize the
visible copy states. `copyAriaLabel` customizes the idle accessible name and
must include the visible `copyLabel` to preserve label-in-name.

## Develop

```bash
pnpm install
pnpm dev          # standalone Vite preview page (all components, dark/light)
pnpm test         # Vitest + @testing-library/svelte (unit, jsdom)
CI= pnpm test:visual # Storybook visual tests (Chromium, no Argos upload)
pnpm check        # svelte-check (strict)
pnpm build        # regenerate tokens + fonts, then svelte-package -> dist/
```

Visual testing is documented in [docs/visual-testing.md](docs/visual-testing.md):
every story runs in dark, light, and amber. The Argos CI job is currently
disabled, so run the Chromium story suite and Storybook build locally.

Design tokens are generated from a single DTCG source
(`src/lib/tokens/*.tokens.json` + the `themes.ts` registry) via
`pnpm run tokens` — outputs (`colors.css`, `scale.css`, `palette.ts`,
`resolved/*.tokens.json`, `qss/*.qss`, `qt/*.palette.json`, `extjs/theme-sv-*.css`) are committed
and drift-guarded by
tests. Adding a built-in theme is one token file plus one registry entry.
Fonts are subset from `assets/fonts-src/` via `pnpm run fonts`.

## License

Source code: **MIT** (see `LICENSE`).
Bundled fonts (Inter, Iosevka): **SIL OFL 1.1** (see `THIRD_PARTY_NOTICES.md`).
