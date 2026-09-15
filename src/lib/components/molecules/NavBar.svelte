<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    brand?: Snippet;
    children: Snippet;
    /** Accessible name of the nav landmark — override for vernacular. */
    navLabel?: string;
    /** Accessible name of the collapsed-menu toggle. */
    menuLabel?: string;
  }

  let { brand, children, navLabel = 'Primary', menuLabel = 'Menu' }: Props = $props();
  let open = $state(false);
  const linksId = $props.id();
  let navEl = $state<HTMLElement | null>(null);
  let toggleEl = $state<HTMLButtonElement | null>(null);
  let linksEl = $state<HTMLElement | null>(null);

  // Escape and link activation are handled on the bar itself. As in Tooltip, a
  // handled Escape stops here so an enclosing overlay does not close on the same key.
  $effect(() => {
    const nav = navEl;
    if (!nav) return;
    function onKeydown(event: KeyboardEvent) {
      if (event.key !== 'Escape' || !open || event.defaultPrevented) return;
      open = false;
      event.stopPropagation();
      // The panel is about to hide; keep focus from dropping to <body>.
      if (linksEl?.contains(document.activeElement)) toggleEl?.focus();
    }
    // A followed link has done the panel's job; other controls keep it open.
    function onClick(event: MouseEvent) {
      if (event.target instanceof Element && event.target.closest('a[href]')) open = false;
    }
    nav.addEventListener('keydown', onKeydown);
    nav.addEventListener('click', onClick);
    return () => {
      nav.removeEventListener('keydown', onKeydown);
      nav.removeEventListener('click', onClick);
    };
  });

  // A press outside the bar closes the panel; the listener exists only while it is open.
  $effect(() => {
    const nav = navEl;
    if (!open || !nav) return;
    const onPointerdown = (event: Event) => {
      if (event.target instanceof Node && !nav.contains(event.target)) open = false;
    };
    document.addEventListener('pointerdown', onPointerdown);
    return () => document.removeEventListener('pointerdown', onPointerdown);
  });

  // Past --sv-bp-md (768px) the links show inline; drop a stale open state so
  // narrowing the viewport again does not reopen the panel.
  $effect(() => {
    if (typeof window.matchMedia !== 'function') return;
    const wide = window.matchMedia('(min-width: 768px)');
    function onChange(event: { matches: boolean }) {
      if (event.matches) open = false;
    }
    wide.addEventListener('change', onChange);
    return () => wide.removeEventListener('change', onChange);
  });
</script>

<nav bind:this={navEl} aria-label={navLabel} data-sv="navbar">
  <div class="brand">{#if brand}{@render brand()}{/if}</div>
  <button
    bind:this={toggleEl}
    type="button"
    class="toggle"
    aria-label={menuLabel}
    aria-expanded={open}
    aria-controls={linksId}
    onclick={() => (open = !open)}
  >≡</button>
  <div bind:this={linksEl} id={linksId} class="links" data-open={open}>
    {@render children()}
  </div>
</nav>

<style>
  [data-sv='navbar'] {
    display: flex;
    align-items: center;
    gap: var(--sv-space-4);
    padding: var(--sv-space-3) var(--sv-space-4);
    background: var(--sv-surface-1);
    border-bottom: 1px solid var(--sv-border);
    position: sticky;
    top: 0;
    z-index: var(--sv-z-sticky);
  }
  .brand { font-family: var(--sv-font-sans); font-weight: var(--sv-font-weight-bold); color: var(--sv-text-strong); }
  .links { display: flex; gap: var(--sv-space-4); margin-inline-start: auto; }
  .toggle {
    display: none;
    position: relative;
    min-inline-size: 1.5rem;
    min-block-size: 1.5rem;
    margin-inline-start: auto;
    background: transparent;
    border: 1px solid var(--sv-border);
    border-radius: var(--sv-radius-sm);
    color: var(--sv-text);
    font-size: var(--sv-fs-lg);
    line-height: 1;
    padding: 0 0.4em;
    cursor: pointer;
  }
  /* The 24px box meets WCAG 2.5.8; the hit area spreads over the bar's block
     padding to at least 44px on both axes without growing the hairline toggle. */
  .toggle::before {
    content: '';
    position: absolute;
    inset: calc(-1 * var(--sv-space-3));
  }
  .toggle:focus-visible { outline: 2px solid var(--sv-accent); outline-offset: 2px; }
  /* Below --sv-bp-md (768px): collapse links behind the toggle. */
  @media (max-width: 767px) {
    .toggle { display: inline-grid; place-items: center; }
    .links {
      display: none;
      position: absolute;
      inset-inline: 0;
      top: 100%;
      flex-direction: column;
      background: var(--sv-surface-1);
      border-bottom: 1px solid var(--sv-border);
      padding: var(--sv-space-3) var(--sv-space-4);
      z-index: var(--sv-z-dropdown);
    }
    .links[data-open='true'] { display: flex; }
  }
</style>
