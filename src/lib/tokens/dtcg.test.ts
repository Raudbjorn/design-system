import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { dark, light } from './palette';

const here = dirname(fileURLToPath(import.meta.url));
const read = (f: string) => readFileSync(join(here, f), 'utf8');

interface DtcgToken {
  $value: unknown;
  $extensions?: Record<string, unknown>;
}

const isDtcgToken = (node: unknown): node is DtcgToken =>
  typeof node === 'object' && node !== null && '$value' in node;

/** Walks the DTCG tree, collecting every leaf token (an object carrying `$value`). */
const collectLeaves = (node: unknown, out: DtcgToken[] = []): DtcgToken[] => {
  if (typeof node !== 'object' || node === null) return out;
  if (isDtcgToken(node)) {
    out.push(node);
    return out;
  }
  for (const child of Object.values(node)) collectLeaves(child, out);
  return out;
};

describe('generated token artifacts stay in sync with the source of truth', () => {
  it('colors.css declares every dark and light palette entry', () => {
    const css = read('colors.css');
    for (const [token, value] of Object.entries(dark)) {
      expect(css).toContain(`--sv-${token}: ${value};`);
    }
    for (const [token, value] of Object.entries(light)) {
      expect(css).toContain(`--sv-${token}: ${value};`);
    }
  });

  const tokens = JSON.parse(read('tokens.json'));

  it('the color group is typed "color" and mirrors the dark and light palettes', () => {
    expect(tokens.color.$type).toBe('color');
    for (const [token, value] of Object.entries(dark)) {
      expect(tokens.color.dark[token].$value).toBe(value);
    }
    for (const [token, value] of Object.entries(light)) {
      expect(tokens.color.light[token].$value).toBe(value);
    }
  });

  it('every leaf token carries its CSS custom property under $extensions["dev.svnbjrn.css"]', () => {
    const leaves = collectLeaves(tokens);
    // Sanity: the walk actually found the tree, not an empty/degenerate document.
    expect(leaves.length).toBeGreaterThan(50);
    for (const leaf of leaves) {
      const cssVar = leaf.$extensions?.['dev.svnbjrn.css'];
      expect(typeof cssVar).toBe('string');
      expect(cssVar).toMatch(/^--sv-/);
    }
  });

  it('spot-checks scale token emission across every non-color group', () => {
    expect(tokens.space['4'].$value).toBe('1rem');
    expect(tokens.font.weight.bold.$value).toBe(650);
    expect(tokens.breakpoint.md.$value).toBe('768px');
    expect(tokens.lineHeight.normal.$value).toBe(1.5);
    expect(tokens.shadow.sm.$value.color).toBe('#0000004d');
    expect(tokens.shadow.sm.$value.blur).toBe('2px');
  });
});
