<script lang="ts">
  import {
    Avatar,
    Badge,
    Button,
    Card,
    CodeBlock,
    Heading,
    Icon,
    Kbd,
    Link,
    NavBar,
    Stack,
    StatCard,
    Text
  } from './lib/index';
  import { setThemeMode, THEME_STORAGE, type ThemeMode } from './lib/theme/index';
  import { DEV_AMBER_KEY } from './dev-theme';

  const colorChips = ['accent', 'accent-2', 'success', 'warning', 'info', 'error'];
  const neutralChips = ['bg', 'surface-1', 'surface-2', 'surface-3', 'border'];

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

  // Chips show what the active theme computes, so in light and amber they differ
  // from the dark excerpt in the code block. They and the picker follow
  // data-theme however it changes (this picker, devtools, another tab) and follow
  // the OS preference while no theme is set.
  let hex = $state<Record<string, string>>({});
  $effect(() => {
    const refresh = () => {
      choice = readChoice();
      const cs = getComputedStyle(root);
      hex = Object.fromEntries(
        [...colorChips, ...neutralChips].map((c) => [c, cs.getPropertyValue(`--sv-${c}`).trim()])
      );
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
    onScheme();
    const observer = new MutationObserver(refresh);
    observer.observe(root, { attributes: true, attributeFilter: ['data-theme'] });
    scheme?.addEventListener('change', onScheme);
    window.addEventListener('storage', onStorage);
    return () => {
      observer.disconnect();
      scheme?.removeEventListener('change', onScheme);
      window.removeEventListener('storage', onStorage);
    };
  });

  // The dark palette from tokens/palette.ts, shown through the system's own
  // signature component. `code` is the copy source; `html` is the same text
  // pre-tokenized the way a build-time highlighter would emit it.
  const paletteCss = `:root {
  --sv-bg: #191919;
  --sv-surface-1: #1e1e1e;
  --sv-border: #3c3c3c;
  --sv-text: #d4d4d4;
  --sv-accent: #4ec9b0;   /* teal — everything interactive */
  --sv-accent-2: #e06c75; /* coral — one emphasis per view */
  --sv-success: #74a55e;
  --sv-warning: #ffa500;
  --sv-info: #6fa8c7;
  --sv-error: #ff4a01;
}`;
  const paletteHtml = `<span class="tok-func">:root</span> {
  <span class="tok-var">--sv-bg</span>: <span class="tok-string">#191919</span>;
  <span class="tok-var">--sv-surface-1</span>: <span class="tok-string">#1e1e1e</span>;
  <span class="tok-var">--sv-border</span>: <span class="tok-string">#3c3c3c</span>;
  <span class="tok-var">--sv-text</span>: <span class="tok-string">#d4d4d4</span>;
  <span class="tok-var">--sv-accent</span>: <span class="tok-string">#4ec9b0</span>;   <span class="tok-comment">/* teal — everything interactive */</span>
  <span class="tok-var">--sv-accent-2</span>: <span class="tok-string">#e06c75</span>; <span class="tok-comment">/* coral — one emphasis per view */</span>
  <span class="tok-var">--sv-success</span>: <span class="tok-string">#74a55e</span>;
  <span class="tok-var">--sv-warning</span>: <span class="tok-string">#ffa500</span>;
  <span class="tok-var">--sv-info</span>: <span class="tok-string">#6fa8c7</span>;
  <span class="tok-var">--sv-error</span>: <span class="tok-string">#ff4a01</span>;
}`;

  const headingRamp = [
    { token: '--sv-fs-3xl / h1', level: 1, sample: 'Sveinbjörn' },
    { token: '--sv-fs-2xl / h2', level: 2, sample: 'Þingvellir' },
    { token: '--sv-fs-xl / h3', level: 3, sample: 'Reykjavík' },
    { token: '--sv-fs-lg / h4', level: 4, sample: 'Ísafjörður' }
  ] as const;

  // Nerd-Font PUA glyphs the Iosevka subset keeps (U+F000–F2FF).
  const glyphs = { terminal: '', code: '', github: '' };
</script>

<NavBar>
  {#snippet brand()}svnbjrn{/snippet}
  <Link href="#tokens">Tokens</Link>
  <Link href="#type">Type</Link>
  <Link href="#components">Components</Link>
  <Link href="https://github.com/Raudbjorn/design-system" external>Source</Link>
</NavBar>

<main>
  <header class="hero">
    <h1><span class="at">@</span>svnbjrn/design<span class="caret" aria-hidden="true"></span></h1>
    <p class="deck">
      A personal, dark-first developer design system: two accents, a near-black ramp, and
      Iosevka as a feature — every value a <code>--sv-*</code> token.
    </p>
    <p class="meta">v0.0.0 · 13 components · Svelte 5 · MIT</p>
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
      </Stack>
    </fieldset>
  </header>

  <Stack gap={12}>
    <section class="spec-section" id="tokens">
      <h2 class="section-title">--sv-* · tokens are the contract</h2>
      <Stack gap={4}>
        <CodeBlock code={paletteCss} html={paletteHtml} filename="colors.css" showLineNumbers />
        <div class="chip-row">
          {#each colorChips as chip (chip)}
            <div class="chip">
              <div class="swatch" style:background={`var(--sv-${chip})`}></div>
              <span class="chip-label">{chip}</span>
              <span class="chip-hex">{hex[chip]}</span>
            </div>
          {/each}
        </div>
        <div class="chip-row">
          {#each neutralChips as chip (chip)}
            <div class="chip">
              <div class="swatch" style:background={`var(--sv-${chip})`}></div>
              <span class="chip-label">{chip}</span>
              <span class="chip-hex">{hex[chip]}</span>
            </div>
          {/each}
        </div>
      </Stack>
    </section>

    <section class="spec-section" id="components">
      <h2 class="section-title">[data-sv="heading"]</h2>
      <Stack gap={2}>
        <Heading level={3}>Semantic structure, visual hierarchy</Heading>
        <Text size="sm" tone="muted">
          The Heading component renders a real heading element; the type-ramp samples below stay
          presentational so they do not rewrite the document outline.
        </Text>
      </Stack>
    </section>

    <section class="spec-section" id="type">
      <h2 class="section-title">--sv-fs-* · type ramp</h2>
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

    <section class="spec-section">
      <h2 class="section-title">[data-sv="button"]</h2>
      <Stack gap={3}>
        <Stack direction="row" gap={2} wrap>
          <Button>Save changes</Button>
          <Button variant="secondary">Preview</Button>
          <Button variant="ghost">Cancel</Button>
          <Button variant="danger">Delete token</Button>
        </Stack>
        <Stack direction="row" gap={2} align="center" wrap>
          <Button size="sm" variant="secondary">Small</Button>
          <Button size="lg" variant="secondary">Large</Button>
          <Button disabled>Disabled</Button>
          <Button loading>Deploying…</Button>
        </Stack>
      </Stack>
    </section>

    <section class="spec-section">
      <h2 class="section-title">[data-sv="badge"] · [data-sv="statcard"]</h2>
      <Stack gap={4}>
        <Stack direction="row" gap={2} wrap>
          <Badge>queued</Badge>
          <Badge tone="success">passing</Badge>
          <Badge tone="error">failing</Badge>
          <Badge tone="warning">pending</Badge>
          <Badge tone="accent">deployed</Badge>
        </Stack>
        <Stack direction="row" gap={4} wrap>
          <StatCard value="128" label="Deploys" />
          <StatCard value="9" label="Open PRs" tone="accent-2" />
          <StatCard value="99.98%" label="Uptime" tone="default" />
        </Stack>
      </Stack>
    </section>

    <section class="spec-section">
      <h2 class="section-title">
        [data-sv="link"] · [data-sv="kbd"] · [data-sv="icon"] · [data-sv="avatar"]
      </h2>
      <div class="parts">
        <div class="cell">
          <Text size="sm">
            <Link href="#type">Type ramp</Link> · <Link href="https://github.com/Raudbjorn/design-system" external>Source</Link>
          </Text>
        </div>
        <div class="cell">
          <Text size="sm"><Kbd>Ctrl</Kbd> + <Kbd>K</Kbd></Text>
        </div>
        <div class="cell">
          <Stack direction="row" gap={3} align="center">
            <Icon glyph={glyphs.terminal} label="Terminal" size="lg" />
            <Icon glyph={glyphs.code} label="Code" size="lg" />
            <Icon glyph={glyphs.github} label="GitHub" size="lg" />
          </Stack>
        </div>
        <div class="cell">
          <Stack direction="row" gap={2} align="center">
            <Avatar alt="Sveinbjörn Geirsson" size="sm" />
            <Avatar alt="Sveinbjörn Geirsson" />
            <Avatar alt="Sveinbjörn Geirsson" size="lg" />
          </Stack>
        </div>
      </div>
    </section>

    <section class="spec-section">
      <h2 class="section-title">[data-sv="card"]</h2>
      <Card>
        {#snippet header()}<Text size="sm" tone="muted" mono as="span">changelog · unreleased</Text>{/snippet}
        <Text>
          A semantic font-weight ramp, line numbers on CodeBlock, this self-documenting
          specimen page, and a leaner npm tarball.
        </Text>
        {#snippet footer()}
          <Stack direction="row" gap={2}>
            <Badge tone="success">tests 51/51</Badge>
            <Badge>svelte-check clean</Badge>
          </Stack>
        {/snippet}
      </Card>
    </section>
  </Stack>

  <footer class="page-footer">
    <span>MIT · Inter &amp; Iosevka under OFL-1.1</span>
    <Link href="https://github.com/Raudbjorn/design-system" external>Raudbjorn/design-system</Link>
  </footer>
</main>

<style>
  :global(body) {
    margin: 0;
    background: var(--sv-bg);
    color: var(--sv-text);
    font-family: var(--sv-font-sans);
  }

  main {
    max-width: 44rem;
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

  /* One orchestrated page-load reveal: hero, then sections stagger in. */
  @keyframes sv-rise {
    from { opacity: 0; transform: translateY(0.75rem); }
    to { opacity: 1; transform: none; }
  }
  .hero,
  .spec-section {
    animation: sv-rise 0.5s cubic-bezier(0.2, 0.7, 0.2, 1) both;
  }
  .spec-section:nth-of-type(1) { animation-delay: 0.06s; }
  .spec-section:nth-of-type(2) { animation-delay: 0.12s; }
  .spec-section:nth-of-type(3) { animation-delay: 0.18s; }
  .spec-section:nth-of-type(4) { animation-delay: 0.24s; }
  .spec-section:nth-of-type(5) { animation-delay: 0.30s; }
  .spec-section:nth-of-type(6) { animation-delay: 0.36s; }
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
  .theme-picker code {
    font-family: var(--sv-font-mono);
    font-size: 0.9em;
    color: var(--sv-text-strong);
  }
  .meta { margin: var(--sv-space-3) 0 0; }

  .spec-section {
    border-top: 1px solid var(--sv-border);
    padding-top: var(--sv-space-6);
    /* Anchored sections land below the sticky NavBar, not under it. */
    scroll-margin-top: calc(var(--sv-space-12) + var(--sv-space-4));
  }
  /* Mono chrome has two roles: section titles (the component selectors) and
     labels (token names, values, metadata). Neither drops below --sv-fs-sm, and
     tracking opens the narrow Iosevka letterforms on dark grounds. */
  .section-title {
    margin: 0 0 var(--sv-space-4);
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-base);
    font-weight: var(--sv-font-weight-normal);
    line-height: var(--sv-lh-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text);
    text-wrap: balance;
  }
  .meta,
  .theme-picker legend,
  .chip-label,
  .chip-hex,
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
    gap: var(--sv-space-3);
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

  .parts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr));
    gap: var(--sv-space-6) var(--sv-space-4);
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--sv-space-3);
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
    .spec-section { animation: none; }
    .caret { animation: none; }
  }
</style>
