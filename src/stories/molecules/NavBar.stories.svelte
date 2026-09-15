<script module lang="ts">
  import { defineMeta } from '@storybook/addon-svelte-csf';
  import { expect, waitFor } from 'storybook/test';
  import { Badge, Link, NavBar } from '../../lib/index';

  const { Story } = defineMeta({
    title: 'Molecules/NavBar',
    component: NavBar,
    argTypes: {
      brand: { table: { disable: true } },
      children: { table: { disable: true } }
    },
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'Sticky, surface-1, one hairline. Below 768px (`--sv-bp-md`) the links collapse ' +
            'behind a `≡` toggle. The panel closes on Escape, a press outside the bar, a ' +
            'followed link, or widening past the breakpoint; Collapsed panel shows it open at ' +
            'phone width.'
        }
      }
    }
  });
</script>

<Story name="Default" asChild>
  <NavBar>
    {#snippet brand()}svnbjrn{/snippet}
    <Link href="#docs">docs</Link>
    <Link href="#tokens">tokens</Link>
    <Link href="#components">components</Link>
    <Badge tone="accent">v0.0.0</Badge>
  </NavBar>
</Story>

<Story
  name="Collapsed panel"
  asChild
  parameters={{
    viewport: {
      viewports: { phone: { name: 'Phone', styles: { width: '390px', height: '480px' } } },
      defaultViewport: 'phone'
    }
  }}
  play={async ({ canvasElement }) => {
    // The toggle renders only below 768px, so a hidden toggle means the phone viewport did not apply.
    const toggle = canvasElement.querySelector<HTMLButtonElement>('button[aria-controls]');
    await expect(toggle).toBeVisible();
    toggle?.click();
    await waitFor(() => expect(toggle).toHaveAttribute('aria-expanded', 'true'));
  }}
>
  <!-- Room below the bar so the absolutely positioned panel is inside the capture. -->
  <div style="min-block-size: 16rem">
    <NavBar>
      {#snippet brand()}svnbjrn{/snippet}
      <Link href="#docs">docs</Link>
      <Link href="#tokens">tokens</Link>
      <Link href="#components">components</Link>
      <Badge tone="accent">v0.0.0</Badge>
    </NavBar>
  </div>
</Story>
