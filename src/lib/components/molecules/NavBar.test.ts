import { afterEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import { createRawSnippet, flushSync } from 'svelte';
import NavBar from './NavBar.svelte';

const snip = (t: string) =>
  createRawSnippet(() => ({ render: () => `<a href="/">${t}</a>` }));

describe('NavBar', () => {
  it('exposes a primary navigation landmark', () => {
    render(NavBar, { children: snip('Home') });
    expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  });
  it('toggle button flips aria-expanded', async () => {
    render(NavBar, { children: snip('Home') });
    const toggle = screen.getByRole('button', { name: /menu/i });
    expect(toggle).toHaveAttribute('aria-expanded', 'false');
    toggle.click();
    await Promise.resolve();
    expect(toggle).toHaveAttribute('aria-expanded', 'true');
  });
  it('gives each instance a unique aria-controls id', () => {
    render(NavBar, { children: snip('Home') });
    render(NavBar, { children: snip('About') });
    const toggles = screen.getAllByRole('button', { name: /menu/i });
    expect(toggles).toHaveLength(2);
    const [a, b] = toggles;
    const idA = a?.getAttribute('aria-controls');
    const idB = b?.getAttribute('aria-controls');
    expect(idA).toBeTruthy();
    expect(idB).toBeTruthy();
    expect(idA).not.toBe(idB);
    expect(document.getElementById(idA as string)).not.toBeNull();
    expect(document.getElementById(idB as string)).not.toBeNull();
  });

  describe('closing the collapsed panel', () => {
    const menu = () =>
      createRawSnippet(() => ({
        render: () => '<span><a href="#home">Home</a><button type="button">Theme</button></span>'
      }));
    const escape = () =>
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
    const openMenu = () => {
      const toggle = screen.getByRole('button', { name: /menu/i });
      toggle.click();
      flushSync();
      return toggle;
    };

    afterEach(() => {
      vi.restoreAllMocks();
      vi.unstubAllGlobals();
    });

    it('closes on Escape from a link in the panel and returns focus to the toggle', () => {
      render(NavBar, { children: menu() });
      const toggle = openMenu();
      const link = screen.getByRole('link', { name: 'Home' });
      link.focus();
      link.dispatchEvent(escape());
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
      expect(toggle).toHaveFocus();
    });

    it('stops a handled Escape from reaching outer layers and ignores Escape while closed', () => {
      const outer = vi.fn();
      document.addEventListener('keydown', outer);
      try {
        render(NavBar, { children: menu() });
        const toggle = screen.getByRole('button', { name: /menu/i });
        toggle.dispatchEvent(escape());
        expect(outer).toHaveBeenCalledTimes(1);

        toggle.click();
        flushSync();
        toggle.dispatchEvent(escape());
        flushSync();
        expect(toggle).toHaveAttribute('aria-expanded', 'false');
        expect(outer).toHaveBeenCalledTimes(1);
      } finally {
        document.removeEventListener('keydown', outer);
      }
    });

    it('stays open when an inner handler already consumed the Escape', () => {
      render(NavBar, { children: menu() });
      const toggle = openMenu();
      const link = screen.getByRole('link', { name: 'Home' });
      link.addEventListener('keydown', (event) => event.preventDefault());
      link.dispatchEvent(escape());
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
    });

    it('closes on a pointerdown outside the bar but not inside it', () => {
      render(NavBar, { children: menu() });
      const toggle = openMenu();
      screen
        .getByRole('button', { name: 'Theme' })
        .dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      document.body.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
    });

    it('closes when a link is activated but stays open for other controls', () => {
      render(NavBar, { children: menu() });
      const toggle = openMenu();
      screen.getByRole('button', { name: 'Theme' }).click();
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      screen.getByRole('link', { name: 'Home' }).click();
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
    });

    it('keeps one outside listener through rapid toggles and removes it on unmount', () => {
      const add = vi.spyOn(document, 'addEventListener');
      const remove = vi.spyOn(document, 'removeEventListener');
      const active = () =>
        add.mock.calls.filter(([type]) => type === 'pointerdown').length -
        remove.mock.calls.filter(([type]) => type === 'pointerdown').length;
      const { unmount } = render(NavBar, { children: menu() });
      const toggle = screen.getByRole('button', { name: /menu/i });
      for (let i = 0; i < 5; i++) {
        toggle.click();
        flushSync();
      }
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      expect(active()).toBe(1);
      unmount();
      expect(active()).toBe(0);
    });

    it('closes when the viewport widens past the collapse breakpoint', () => {
      const captured: { onChange?: (event: { matches: boolean }) => void } = {};
      const query = {
        matches: false,
        addEventListener: vi.fn((_type: string, listener: (event: { matches: boolean }) => void) => {
          captured.onChange = listener;
        }),
        removeEventListener: vi.fn()
      };
      const matchMedia = vi.fn(() => query);
      vi.stubGlobal('matchMedia', matchMedia);
      const { unmount } = render(NavBar, { children: menu() });
      const toggle = openMenu();
      expect(matchMedia).toHaveBeenCalledWith('(min-width: 768px)');
      captured.onChange?.({ matches: true });
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
      unmount();
      expect(query.removeEventListener).toHaveBeenCalledWith('change', captured.onChange);
    });

    it('opens and closes without matchMedia', () => {
      vi.stubGlobal('matchMedia', undefined);
      render(NavBar, { children: menu() });
      const toggle = openMenu();
      expect(toggle).toHaveAttribute('aria-expanded', 'true');
      document.body.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
      flushSync();
      expect(toggle).toHaveAttribute('aria-expanded', 'false');
    });
  });
});
