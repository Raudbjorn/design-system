// Drift guard: the committed generated outputs must equal what the emitters
// produce from the current DTCG sources — `pnpm run tokens` was run and its
// output committed, or this fails. Also the QSS structural contract.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { prepareBuild, TOKENS_DIR } from './emitters/prepare.mjs';
import { emitColorsCss, emitScaleCss } from './emitters/emit-css.mjs';
import { emitPaletteTs } from './emitters/emit-palette-ts.mjs';
import { emitResolvedJson } from './emitters/emit-json.mjs';
import { emitQss } from './emitters/emit-qss.mjs';
import { emitTuiRust, TUI_PALETTE_FIELDS } from './emitters/emit-tui-rust.mjs';
import { emitPantryToml } from './emitters/emit-pantry-toml.mjs';

const prepared = prepareBuild();
if (!prepared.ok) throw new Error(prepared.error.join('\n'));
const { base, themes } = prepared.value;

const read = (...segments) => readFileSync(join(TOKENS_DIR, ...segments), 'utf8');
const readCrate = (...segments) => readFileSync(join(TOKENS_DIR, '../../..', 'crates/raudbjorn-tui', ...segments), 'utf8');
const generatedRust = () => readCrate('src', 'theme', 'generated.rs');
const pantryToml = () => readCrate('pantry.toml');
const defaultTheme = () => themes.find((theme) => theme.isDefault === true) ?? themes[0];
const rustConstName = (name) => String(name)
  .toLowerCase()
  .replace(/[^a-z0-9]+/g, '_')
  .replace(/^_+|_+$/g, '')
  .replace(/^(?=\d)/, '_')
  .toUpperCase();
const snakeCase = (key) => key.replaceAll('-', '_');
const hexLiterals = (text) => [...text.matchAll(/#[0-9a-fA-F]{6}\b/g)].map(([value]) => value);

describe('committed outputs match the emitters (run `pnpm run tokens` after token edits)', () => {
  it('scale.css', () => {
    expect(read('scale.css')).toBe(emitScaleCss(base));
  });

  it('colors.css', () => {
    expect(read('colors.css')).toBe(emitColorsCss(themes));
  });

  it('palette.ts', () => {
    expect(read('palette.ts')).toBe(emitPaletteTs(themes));
  });

  it('theme/generated.rs', () => {
    expect(generatedRust()).toBe(emitTuiRust(themes));
  });

  it('pantry.toml', () => {
    expect(pantryToml()).toBe(emitPantryToml(themes));
  });

  for (const theme of themes) {
    it(`resolved/${theme.name}.tokens.json`, () => {
      expect(read('resolved', `${theme.name}.tokens.json`)).toBe(emitResolvedJson(theme));
    });
    it(`qss/${theme.name}.qss`, () => {
      expect(read('..', 'qss', `${theme.name}.qss`)).toBe(emitQss(theme));
    });
  }
});

describe('QSS contract', () => {
  const REQUIRED_SELECTORS = [
    'QPushButton',
    'QPushButton[class="primary"]',
    'QPushButton[class="danger"]',
    'QPushButton[class="ghost"]',
    'QLineEdit',
    'QComboBox QAbstractItemView',
    'QMenu',
    'QMenuBar',
    'QToolTip',
    'QScrollBar',
    'QTabBar::tab',
    'QCheckBox',
    'QRadioButton',
    'QGroupBox',
    'QStatusBar',
    'QToolBar',
    'QToolButton',
    'QProgressBar',
    'QSlider',
    'QTableView',
    'QHeaderView::section'
  ];
  const REQUIRED_STATES = [':hover', ':pressed', ':focus', ':disabled', ':checked'];

  for (const theme of themes) {
    const qss = emitQss(theme);

    it(`${theme.name}: no unresolved placeholders or undefineds`, () => {
      expect(qss).not.toContain('${');
      expect(qss).not.toContain('var(');
      expect(qss).not.toContain('undefined');
      expect(qss).not.toContain('NaN');
    });

    it(`${theme.name}: covers the mandated widgets and states`, () => {
      for (const selector of REQUIRED_SELECTORS) expect(qss).toContain(selector);
      for (const state of REQUIRED_STATES) expect(qss).toContain(state);
    });

    it(`${theme.name}: every color literal is a resolved or derived token`, () => {
      const allowed = new Set([
        ...Object.values(theme.paletteHex),
        ...theme.derived.map((d) => d.css),
        '#ffffff' // danger button text, hardcoded to mirror the web Button
      ]);
      for (const match of qss.matchAll(/#[0-9a-f]{6,8}\b/g)) {
        expect(allowed.has(match[0]), `unexpected color ${match[0]}`).toBe(true);
      }
    });
  }
});

describe('Terminal palette contract', () => {
  const rust = generatedRust();
  const pantry = pantryToml();
  const selected = defaultTheme();

  for (const theme of themes) {
    it(`${theme.name}: every TerminalPalette field exists once`, () => {
      const constant = rustConstName(theme.name);
      const start = rust.indexOf(`pub const ${constant}:`);
      const end = rust.indexOf('};', start);
      expect(start).toBeGreaterThanOrEqual(0);
      const block = rust.slice(start, end);
      for (const field of TUI_PALETTE_FIELDS) {
        expect((block.match(new RegExp(`\\b${snakeCase(field)}:`,'g')) ?? []).length).toBe(1);
      }
    });

    it(`${theme.name}: every Pantry color literal comes from theme.paletteHex`, () => {
      const emitted = emitPantryToml([{ ...theme, isDefault: true }]);
      const allowed = new Set(Object.values(theme.paletteHex));
      for (const literal of hexLiterals(emitted)) expect(allowed.has(literal)).toBe(true);
      if (theme === selected) expect(pantry).toBe(emitted);
    });

    it(`${theme.name}: generated files contain neither undefined nor unresolved token syntax`, () => {
      expect(rust).not.toContain('undefined');
      expect(pantry).not.toContain('undefined');
      expect(rust).not.toMatch(/\$\{[^}]+\}/);
      expect(pantry).not.toMatch(/\$\{[^}]+\}/);
    });
  }
});

describe('Terminal palette contract — synthetic third theme flows through', () => {
  it('emits a normalized Rust constant and Pantry output for an additional theme', () => {
    const paletteHex = Object.fromEntries(TUI_PALETTE_FIELDS.map((key, index) => [key, `#${String(index + 1).padStart(6, '0')}`]));
    const grim = {
      name: 'grim-dark',
      isDefault: true,
      colors: TUI_PALETTE_FIELDS.map((key) => ({ key, type: 'color', css: paletteHex[key], qt: paletteHex[key] })),
      scaleFull: [],
      scaleDiff: [],
      paletteHex,
      derived: []
    };
    expect(emitTuiRust([grim])).toContain('pub const GRIM_DARK: TerminalPalette');
    expect(emitPantryToml([grim])).toContain('[colors.bg]');
  });
});

describe('emitters generalize to N themes', () => {
  it('a synthetic third theme flows through emitColorsCss with scale overrides', () => {
    const grim = {
      name: 'grimdark',
      isDefault: false,
      prefersColorScheme: undefined,
      colors: [
        { key: 'bg', type: 'color', css: '#141210', qt: '#141210' },
        { key: 'accent', type: 'color', css: '#c9a227', qt: '#c9a227' }
      ],
      scaleFull: [],
      scaleDiff: [{ key: 'radius-lg', type: 'dimension', css: '6px', qt: '6px' }],
      paletteHex: { bg: '#141210', accent: '#c9a227' },
      derived: []
    };
    const css = emitColorsCss([...themes, grim]);
    expect(css).toContain('[data-theme="grimdark"]');
    const block = css.slice(css.indexOf('[data-theme="grimdark"]'));
    expect(block).toContain('--sv-accent: #c9a227;');
    expect(block).toContain('--sv-radius-lg: 6px;');
    // existing themes emit no scale overrides (identical to base)
    expect(themes.every((t) => t.scaleDiff.length === 0)).toBe(true);
  });
});
