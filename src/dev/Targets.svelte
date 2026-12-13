<script lang="ts">
  import { Badge, Stack, Text, dark } from '../lib/index';
  import colorsCss from '../lib/tokens/colors.css?raw';
  import darkQss from '../lib/qss/dark.qss?raw';
  import darkQt from '../lib/qt/dark.palette.json?raw';
  import darkExtjs from '../lib/extjs/theme-sv-dark.css?raw';
  import tuiTheme from '../../crates/raudbjorn-tui/src/theme/generated.rs?raw';

  // Excerpts come from the committed generated files, bundled as text, and each is
  // checked against the dark accent in palette.ts when the page loads. Nothing is pasted.
  const accent = (dark.accent ?? '').toLowerCase();
  const rgb = /^#[0-9a-f]{6}$/.test(accent)
    ? [1, 3, 5].map((i) => parseInt(accent.slice(i, i + 2), 16)).join(', ')
    : '';

  function excerpt(source: string, marker: string, extraLines = 0) {
    const lines = source.split('\n');
    const index = lines.findIndex((line) => line.includes(marker));
    if (index < 0) return { line: 0, code: '' };
    const picked = lines.slice(index, index + 1 + extraLines);
    const indent = Math.min(...picked.filter((l) => l.trim()).map((l) => l.length - l.trimStart().length));
    return { line: index + 1, code: picked.map((l) => l.slice(indent)).join('\n') };
  }

  // Highlights the few token shapes these excerpts contain, with the same tok-*
  // classes a build-time highlighter emits for CodeBlock.
  const TOKEN =
    /(--sv-[a-z0-9-]+)|(#[0-9a-f]{6}\b)|(Color::Rgb|QPushButton\[class="primary"\])|("[a-z]+"(?=\s*:))|(\b\d+\b)|(^[ \t]*[a-z_]+(?=\s*:))/gim;
  const TOKEN_CLASSES = ['tok-var', 'tok-string', 'tok-func', 'tok-var', 'tok-number', 'tok-var'];
  const escapeHtml = (text: string) =>
    text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

  function highlight(code: string) {
    let html = '';
    let last = 0;
    for (const match of code.matchAll(TOKEN)) {
      const index = match.index ?? 0;
      const group = match.slice(1).findIndex((value) => value !== undefined);
      html += `${escapeHtml(code.slice(last, index))}<span class="${TOKEN_CLASSES[group] ?? ''}">${escapeHtml(match[0])}</span>`;
      last = index + match[0].length;
    }
    return html + escapeHtml(code.slice(last));
  }

  const targets = [
    { id: 'css', label: 'CSS', file: 'src/lib/tokens/colors.css', expected: accent, ...excerpt(colorsCss, '--sv-accent:') },
    { id: 'qss', label: 'Qt stylesheet', file: 'src/lib/qss/dark.qss', expected: accent, ...excerpt(darkQss, 'QPushButton[class="primary"]', 2) },
    { id: 'qt', label: 'Qt palette', file: 'src/lib/qt/dark.palette.json', expected: accent, ...excerpt(darkQt, '"Highlight"') },
    { id: 'extjs', label: 'ExtJS', file: 'src/lib/extjs/theme-sv-dark.css', expected: accent, ...excerpt(darkExtjs, '--sv-accent:') },
    { id: 'tui', label: 'Ratatui', file: 'crates/raudbjorn-tui/src/theme/generated.rs', expected: rgb, ...excerpt(tuiTheme, 'accent: Color::Rgb(') }
  ].map((target) => ({
    ...target,
    html: highlight(target.code),
    matches: target.expected !== '' && target.code.toLowerCase().includes(target.expected)
  }));
</script>

<Stack gap={4}>
  <Text>
    One DTCG source generates every target. Below is the dark accent as it appears in five
    committed output files, each checked against <code class="inline-code">palette.ts</code> when
    the page loads.
  </Text>
  <ul class="targets">
    {#each targets as target (target.id)}
      <li class="target">
        <div class="target-head">
          <span class="target-label">{target.label}</span>
          <span class="target-file">{target.file}:{target.line}</span>
          {#if target.matches}
            <Badge tone="success">matches palette</Badge>
          {:else}
            <Badge tone="error">drift</Badge>
          {/if}
        </div>
        <pre class="excerpt"><code>{@html target.html}</code></pre>
      </li>
    {/each}
  </ul>
  <p class="receipt">dark.accent {accent} · rgb({rgb})</p>
</Stack>

<style>
  .targets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
    gap: var(--sv-space-6);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  /* Each target spans a head row and an excerpt row of the parent grid, so heads that
     wrap differently still leave the excerpts in one row aligned. */
  .target {
    display: grid;
    grid-row: span 2;
    grid-template-rows: subgrid;
    row-gap: var(--sv-space-2);
    min-inline-size: 0;
  }
  .target-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--sv-space-1) var(--sv-space-3);
  }
  .target-label {
    font-family: var(--sv-font-sans);
    font-size: var(--sv-fs-sm);
    font-weight: var(--sv-font-weight-semibold);
    color: var(--sv-text-strong);
  }
  .target-file,
  .receipt {
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    line-height: var(--sv-lh-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
    overflow-wrap: anywhere;
  }
  .receipt { margin: 0; }
  /* Excerpts use the CodeBlock body material without its caption band. They are
     short enough to wrap rather than scroll. */
  .excerpt {
    margin: 0;
    padding: var(--sv-space-3) var(--sv-space-4);
    background: var(--sv-surface-3);
    border: 1px solid var(--sv-border);
    border-radius: var(--sv-radius-md);
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    line-height: var(--sv-lh-relaxed);
    color: var(--sv-text);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .excerpt code { font: inherit; }
  .excerpt :global(.tok-var) { color: var(--sv-syn-var); }
  .excerpt :global(.tok-string) { color: var(--sv-syn-string); }
  .excerpt :global(.tok-func) { color: var(--sv-syn-func); }
  .excerpt :global(.tok-number) { color: var(--sv-syn-number); }
  .inline-code {
    font-family: var(--sv-font-mono);
    font-size: 0.9em;
    color: var(--sv-text-strong);
  }
</style>
