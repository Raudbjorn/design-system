<script lang="ts">
  import {
    Alert,
    Avatar,
    Badge,
    Breadcrumb,
    Button,
    Card,
    Checkbox,
    Heading,
    Icon,
    Input,
    Kbd,
    Link,
    Modal,
    Progress,
    Radio,
    Select,
    Sheet,
    Spinner,
    Stack,
    StatCard,
    Switch,
    Table,
    Tabs,
    Text,
    Timeline,
    Tooltip
  } from '../lib/index';

  interface Props {
    /** Components counted from the public barrel. */
    componentCount: number;
  }

  let { componentCount }: Props = $props();

  // Nerd Font glyphs the Iosevka subset keeps (U+F000 to U+F2FF).
  const glyphs = { terminal: '', code: '', github: '' };

  const uid = $props.id();
  const demoTabs = ['Overview', 'Tokens', 'Usage'].map((label) => {
    const id = label.toLowerCase();
    return { id, label, tabId: `${uid}-tab-${id}`, panelId: `${uid}-panel-${id}` };
  });
  const demoPanels: Record<string, string> = {
    overview: 'One panel shows at a time.',
    tokens: 'The active tab takes Bright Ink and a 2px teal underline.',
    usage: 'Tabs renders the tab list; the page renders each tabpanel.'
  };
  let demoTab = $state('overview');

  let gateContrast = $state(true);
  let density = $state('comfortable');
  let showGutter = $state(false);
  let modalOpen = $state(false);
  let sheetOpen = $state(false);

  const baseThemes = [
    { value: 'dark', label: 'Dark' },
    { value: 'light', label: 'Light' }
  ];

  // Sample data: every cell that uses it says so in its caption.
  const serviceColumns = [
    { key: 'service', header: 'Service', mono: true },
    { key: 'status', header: 'Status' },
    { key: 'p95', header: 'p95', align: 'right' as const, mono: true }
  ];
  const serviceRows = [
    { id: 'registry', service: 'registry', status: 'passing', p95: '84 ms' },
    { id: 'indexer', service: 'indexer', status: 'pending', p95: '212 ms' },
    { id: 'renderer', service: 'renderer', status: 'failing', p95: '1.9 s' }
  ];
  const statusTone = (value: unknown) =>
    value === 'passing' ? 'success' : value === 'failing' ? 'error' : 'warning';

  const releaseSteps = [
    { title: 'step 1', content: 'Tokens regenerated', color: 'success' },
    { title: 'step 2', content: 'Contrast gate passed', color: 'accent' },
    { title: 'step 3', content: 'Publishing preview', loading: true }
  ];

  const crumbs = [
    { label: 'Home', href: '#' },
    { label: 'Docs', href: '#components' },
    { label: 'Navigation' }
  ];
</script>

<div class="inventory">
  <section class="group" aria-labelledby="group-actions">
    <h3 class="group-title" id="group-actions">Actions and text</h3>
    <div class="cells">
      <figure class="cell wide">
        <Stack gap={3}>
          <Stack direction="row" gap={2} wrap>
            <Button>Save changes</Button>
            <Button variant="secondary">Preview</Button>
            <Button variant="ghost">Cancel</Button>
            <Button variant="danger">Delete token</Button>
          </Stack>
          <Stack direction="row" gap={2} align="center" wrap>
            <Button size="sm" variant="ghost">Small</Button>
            <Button size="lg" variant="ghost">Large</Button>
            <Button disabled>Disabled</Button>
            <Button loading>Deploying…</Button>
          </Stack>
        </Stack>
        <figcaption><code>&lt;Button variant size disabled loading&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack gap={1}>
          <Heading level={4}>Semantic structure</Heading>
          <Text size="sm" tone="muted">Heading renders a real heading element; Text sets the prose.</Text>
        </Stack>
        <figcaption><code>&lt;Heading level&gt; &lt;Text size tone&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Text size="sm">
          <Link href="#type">Type ramp</Link> · <Link href="https://github.com/Raudbjorn/design-system" external>Source</Link>
        </Text>
        <figcaption><code>&lt;Link href external&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Text size="sm"><Kbd>T</Kbd> cycles the theme · <Kbd>Esc</Kbd> closes an overlay</Text>
        <figcaption><code>&lt;Kbd&gt;</code> · both keys are bound on this page</figcaption>
      </figure>
      <figure class="cell">
        <Stack direction="row" gap={3} align="center">
          <Icon glyph={glyphs.terminal} label="Terminal" size="lg" />
          <Icon glyph={glyphs.code} label="Code" size="lg" />
          <Icon glyph={glyphs.github} label="GitHub" size="lg" />
        </Stack>
        <figcaption><code>&lt;Icon glyph label size&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack direction="row" gap={2} align="center">
          <Avatar alt="Ari Jónsson" size="sm" />
          <Avatar alt="Katla Björk" />
          <Avatar alt="Sveinbjörn Geirsson" size="lg" />
        </Stack>
        <figcaption><code>&lt;Avatar alt size&gt;</code> · initials fallback, sample names</figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-forms">
    <h3 class="group-title" id="group-forms">Forms</h3>
    <div class="cells">
      <figure class="cell">
        <Stack gap={3}>
          <Input label="Token name" value="--sv-accent" mono hint="Lowercase, prefixed with --sv-" />
          <Input label="Package name" value="Grimdark Hive" error="Use lowercase words joined by hyphens" />
        </Stack>
        <figcaption><code>&lt;Input label hint mono error&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Select label="Base theme" options={baseThemes} value="dark" />
        <figcaption><code>&lt;Select label options&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack gap={2}>
          <Checkbox bind:checked={gateContrast}>Gate contrast</Checkbox>
          <Checkbox disabled>Cache world CSS</Checkbox>
        </Stack>
        <figcaption><code>&lt;Checkbox checked disabled&gt;</code> · disabled takes the coral tint</figcaption>
      </figure>
      <figure class="cell">
        <Stack gap={2}>
          <Radio name="inventory-density" value="comfortable" bind:group={density}>Comfortable</Radio>
          <Radio name="inventory-density" value="compact" bind:group={density}>Compact</Radio>
          <Radio name="inventory-density" value="spacious" disabled>Spacious</Radio>
        </Stack>
        <figcaption><code>&lt;Radio name group disabled&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Switch bind:checked={showGutter}>Show line numbers</Switch>
        <figcaption><code>&lt;Switch checked&gt;</code> · demo state only</figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-feedback">
    <h3 class="group-title" id="group-feedback">Feedback</h3>
    <div class="cells">
      <figure class="cell wide">
        <Alert tone="warning" title="Override reverted">
          An override below its contrast floor falls back to the built-in value.
        </Alert>
        <figcaption><code>&lt;Alert tone title&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack direction="row" gap={2} wrap>
          <Badge>queued</Badge>
          <Badge tone="success">passing</Badge>
          <Badge tone="error">failing</Badge>
          <Badge tone="warning">pending</Badge>
          <Badge tone="accent">deployed</Badge>
        </Stack>
        <figcaption><code>&lt;Badge tone&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <div>
          <Tooltip content="Opens on hover and keyboard focus">
            <Button variant="ghost" size="sm">Hover or focus</Button>
          </Tooltip>
        </div>
        <figcaption><code>&lt;Tooltip content placement&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack direction="row" gap={4} align="center">
          <Spinner size="sm" />
          <Spinner />
          <Spinner size="lg" label="Loading preview" />
        </Stack>
        <figcaption><code>&lt;Spinner size label&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Stack gap={3}>
          <Progress value={64} label="Subsetting fonts" />
          <Progress indeterminate tone="accent-2" aria-label="Building the package" />
        </Stack>
        <figcaption><code>&lt;Progress value label indeterminate&gt;</code> · demo values</figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-data">
    <h3 class="group-title" id="group-data">Data</h3>
    <div class="cells">
      <figure class="cell wide-below-lg">
        <Stack direction="row" gap={4} wrap>
          <StatCard value={String(componentCount)} label="Components" tone="accent" />
          <StatCard value="128" label="Deploys" />
          <StatCard value="9" label="Open PRs" tone="accent-2" />
        </Stack>
        <figcaption>
          <code>&lt;StatCard value label tone&gt;</code> · deploys and open PRs are sample data; the
          component count is live
        </figcaption>
      </figure>
      <figure class="cell wide-below-lg span-2-lg">
        <Table columns={serviceColumns} rows={serviceRows} rowKey="id">
          {#snippet cell({ column, value })}
            {#if column.key === 'status'}
              <Badge tone={statusTone(value)}>{String(value)}</Badge>
            {:else}
              {String(value)}
            {/if}
          {/snippet}
        </Table>
        <figcaption><code>&lt;Table columns rows cell&gt;</code> · sample data</figcaption>
      </figure>
      <figure class="cell">
        <Timeline items={releaseSteps} mode="end" />
        <figcaption><code>&lt;Timeline items mode variant&gt;</code> · sample data</figcaption>
      </figure>
      <figure class="cell">
        <Text size="sm">
          CodeBlock carries this page: the token file, the world-theme usage, the generated
          targets, and the install line.
        </Text>
        <figcaption><code>&lt;CodeBlock code html filename showLineNumbers&gt;</code></figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-navigation">
    <h3 class="group-title" id="group-navigation">Navigation</h3>
    <div class="cells">
      <figure class="cell">
        <Text size="sm">The bar at the top of this page. Below 768px its links collapse behind a toggle.</Text>
        <figcaption><code>&lt;NavBar brand&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <div>
          <Tabs tabs={demoTabs} bind:value={demoTab} aria-label="Tabs demo" />
          {#each demoTabs as tab (tab.id)}
            <div class="tab-panel" role="tabpanel" id={tab.panelId} aria-labelledby={tab.tabId} hidden={demoTab !== tab.id}>
              <Text size="sm">{demoPanels[tab.id]}</Text>
            </div>
          {/each}
        </div>
        <figcaption><code>&lt;Tabs tabs value&gt;</code> · the page renders each tabpanel</figcaption>
      </figure>
      <figure class="cell">
        <Breadcrumb items={crumbs} />
        <figcaption><code>&lt;Breadcrumb items&gt;</code></figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-overlays">
    <h3 class="group-title" id="group-overlays">Overlays</h3>
    <div class="cells">
      <figure class="cell">
        <div>
          <Button variant="danger" onclick={() => (modalOpen = true)}>Delete world theme</Button>
        </div>
        <figcaption><code>&lt;Modal title open footer&gt;</code> · a demo; nothing is deleted</figcaption>
      </figure>
      <figure class="cell">
        <div>
          <Button variant="ghost" onclick={() => (sheetOpen = true)}>Open theme details</Button>
        </div>
        <figcaption><code>&lt;Sheet title placement open&gt;</code></figcaption>
      </figure>
    </div>
  </section>

  <section class="group" aria-labelledby="group-layout">
    <h3 class="group-title" id="group-layout">Layout</h3>
    <div class="cells">
      <figure class="cell">
        <Text size="sm">Every row and column on this page is a Stack.</Text>
        <figcaption><code>&lt;Stack direction gap align wrap&gt;</code></figcaption>
      </figure>
      <figure class="cell">
        <Card>
          {#snippet header()}<Text size="sm" tone="muted" mono as="span">card · header band</Text>{/snippet}
          <Text size="sm">Panel Gray with optional header and footer bands.</Text>
          {#snippet footer()}<Button size="sm" variant="ghost">Footer action</Button>{/snippet}
        </Card>
        <figcaption><code>&lt;Card header footer&gt;</code></figcaption>
      </figure>
    </div>
  </section>
</div>

<Modal title="Delete world theme?" bind:open={modalOpen}>
  <Text size="sm">This is a demo dialog. Closing it changes nothing on the page.</Text>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (modalOpen = false)}>Cancel</Button>
    <Button variant="danger" onclick={() => (modalOpen = false)}>Delete</Button>
  {/snippet}
</Modal>

<Sheet title="Theme details" bind:open={sheetOpen}>
  <Text size="sm">
    Sheets hold secondary detail beside the page. Escape or the scrim closes this one.
  </Text>
</Sheet>

<style>
  .group + .group { margin-top: var(--sv-space-12); }
  .group-title {
    margin: 0 0 var(--sv-space-4);
    font-family: var(--sv-font-sans);
    font-size: var(--sv-fs-base);
    font-weight: var(--sv-font-weight-semibold);
    line-height: var(--sv-lh-normal);
    color: var(--sv-text-strong);
  }
  .cells {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 18rem), 1fr));
    gap: var(--sv-space-6);
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--sv-space-3);
    margin: 0;
    min-inline-size: 0;
  }
  .cell.wide,
  .cell.wide-below-lg { grid-column: 1 / -1; }
  /* --sv-bp-lg: the 72rem frame holds exactly three 18rem tracks from here up, so a
     two-track cell never forces an extra column. */
  @media (min-width: 1024px) {
    .cell.wide-below-lg { grid-column: auto; }
    .cell.span-2-lg { grid-column: span 2; }
  }
  .tab-panel { padding-block-start: var(--sv-space-3); }
  /* Captions name the component and the props the demo exercises. */
  figcaption {
    font-family: var(--sv-font-mono);
    font-size: var(--sv-fs-sm);
    line-height: var(--sv-lh-normal);
    letter-spacing: 0.03em;
    color: var(--sv-text-muted);
  }
  figcaption code {
    font: inherit;
    color: var(--sv-text);
  }
</style>
