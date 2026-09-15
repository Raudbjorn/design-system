<script lang="ts">
  import { Badge, Button, CodeBlock, Input, Radio, Stack, StatCard, Table, Text, contrastRatio } from '../lib/index';
  import { applyWorldTheme, parseWorldTheme } from '../lib/theme/index';
  import grimdark from '../lib/theme/fixtures/grimdark.json';
  import vermis from '../lib/theme/fixtures/vermis.json';
  import hostile from './hostile-sample.json';

  // Real packages from the theme fixtures, plus one synthetic package built to
  // fail. Each goes through the same parse, gate, and scoped apply a consumer uses.
  const packages = [
    { id: 'grimdark', label: 'grimdark-hive', note: 'A palette extracted from uploaded fiction by the BONES extractor.', source: grimdark as unknown },
    { id: 'vermis', label: 'vermis', note: 'The core tokens retuned for the Vermis pattern language.', source: vermis as unknown },
    { id: 'hostile', label: 'hostile sample', note: 'Synthetic, written for this page: unreadable text and accent, a url() where a color belongs, and an unknown token.', source: hostile as unknown }
  ];

  // Issue counts per package, so the reverted case is visible before any click.
  const issueCounts: Record<string, number> = Object.fromEntries(
    packages.map((pkg) => {
      const result = parseWorldTheme(pkg.source);
      return [pkg.id, result.ok ? result.value.issues.length : result.error.length];
    })
  );

  let selected = $state('grimdark');
  const current = $derived(packages.find((pkg) => pkg.id === selected) ?? packages[0]!);
  const parsed = $derived(parseWorldTheme(current.source));
  const issues = $derived(parsed.ok ? parsed.value.issues : parsed.error);
  const survivors = $derived(parsed.ok ? [...parsed.value.tokens.keys()] : []);
  const issueRows = $derived(
    issues.map((issue, index) => ({
      key: `${index}-${issue.code}`,
      severity: issue.severity,
      code: issue.code,
      token: issue.token ?? '',
      message: issue.message
    }))
  );
  const issueColumns = [
    { key: 'severity', header: 'Severity', width: '6.5rem' },
    { key: 'code', header: 'Code', mono: true },
    { key: 'message', header: 'Message' }
  ];
  const severityTone = (value: unknown) =>
    value === 'error' ? 'error' : value === 'warning' ? 'warning' : 'accent';

  const RECEIPTS = [
    { token: 'text', floor: 4.5 },
    { token: 'accent', floor: 3 },
    { token: 'accent-2', floor: 3 }
  ] as const;
  const HEX = /^#[0-9a-f]{6}$/i;

  let pane = $state<HTMLElement | null>(null);
  let receipts = $state<Array<{ token: string; floor: number; ratio: number | null }>>([]);
  let applyMessages = $state<string[]>([]);

  // Apply the parsed theme to the pane only: a scoped theme never touches the page
  // theme or the boot cache. Receipts are read back from the pane afterwards.
  $effect(() => {
    const scope = pane;
    const result = parsed;
    if (!scope) return;
    let remove: (() => void) | undefined;
    applyMessages = [];
    if (result.ok) {
      const applied = applyWorldTheme(result.value, { scope });
      if (applied.ok) remove = () => applied.value.remove();
      else applyMessages = [applied.error].flat().map((issue) => issue.message);
    }
    const styles = getComputedStyle(scope);
    const read = (token: string) => styles.getPropertyValue(`--sv-${token}`).trim();
    const bg = read('bg');
    receipts = RECEIPTS.map(({ token, floor }) => {
      const value = read(token);
      return { token, floor, ratio: HEX.test(value) && HEX.test(bg) ? contrastRatio(value, bg) : null };
    });
    return () => remove?.();
  });

  const usage = `const parsed = parseWorldTheme(untrustedJson); // validates, gates, reports
if (parsed.ok) applyWorldTheme(parsed.value, { scope: pane }); // scoped, reversible`;
  const usageHtml = `<span class="tok-keyword">const</span> <span class="tok-var">parsed</span> = <span class="tok-func">parseWorldTheme</span>(<span class="tok-var">untrustedJson</span>); <span class="tok-comment">// validates, gates, reports</span>
<span class="tok-keyword">if</span> (<span class="tok-var">parsed</span>.<span class="tok-var">ok</span>) <span class="tok-func">applyWorldTheme</span>(<span class="tok-var">parsed</span>.<span class="tok-var">value</span>, { <span class="tok-var">scope</span>: <span class="tok-var">pane</span> }); <span class="tok-comment">// scoped, reversible</span>`;
</script>

<Stack gap={4}>
  <Text>
    World themes arrive as untrusted JSON. The engine validates every value, reverts any override
    that would break WCAG AA contrast, and applies what survives to a scoped pane, so the page
    around it keeps its own theme.
  </Text>

  <fieldset class="packages">
    <legend>Package</legend>
    <Stack direction="row" gap={4} wrap>
      {#each packages as pkg (pkg.id)}
        <Radio name="world-package" value={pkg.id} bind:group={selected}>
          {pkg.label}
          <span class="count">· {issueCounts[pkg.id]} {issueCounts[pkg.id] === 1 ? 'issue' : 'issues'}</span>
        </Radio>
      {/each}
    </Stack>
  </fieldset>
  <Text size="sm" tone="muted">{current.note}</Text>

  <div class="pane" bind:this={pane}>
    <Stack gap={4}>
      <Stack direction="row" gap={2} wrap>
        <Badge tone="accent">{current.label}</Badge>
        <Badge>{survivors.length} {survivors.length === 1 ? 'override' : 'overrides'} applied</Badge>
      </Stack>
      <Text>Everything in this frame renders under the selected package.</Text>
      <Stack direction="row" gap={2} wrap>
        <Button>Inscribe</Button>
        <Button variant="secondary">Preview</Button>
        <Button variant="ghost">Dismiss</Button>
      </Stack>
      <div class="pane-row">
        <Input label="Package" value={current.label} hint="Rendered with the package's tokens" />
        <StatCard value={String(survivors.length)} label="Surviving overrides" tone="accent" />
      </div>
      <p class="receipts" aria-label="Measured contrast in this frame">
        {#each receipts as receipt (receipt.token)}
          <span class="receipt">
            {receipt.token}
            {receipt.ratio === null ? 'n/a' : `${receipt.ratio.toFixed(2)}:1`}
            <span class="floor">floor {receipt.floor}:1</span>
          </span>
        {/each}
      </p>
    </Stack>
  </div>

  <Stack gap={2}>
    <h3 class="report-title">
      Engine report · {issues.length} {issues.length === 1 ? 'issue' : 'issues'}
    </h3>
    {#if applyMessages.length > 0}
      {#each applyMessages as message (message)}
        <Text size="sm" tone="muted">{message}</Text>
      {/each}
    {/if}
    {#if issueRows.length === 0}
      <Text size="sm" tone="muted">No issues: every override passed validation and the contrast gate.</Text>
    {:else}
      <Table columns={issueColumns} rows={issueRows} rowKey="key">
        {#snippet cell({ column, value })}
          {#if column.key === 'severity'}
            <Badge tone={severityTone(value)}>{String(value)}</Badge>
          {:else}
            {String(value)}
          {/if}
        {/snippet}
      </Table>
    {/if}
  </Stack>

  <CodeBlock code={usage} html={usageHtml} filename="world.ts" />
</Stack>

<style>
  .packages {
    margin: 0;
    padding: 0;
    border: 0;
    min-inline-size: 0;
  }
  .packages legend,
  .report-title,
  .receipts {
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    line-height: var(--sv-lh-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
  }
  .packages legend {
    padding: 0;
    margin-block-end: var(--sv-space-2);
  }
  .report-title { margin: 0; font-weight: var(--sv-font-weight-normal); }
  .count {
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
  }

  /* The frame takes its colors from the scoped world theme, not the page. */
  .pane {
    padding: var(--sv-space-6);
    background: var(--sv-bg);
    color: var(--sv-text);
    border: 1px solid var(--sv-border);
    border-radius: var(--sv-radius-lg);
  }
  .pane-row {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
    gap: var(--sv-space-4);
    align-items: end;
  }
  .receipts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sv-space-2) var(--sv-space-6);
    margin: 0;
    color: var(--sv-text);
  }
  .receipt { white-space: nowrap; }
  .floor { color: var(--sv-text-muted); }
</style>
