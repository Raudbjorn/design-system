<script lang="ts">
  import * as lib from './lib/index';
  import { CodeBlock, Kbd, Link, NavBar, Stack, Text, contrastRatio, dark } from './lib/index';
  import { setThemeMode, THEME_STORAGE, type ThemeMode } from './lib/theme/index';
  import pkg from '../package.json';
  import { DEV_AMBER_KEY } from './dev-theme';
  import Inventory from './dev/Inventory.svelte';
  import Targets from './dev/Targets.svelte';
  import ThemeLab from './dev/ThemeLab.svelte';

  // Counted from the public barrel: component exports are PascalCase functions.
  const componentCount = Object.entries(lib).filter(
    ([name, value]) => /^[A-Z][a-z]/.test(name) && typeof value === 'function'
  ).length;

  const colorChips = ['accent', 'accent-2', 'success', 'warning', 'info', 'error'];
  const surfaceChips = ['bg', 'surface-1', 'surface-2', 'surface-3'];

  // The picker offers the library's persisted modes plus amber. Amber is an
  // explicit data-theme, not a ThemeMode, so the page saves that choice itself
  // (dev-theme.ts) while system, dark, and light go through setThemeMode.
  type ThemeChoice = ThemeMode | 'amber';
  const themeChoices: ReadonlyArray<{ value: ThemeChoice; label: string }> = [
    { value: 'system', label: 'System' },
    { value: 'dark', label: 'Dark' },
    { value: 'light', label: 'Light' },
    { value: 'amber', label: 'Amber' }
  ];
  const root = document.documentElement;

  // The document is the source of truth: no data-theme means system.
  const readChoice = (): ThemeChoice => {
    const attr = root.getAttribute('data-theme');
    return attr === 'dark' || attr === 'light' || attr === 'amber' ? attr : 'system';
  };

  let choice = $state<ThemeChoice>(readChoice());
  let prefersLight = $state(false);
  const resolved = $derived(choice === 'system' ? (prefersLight ? 'light' : 'dark') : choice);

  function saveAmber(on: boolean) {
    try {
      if (on) localStorage.setItem(DEV_AMBER_KEY, '1');
      else localStorage.removeItem(DEV_AMBER_KEY);
    } catch {
      // Blocked storage (private mode, sandboxed frames) only costs persistence.
    }
  }

  function choose(next: ThemeChoice) {
    if (next === 'amber') {
      root.setAttribute('data-theme', 'amber');
      saveAmber(true);
    } else {
      saveAmber(false);
      setThemeMode(next);
    }
    choice = readChoice();
  }

  // T cycles the picker. The keycap in the component inventory names this binding.
  const cycleTheme = () => {
    const index = themeChoices.findIndex((option) => option.value === choice);
    choose(themeChoices[(index + 1) % themeChoices.length]!.value);
  };
  // Never while typing, and never with a modifier held, so browser and platform
  // shortcuts keep their meaning.
  const isTypingTarget = (target: EventTarget | null) => {
    const element = target as HTMLElement | null;
    if (!element) return false;
    const tag = element.tagName;
    return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || element.isContentEditable;
  };
  // Nor while a dialog holds focus: repainting the page under an open modal or
  // sheet reads as a fault, not a shortcut.
  const dialogIsOpen = () => root.querySelector('[role="dialog"]') !== null;

  // Another tab saved a theme: show it here too, without writing storage back.
  function applyStoredChoice() {
    let amber = false;
    let mode: string | null = null;
    try {
      amber = localStorage.getItem(DEV_AMBER_KEY) === '1';
      mode = localStorage.getItem(THEME_STORAGE.mode);
    } catch {
      return;
    }
    if (amber) root.setAttribute('data-theme', 'amber');
    else if (mode === 'dark' || mode === 'light') root.setAttribute('data-theme', mode);
    else root.removeAttribute('data-theme');
  }

  // Chips show what the active theme computes, with contrast measured from those
  // same values. They and the picker follow data-theme however it changes (this
  // picker, devtools, another tab) and follow the OS preference while no theme is set.
  let hex = $state<Record<string, string>>({});
  // Chips whose value the last theme change actually moved. They light up while
  // they are re-read, so measured-live is something the page shows, not claims.
  let measuredChips = $state<Set<string>>(new Set());
  let measureRun = $state(0);
  let measureTimer: ReturnType<typeof setTimeout> | undefined;
  // Plain copies, never read as state: an effect that reads what it writes loops.
  let lastHex: Record<string, string> = {};
  let measureRuns = 0;
  const MEASURE_HOLD_MS = 900;
  $effect(() => {
    const refresh = () => {
      choice = readChoice();
      const cs = getComputedStyle(root);
      const next = Object.fromEntries(
        [...colorChips, ...surfaceChips, 'border', 'text'].map((c) => [
          c,
          cs.getPropertyValue(`--sv-${c}`).trim()
        ])
      );
      // The first read has nothing to compare against, so nothing lights up on load.
      const changed = Object.keys(next).filter(
        (token) => lastHex[token] !== undefined && lastHex[token] !== next[token]
      );
      lastHex = next;
      hex = next;
      if (changed.length === 0) return;
      measuredChips = new Set(changed);
      // The run counter restarts the animation when a second switch lands mid-flight.
      measureRun = ++measureRuns;
      clearTimeout(measureTimer);
      measureTimer = setTimeout(() => (measuredChips = new Set()), MEASURE_HOLD_MS);
    };
    const scheme =
      typeof window.matchMedia === 'function' ? window.matchMedia('(prefers-color-scheme: light)') : null;
    const onScheme = () => {
      prefersLight = scheme?.matches ?? false;
      refresh();
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === null || event.key === THEME_STORAGE.mode || event.key === DEV_AMBER_KEY) {
        applyStoredChoice();
      }
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 't' && event.key !== 'T') return;
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (isTypingTarget(event.target) || dialogIsOpen()) return;
      event.preventDefault();
      cycleTheme();
    };
    onScheme();
    const observer = new MutationObserver(refresh);
    observer.observe(root, { attributes: true, attributeFilter: ['data-theme'] });
    scheme?.addEventListener('change', onScheme);
    window.addEventListener('storage', onStorage);
    window.addEventListener('keydown', onKey);
    return () => {
      observer.disconnect();
      scheme?.removeEventListener('change', onScheme);
      window.removeEventListener('storage', onStorage);
      window.removeEventListener('keydown', onKey);
      clearTimeout(measureTimer);
    };
  });

  const HEX = /^#[0-9a-f]{6}$/i;
  const receipt = (fg: string | undefined, bg: string | undefined) =>
    fg && bg && HEX.test(fg) && HEX.test(bg) ? `${contrastRatio(fg, bg).toFixed(2)}:1` : 'n/a';

  // The dark :root excerpt, built from tokens/palette.ts so it cannot drift from
  // the generated values. `html` is the same text pre-tokenized the way a
  // build-time highlighter would emit it.
  const excerptTokens = ['bg', 'surface-1', 'border', 'text', 'accent', 'accent-2', 'success', 'warning', 'info', 'error'] as const;
  const notes: Partial<Record<(typeof excerptTokens)[number], string>> = {
    accent: 'teal — everything interactive',
    'accent-2': 'coral — one emphasis per view'
  };
  const declaration = (token: (typeof excerptTokens)[number]) => `--sv-${token}: ${dark[token] ?? ''};`;
  const commentColumn = Math.max(
    ...excerptTokens.filter((t) => notes[t]).map((t) => declaration(t).length)
  ) + 1;
  const paletteCss = [
    ':root {',
    ...excerptTokens.map((t) => {
      const note = notes[t];
      return `  ${note ? `${declaration(t).padEnd(commentColumn)}/* ${note} */` : declaration(t)}`;
    }),
    '}'
  ].join('\n');
  const paletteHtml = [
    '<span class="tok-func">:root</span> {',
    ...excerptTokens.map((t) => {
      const note = notes[t];
      const base = `<span class="tok-var">--sv-${t}</span>: <span class="tok-string">${dark[t] ?? ''}</span>;`;
      const comment = note
        ? `${' '.repeat(commentColumn - declaration(t).length)}<span class="tok-comment">/* ${note} */</span>`
        : '';
      return `  ${base}${comment}`;
    }),
    '}'
  ].join('\n');

  const headingRamp = [
    { token: '--sv-fs-3xl / h1', level: 1, sample: 'Sveinbjörn' },
    { token: '--sv-fs-2xl / h2', level: 2, sample: 'Þingvellir' },
    { token: '--sv-fs-xl / h3', level: 3, sample: 'Reykjavík' },
    { token: '--sv-fs-lg / h4', level: 4, sample: 'Ísafjörður' }
  ] as const;

  const repo = 'https://github.com/Raudbjorn/design-system';
  const installCode = 'pnpm add github:Raudbjorn/design-system';
  const installHtml = '<span class="tok-func">pnpm</span> add <span class="tok-string">github:Raudbjorn/design-system</span>';
  const usageCode = `// main.ts
import '@svnbjrn/design/styles.css';
import { Button, CodeBlock, Stack } from '@svnbjrn/design';`;
  const usageHtml = `<span class="tok-comment">// main.ts</span>
<span class="tok-keyword">import</span> <span class="tok-string">'@svnbjrn/design/styles.css'</span>;
<span class="tok-keyword">import</span> { <span class="tok-var">Button</span>, <span class="tok-var">CodeBlock</span>, <span class="tok-var">Stack</span> } <span class="tok-keyword">from</span> <span class="tok-string">'@svnbjrn/design'</span>;`;
  const nextSteps = [
    { href: `${repo}#readme`, label: 'README', note: 'components, entry points, and theming' },
    { href: `${repo}/blob/main/docs/theme-packages.md`, label: 'docs/theme-packages.md', note: 'the world-theme format and its contrast gate' },
    { href: `${repo}/blob/main/docs/astro-integration.md`, label: 'docs/astro-integration.md', note: 'the Astro integration and component ports' },
    { href: `${repo}/blob/main/docs/qt-integration.md`, label: 'docs/qt-integration.md', note: 'Qt 6 stylesheets and palettes' },
    { href: `${repo}/blob/main/docs/extjs-integration.md`, label: 'docs/extjs-integration.md', note: 'ExtJS and Proxmox themes' },
    { href: `${repo}/blob/main/docs/tui-gallery.md`, label: 'docs/tui-gallery.md', note: 'the Ratatui terminal counterparts' }
  ];
</script>

<NavBar>
  {#snippet brand()}svnbjrn{/snippet}
  <Link href="#tokens">Tokens</Link>
  <Link href="#themes">Themes</Link>
  <Link href="#targets">Targets</Link>
  <Link href="#type">Type</Link>
  <Link href="#components">Components</Link>
  <Link href="#install">Install</Link>
  <Link href={repo} external>Source</Link>
</NavBar>

<main>
  <header class="hero">
    <h1><span class="at">@</span>svnbjrn/design<span class="caret" aria-hidden="true"></span></h1>
    <p class="deck">
      A dark-first Svelte 5 design system for developer tools: one lit teal accent on a
      near-black ramp, Iosevka for everything counted, and every value a <code>--sv-*</code> token.
    </p>
    <p class="meta">v{pkg.version} · {componentCount} components · Svelte 5 · {pkg.license}</p>
    <fieldset class="theme-picker">
      <legend>Theme</legend>
      <Stack gap={2}>
        <div class="segments">
          {#each themeChoices as option (option.value)}
            <label class="segment">
              <input
                type="radio"
                name="theme"
                value={option.value}
                checked={choice === option.value}
                onchange={() => choose(option.value)}
              />
              <span>{option.label}</span>
            </label>
          {/each}
        </div>
        <div role="status">
          <Text size="sm" tone="muted">
            {#if choice === 'system'}
              Following your OS preference, currently {resolved}.
            {:else if choice === 'amber'}
              Amber is set with <code>data-theme="amber"</code>. It is not a persisted library mode,
              so this page saves the choice itself.
            {:else}
              Saved by <code>setThemeMode</code> and restored before first paint.
            {/if}
          </Text>
        </div>
        <p class="shortcut-hint">
          <Text size="sm" tone="muted" as="span">Press <Kbd>T</Kbd> to cycle themes.</Text>
        </p>
      </Stack>
    </fieldset>
  </header>

  <Stack gap={12}>
    <section class="spec-section" id="tokens">
      <h2 class="section-title">Tokens are the contract <code class="sel">--sv-*</code></h2>
      <div class="token-grid">
        <CodeBlock code={paletteCss} html={paletteHtml} filename="colors.css" showLineNumbers />
        <Stack gap={4}>
          <div class="chip-row" aria-label="Semantic colors with contrast on bg">
            {#key measureRun}
              {#each colorChips as chip (chip)}
                <div class="chip" class:measured={measuredChips.has(chip)}>
                  <div class="swatch" style:background={`var(--sv-${chip})`}></div>
                  <span class="chip-label">{chip}</span>
                  <span class="chip-hex">{hex[chip]}</span>
                  <span class="chip-ratio">{receipt(hex[chip], hex.bg)}</span>
                </div>
              {/each}
            {/key}
          </div>
          <div class="chip-row" aria-label="Surfaces with body text contrast">
            {#key measureRun}
              {#each surfaceChips as chip (chip)}
                <div class="chip" class:measured={measuredChips.has(chip)}>
                  <div class="swatch" style:background={`var(--sv-${chip})`}></div>
                  <span class="chip-label">{chip}</span>
                  <span class="chip-hex">{hex[chip]}</span>
                  <span class="chip-ratio">text {receipt(hex.text, hex[chip])}</span>
                </div>
              {/each}
              <div class="chip" class:measured={measuredChips.has('border')}>
                <div class="swatch" style:background="var(--sv-border)"></div>
                <span class="chip-label">border</span>
                <span class="chip-hex">{hex.border}</span>
                <span class="chip-ratio">hairline</span>
              </div>
            {/key}
          </div>
          <Text size="sm" tone="muted">
            Ratios are measured live from the theme in use: each color against bg, and body text
            against each surface. Palette tests keep the semantic colors at 4.5:1 or more on bg in
            every built-in theme.
          </Text>
        </Stack>
      </div>
    </section>

    <section class="spec-section" id="themes">
      <h2 class="section-title">World themes: untrusted, gated, scoped</h2>
      <ThemeLab />
    </section>

    <section class="spec-section" id="targets">
      <h2 class="section-title">One source, five targets</h2>
      <Targets />
    </section>

    <section class="spec-section" id="type">
      <h2 class="section-title">Type ramp <code class="sel">--sv-fs-*</code></h2>
      <Stack gap={4}>
        {#each headingRamp as row (row.level)}
          <div class="ramp-row">
            <span class="ramp-label">{row.token}</span>
            <span class="ramp-sample" data-level={row.level} lang="is">{row.sample}</span>
          </div>
        {/each}
        <div class="ramp-row">
          <span class="ramp-label">--sv-fs-base</span>
          <Text>Body runs in Inter with a 1.5 line height; ö, þ and ð set clean at every size.</Text>
        </div>
        <div class="ramp-row">
          <span class="ramp-label">--sv-fs-sm · muted</span>
          <Text size="sm" tone="muted">Secondary copy sits one step down, one tone quieter.</Text>
        </div>
        <div class="ramp-row">
          <span class="ramp-label">--sv-fs-xs · faint</span>
          <Text size="xs" tone="faint">Captions and metadata idle at the AA floor.</Text>
        </div>
        <div class="ramp-row">
          <span class="ramp-label">--sv-font-mono</span>
          <Text size="sm" mono>pnpm add github:Raudbjorn/design-system</Text>
        </div>
      </Stack>
    </section>

    <section class="spec-section" id="components">
      <h2 class="section-title">{componentCount} components <code class="sel">[data-sv]</code></h2>
      <Inventory {componentCount} />
    </section>

    <section class="spec-section" id="install">
      <h2 class="section-title">Install from source</h2>
      <div class="install-grid">
        <Stack gap={4}>
          <Text>
            Not published to npm. Add it from GitHub; it needs Node.js 22.18 or newer, with Svelte 5
            as a peer dependency.
          </Text>
          <CodeBlock code={installCode} html={installHtml} filename="terminal" />
          <CodeBlock code={usageCode} html={usageHtml} filename="main.ts" />
        </Stack>
        <Stack gap={4}>
          <ul class="next-steps">
            {#each nextSteps as step (step.href)}
              <li>
                <Link href={step.href} external>{step.label}</Link>
                <span class="note">{step.note}</span>
              </li>
            {/each}
          </ul>
          <Text size="sm" tone="muted">
            In a clone of the repository, <code class="inline-code">pnpm run storybook</code> opens the component stories
            in dark, light, and amber.
          </Text>
        </Stack>
      </div>
    </section>
  </Stack>

  <footer class="page-footer">
    <span>{pkg.license} · Inter &amp; Iosevka under OFL-1.1</span>
    <Link href={repo} external>Raudbjorn/design-system</Link>
  </footer>
</main>

<style>
  :global(body) {
    margin: 0;
    background: var(--sv-bg);
    color: var(--sv-text);
    font-family: var(--sv-font-sans);
  }
  /* Browser surfaces take the palette too: selection, caret, native controls, scrollbars. */
  :global(html) {
    accent-color: var(--sv-accent);
    caret-color: var(--sv-accent);
    scrollbar-color: var(--sv-border) var(--sv-bg);
    /* Core tokens declare no color-scheme, so the page tells the browser which
       ground its own chrome should use: system defers to the OS, the explicit
       themes pin it. Amber is a dark ground. */
    color-scheme: light dark;
  }
  :global(html[data-theme='dark']),
  :global(html[data-theme='amber']) {
    color-scheme: dark;
  }
  :global(html[data-theme='light']) {
    color-scheme: light;
  }
  :global(::selection) {
    background: color-mix(in oklab, var(--sv-accent) 35%, transparent);
    color: var(--sv-text-strong);
  }

  /* Two densities: prose and code keep their reading measure (55ch below), while
     paired evidence and grids use the frame's width. */
  main {
    max-width: 72rem;
    margin-inline: auto;
    padding: var(--sv-space-8) var(--sv-space-4) var(--sv-space-12);
  }

  .hero { margin-bottom: var(--sv-space-12); }
  .hero h1 {
    margin: 0;
    font-family: var(--sv-font-mono);
    /* Bold role (650). Iosevka ships only 400 and 700 faces, so this renders with 700. */
    font-weight: var(--sv-font-weight-bold);
    font-size: var(--sv-fs-3xl);
    line-height: var(--sv-lh-tight);
    color: var(--sv-text-strong);
  }
  .hero .at { color: var(--sv-accent); }
  /* Terminal caret: the title reads as a shell line, the system's own vernacular. */
  .caret {
    display: inline-block;
    width: 0.5ch;
    height: 1.05em;
    margin-left: 0.12em;
    vertical-align: -0.14em;
    background: var(--sv-accent);
    animation: sv-blink 1.15s ease-in-out infinite;
  }
  @keyframes sv-blink {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.2; }
  }

  /* One page-load moment: the hero settles into place. It is visible from the first
     frame; only a short translate moves, and sections never animate. */
  @keyframes sv-rise {
    from { transform: translateY(0.5rem); }
    to { transform: none; }
  }
  .hero { animation: sv-rise 0.5s cubic-bezier(0.2, 0.7, 0.2, 1) both; }
  .deck {
    margin: var(--sv-space-3) 0 0;
    color: var(--sv-text-muted);
    line-height: var(--sv-lh-normal);
  }
  /* One prose measure. Inter's 0 is wider than its average letter, so 55ch sets
     about 70 characters per line. */
  .deck,
  main :global(p[data-sv='text']) {
    max-width: 55ch;
    text-wrap: pretty;
  }
  .deck code,
  .theme-picker code,
  .inline-code {
    font-family: var(--sv-font-mono);
    font-size: 0.9em;
    color: var(--sv-text-strong);
  }
  .meta { margin: var(--sv-space-3) 0 0; }

  .spec-section {
    border-top: 1px solid var(--sv-border);
    padding-top: var(--sv-space-8);
    /* Anchored sections land below the sticky NavBar, not under it. */
    scroll-margin-top: calc(var(--sv-space-12) + var(--sv-space-4));
  }
  /* Section titles take the Title role in Inter so they outrank the inventory's
     group titles; the selector a section documents sits beside it in Iosevka. */
  .section-title {
    margin: 0 0 var(--sv-space-4);
    font-family: var(--sv-font-sans);
    font-size: var(--sv-fs-xl);
    font-weight: var(--sv-font-weight-bold);
    line-height: var(--sv-lh-tight);
    color: var(--sv-text-strong);
    text-wrap: balance;
  }
  .section-title .sel {
    margin-inline-start: var(--sv-space-2);
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    font-weight: var(--sv-font-weight-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
    white-space: nowrap;
  }
  /* Mono labels name tokens, values, and metadata. They never drop below
     --sv-fs-sm, and tracking opens the narrow Iosevka letterforms on dark grounds. */
  .meta,
  .theme-picker legend,
  .chip-label,
  .chip-hex,
  .chip-ratio,
  .ramp-label,
  .page-footer {
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    line-height: var(--sv-lh-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sv-space-4) var(--sv-space-3);
  }
  .chip {
    display: flex;
    flex-direction: column;
    gap: var(--sv-space-1);
  }
  .swatch {
    width: 2.25rem;
    height: 2.25rem;
    border: 1px solid var(--sv-border);
    border-radius: var(--sv-radius-sm);
  }
  /* The value is what readers compare and copy; its name stays one tone quieter. */
  .chip-hex { color: var(--sv-text); }
  /* A re-measured value arrives lit and settles into its own tone. The theme lab
     receipts answer a package change the same way: one idea, two places. Color
     only, so it still reads under reduced motion. */
  /* The lit colour is held before it settles. An ease-out from the first frame
     resolves in about 40ms, which runs without ever being seen. */
  @keyframes sv-measure {
    0%,
    35% { color: var(--sv-accent); }
  }
  .chip.measured .chip-hex,
  .chip.measured .chip-ratio {
    animation: sv-measure 450ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .ramp-row {
    display: grid;
    grid-template-columns: 10rem 1fr;
    align-items: baseline;
    gap: var(--sv-space-3);
  }
  .ramp-sample {
    font-family: var(--sv-font-sans);
    font-weight: var(--sv-font-weight-bold);
    line-height: var(--sv-lh-tight);
    color: var(--sv-text-strong);
  }
  .ramp-sample[data-level='1'] { font-size: var(--sv-fs-3xl); }
  .ramp-sample[data-level='2'] { font-size: var(--sv-fs-2xl); }
  .ramp-sample[data-level='3'] { font-size: var(--sv-fs-xl); }
  .ramp-sample[data-level='4'] { font-size: var(--sv-fs-lg); }

  .token-grid,
  .install-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sv-space-6);
    align-items: start;
  }

  .next-steps {
    display: grid;
    gap: var(--sv-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .next-steps li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--sv-space-3);
    font-size: var(--sv-fs-sm);
  }
  .next-steps .note { color: var(--sv-text-muted); }
  /* A standalone link is a pointer target: WCAG 2.5.8 wants 24px, and these set at
     --sv-fs-sm, so the box is padded rather than the type enlarged. Links inside a
     sentence are exempt and keep their measure. */
  .next-steps :global(a),
  .page-footer :global(a) {
    padding-block: 3px;
  }

  /* Theme picker: native radios, so arrow keys move the choice and the group
     announces its legend. The invisible input covers its whole segment. */
  .theme-picker {
    margin: var(--sv-space-6) 0 0;
    padding: 0;
    border: 0;
    min-inline-size: 0;
  }
  .theme-picker legend {
    padding: 0;
    margin-block-end: var(--sv-space-2);
  }
  .segments {
    display: inline-flex;
    flex-wrap: wrap;
    align-self: flex-start;
    border: 1px solid var(--sv-border);
    border-radius: var(--sv-radius-md);
    background: var(--sv-surface-1);
  }
  .segment {
    position: relative;
    display: flex;
  }
  .segment + .segment { border-inline-start: 1px solid var(--sv-border); }
  .segment input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }
  .segment span {
    display: flex;
    align-items: center;
    min-block-size: 2.25rem;
    padding-inline: var(--sv-space-3);
    font-family: var(--sv-font-sans);
    font-size: var(--sv-fs-sm);
    font-weight: var(--sv-font-weight-medium);
    color: var(--sv-text-muted);
    transition: color 120ms ease, background-color 120ms ease, box-shadow 120ms ease;
  }
  .segment:first-child span { border-start-start-radius: var(--sv-radius-md); border-end-start-radius: var(--sv-radius-md); }
  .segment:last-child span { border-start-end-radius: var(--sv-radius-md); border-end-end-radius: var(--sv-radius-md); }
  .segment:hover span { color: var(--sv-accent); }
  .segment input:checked + span {
    color: var(--sv-text-strong);
    background: var(--sv-surface-3);
    box-shadow: inset 0 -2px 0 var(--sv-accent);
  }
  .segment input:focus-visible + span {
    position: relative;
    z-index: 1;
    outline: 2px solid var(--sv-accent);
    outline-offset: 2px;
  }

  .page-footer {
    margin-top: var(--sv-space-12);
    border-top: 1px solid var(--sv-border);
    padding-top: var(--sv-space-4);
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--sv-space-4);
    flex-wrap: wrap;
  }

  /* The binding works on any keyboard; the hint is only for a visitor who has one
     to take it up with. The keycap cell in the inventory names it either way. */
  .shortcut-hint { display: none; margin: 0; }
  @media (hover: hover) and (pointer: fine) {
    .shortcut-hint { display: block; }
  }

  /* --sv-bp-md and --sv-bp-lg; custom props can't appear in @media conditions. */
  @media (min-width: 768px) {
    main { padding-inline: var(--sv-space-6); }
  }
  @media (min-width: 1024px) {
    .token-grid { grid-template-columns: minmax(0, 7fr) minmax(0, 5fr); }
    .install-grid { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); }
  }

  /* --sv-bp-sm; custom props can't appear in @media conditions. */
  @media (max-width: 640px) {
    .hero h1 { font-size: var(--sv-fs-2xl); }
    .ramp-row { grid-template-columns: 1fr; gap: var(--sv-space-1); }
  }

  /* Touch: 44px theme segments. */
  @media (pointer: coarse) {
    .segment span { min-block-size: 2.75rem; }
  }

  @media (prefers-reduced-motion: reduce) {
    .hero,
    .caret { animation: none; }
  }
</style>
