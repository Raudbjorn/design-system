// Theme-as-data: accept a palette override (hand-written or machine-extracted),
// validate it, gate it for accessibility, and apply it as plain CSS custom
// properties layered over the library defaults.
//
// Two hard rules, both errors-as-values:
//  - Zero-trust values. Overrides may come from an extraction pipeline (LLM,
//    K-Means, …); only 6-digit hex colors for known token names pass. Anything
//    else is rejected before it can reach a stylesheet (CSS injection guard).
//  - Contrast by construction. Every text/background pairing the base palettes
//    guarantee (see contrastGates) is re-checked on the merged palette, and
//    filled-button text is re-checked on each fill's hover mix (see
//    hoverContrastGates); a theme that ships illegible text is not a theme,
//    it's an issue list.
import { dark, light } from '../tokens/palette.js';
import type { Palette, TokenName } from '../tokens/palette.js';
import { contrastRatio } from '../internal/contrast.js';
import { mixOklab } from '../internal/color.js';
import { SELECTOR_RE } from './css.js';

/**
 * 4.5:1 is AA for normal text. These are the foreground/background
 * combinations the components actually render.
 */
export const contrastGates: ReadonlyArray<{ fg: TokenName; bg: TokenName; min: number }> = [
  { fg: 'text', bg: 'bg', min: 4.5 },
  { fg: 'text-strong', bg: 'bg', min: 4.5 },
  { fg: 'text-muted', bg: 'bg', min: 4.5 },
  { fg: 'text-faint', bg: 'bg', min: 4.5 },
  { fg: 'text', bg: 'surface-1', min: 4.5 },
  { fg: 'text', bg: 'surface-2', min: 4.5 },
  { fg: 'text', bg: 'surface-3', min: 4.5 },
  { fg: 'text-strong', bg: 'surface-1', min: 4.5 },
  { fg: 'text-strong', bg: 'surface-2', min: 4.5 },
  { fg: 'text-strong', bg: 'surface-3', min: 4.5 },
  { fg: 'text-muted', bg: 'surface-1', min: 4.5 },
  { fg: 'text-muted', bg: 'surface-2', min: 4.5 },
  { fg: 'text-muted', bg: 'surface-3', min: 4.5 },
  { fg: 'text-faint', bg: 'surface-1', min: 4.5 },
  { fg: 'accent', bg: 'bg', min: 4.5 },
  { fg: 'accent', bg: 'surface-1', min: 4.5 },
  { fg: 'accent', bg: 'surface-2', min: 4.5 },
  { fg: 'accent-2', bg: 'bg', min: 4.5 },
  { fg: 'accent-2', bg: 'surface-1', min: 4.5 },
  { fg: 'success', bg: 'bg', min: 4.5 },
  { fg: 'success', bg: 'surface-2', min: 4.5 },
  { fg: 'error', bg: 'bg', min: 4.5 },
  { fg: 'error', bg: 'surface-2', min: 4.5 },
  { fg: 'warning', bg: 'bg', min: 4.5 },
  { fg: 'warning', bg: 'surface-2', min: 4.5 },
  { fg: 'info', bg: 'bg', min: 4.5 },
  { fg: 'info', bg: 'surface-2', min: 4.5 },
  { fg: 'syn-keyword', bg: 'surface-3', min: 4.5 },
  { fg: 'syn-string', bg: 'surface-3', min: 4.5 },
  { fg: 'syn-var', bg: 'surface-3', min: 4.5 },
  { fg: 'syn-func', bg: 'surface-3', min: 4.5 },
  { fg: 'syn-comment', bg: 'surface-3', min: 4.5 },
  { fg: 'syn-number', bg: 'surface-3', min: 4.5 }
];

/**
 * Filled Button variants render `bg`-colored text on these fills, and hover
 * mixes the fill toward `mix-target` (Button.svelte, Button.astro, and the QSS
 * emitter). The rest state is already covered by the symmetric fill/`bg` pairs
 * in contrastGates; these gates re-check the hover mix.
 */
export const hoverContrastGates: ReadonlyArray<{
  fg: TokenName;
  bg: TokenName;
  mixTarget: TokenName;
  mix: number;
  min: number;
}> = [
  { fg: 'bg', bg: 'accent', mixTarget: 'mix-target', mix: 0.15, min: 4.5 },
  { fg: 'bg', bg: 'accent-2', mixTarget: 'mix-target', mix: 0.15, min: 4.5 },
  { fg: 'bg', bg: 'error', mixTarget: 'mix-target', mix: 0.15, min: 4.5 }
];

export type ThemeIssue =
  | { kind: 'unknown-token'; token: string }
  | { kind: 'invalid-color'; token: TokenName; value: string }
  | { kind: 'invalid-layer'; index: number }
  | { kind: 'missing-token'; token: TokenName }
  | {
      kind: 'contrast';
      fg: TokenName;
      bg: TokenName;
      ratio: number;
      min: number;
      /** Set when `bg` was checked as its hover mix (see hoverContrastGates). */
      state?: 'hover';
    };

export interface Theme {
  /** The accepted overrides only — what themeCss emits. */
  overrides: Partial<Palette>;
  /** The full merged palette (base + overrides) the gates were checked on. */
  palette: Palette;
}

export type ThemeResult = { ok: true; theme: Theme } | { ok: false; issues: ThemeIssue[] };

export interface DefineThemeOptions {
  /**
   * Palette the overrides merge over for contrast gating: the built-in
   * `'dark'` (default) or `'light'` palette, or a full custom palette.
   * Pick the base the theme will actually layer over at runtime.
   */
  base?: 'dark' | 'light' | Palette;
}

const HEX = /^#[0-9a-f]{6}$/i;

const safeSelector = (selector: unknown): string => {
  if (
    typeof selector !== 'string' ||
    selector.trim().length === 0 ||
    !SELECTOR_RE.test(selector)
  ) {
    throw new TypeError('themeCss selector contains unsafe CSS or markup characters.');
  }
  return selector;
};

/**
 * Validate a partial palette override into a Theme.
 *
 * Collects every problem instead of failing fast — an extraction pipeline can
 * drop the offending tokens (each issue names them) and retry, clamping to the
 * base palette rather than shipping raw extracted colors.
 *
 * Accepts either a single override record or an ordered array of layers that
 * merge in order, later wins — implementing the strict
 * `base → world → activity → user-override` precedence; a single record is the
 * one-layer case.
 */
export function defineTheme(
  overrides: Record<string, string> | ReadonlyArray<Record<string, string>>,
  options: DefineThemeOptions = {}
): ThemeResult {
  // Zero-trust all the way down: overrides often arrive from LLMs or
  // external pipelines, so even the CONTAINER shapes are unproven at runtime
  // — a null layer or a non-string value must become an issue, not a throw.
  const rawLayers: ReadonlyArray<unknown> = Array.isArray(overrides) ? overrides : [overrides];
  const base =
    options.base === 'light' ? light : options.base === undefined || options.base === 'dark' ? dark : options.base;

  const issues: ThemeIssue[] = [];

  const customBase =
    typeof options.base === 'object' && options.base !== null
      ? (options.base as Record<string, unknown>)
      : undefined;
  if (customBase) {
    for (const token of Object.keys(dark) as TokenName[]) {
      if (!Object.hasOwn(customBase, token)) issues.push({ kind: 'missing-token', token });
    }
    for (const [token, value] of Object.entries(customBase)) {
      if (!Object.hasOwn(dark, token)) {
        issues.push({ kind: 'unknown-token', token });
      } else if (typeof value !== 'string' || !HEX.test(value)) {
        issues.push({ kind: 'invalid-color', token: token as TokenName, value: String(value) });
      }
    }
  }
  // Plain Record: Partial<Palette> would widen every read to
  // `string | undefined` now that the generated Palette is an open
  // Record<string, string> — the hasOwn gate above is what bounds the keys.
  const accepted: Record<string, string> = {};
  for (const [index, layer] of rawLayers.entries()) {
    if (layer === null || typeof layer !== 'object' || Array.isArray(layer)) {
      issues.push({ kind: 'invalid-layer', index });
      continue;
    }
    for (const [token, value] of Object.entries(layer)) {
      if (!Object.hasOwn(dark, token)) {
        issues.push({ kind: 'unknown-token', token });
        continue;
      }
      if (typeof value !== 'string' || !HEX.test(value)) {
        issues.push({ kind: 'invalid-color', token: token as TokenName, value: String(value) });
        continue;
      }
      accepted[token] = value.toLowerCase();
    }
  }

  const palette: Palette = { ...base, ...accepted };
  for (const { fg, bg, min } of contrastGates) {
    const fgHex = palette[fg];
    const bgHex = palette[bg];
    // The built-in palettes carry every gated token; a custom `base` is an
    // open Record and may not — a pair the effective palette doesn't define
    // has nothing to gate.
    if (fgHex === undefined || bgHex === undefined) continue;
    const ratio = contrastRatio(fgHex, bgHex);
    if (ratio < min) issues.push({ kind: 'contrast', fg, bg, ratio, min });
  }
  for (const { fg, bg, mixTarget, mix, min } of hoverContrastGates) {
    const fgHex = palette[fg];
    const fillHex = palette[bg];
    const targetHex = palette[mixTarget];
    // A custom base may omit or malform these tokens. The issues above already
    // name that, and mixing an unvalidated value would throw.
    if (fgHex === undefined || fillHex === undefined || targetHex === undefined) continue;
    if (!HEX.test(fgHex) || !HEX.test(fillHex) || !HEX.test(targetHex)) continue;
    const ratio = contrastRatio(fgHex, mixOklab(fillHex, targetHex, mix));
    if (ratio < min) issues.push({ kind: 'contrast', fg, bg, ratio, min, state: 'hover' });
  }

  return issues.length > 0 ? { ok: false, issues } : { ok: true, theme: { overrides: accepted, palette } };
}

/**
 * Render a theme's overrides as a CSS custom-property block.
 * Output is deterministic (sorted) and, by defineTheme's construction,
 * contains only `--sv-*: #rrggbb;` declarations.
 */
export function themeCss(theme: Theme, selector = ':root'): string {
  const scopedSelector = safeSelector(selector);
  const decls = (Object.entries(theme.overrides) as [TokenName, string][])
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([token, value]) => `  --sv-${token}: ${value};`);
  return `${scopedSelector} {\n${decls.join('\n')}\n}\n`;
}

export interface ApplyThemeOptions {
  /** Scope for the overrides; defaults to `:root`. */
  selector?: string;
  /** Document to style; defaults to the global one. */
  target?: Document;
}

/**
 * Apply a theme to a document and return a disposer that removes it —
 * every adaptation stays reversible. Uses a constructable stylesheet where
 * supported, a `<style>` element otherwise. Either way the injected CSS is
 * unlayered, so it beats every library cascade layer
 * (`sv.base < sv.theme < sv.world < sv.user`).
 *
 * DOM-only: call client-side (e.g. inside `onMount`/`$effect`).
 */
export function applyTheme(theme: Theme, options: ApplyThemeOptions = {}): () => void {
  const doc = options.target ?? (typeof document === 'undefined' ? undefined : document);
  if (!doc) {
    throw new Error('applyTheme needs a DOM document — call it client-side or pass options.target.');
  }
  // Dev misuse (data errors are values, but a missing Theme is a bug): the
  // classic slip is using result.theme off a failed defineTheme without
  // checking result.ok — fail with a message that says so, not a TypeError.
  if (!theme || typeof theme !== 'object' || !theme.overrides) {
    throw new Error('applyTheme: a valid Theme is required — check result.ok before using result.theme.');
  }
  const css = themeCss(theme, options.selector);

  if ('adoptedStyleSheets' in doc && typeof CSSStyleSheet === 'function') {
    try {
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(css);
      doc.adoptedStyleSheets = [...doc.adoptedStyleSheets, sheet];
      return () => {
        doc.adoptedStyleSheets = doc.adoptedStyleSheets.filter((s) => s !== sheet);
      };
    } catch {
      // Engines (jsdom included) that expose CSSStyleSheet but reject direct
      // construction fall through to the <style> path.
    }
  }

  const el = doc.createElement('style');
  el.setAttribute('data-sv-theme', '');
  el.textContent = css;
  // doc.head can be null in bare synthetic documents (createHTMLDocument
  // variants, some SSR shims) — the root element always exists.
  (doc.head ?? doc.documentElement).appendChild(el);
  return () => el.remove();
}

export interface SwapThemeOptions extends ApplyThemeOptions {
  /** Disposer from a previous applyTheme/swapTheme, removed inside the same transition frame. */
  dispose?: () => void;
}

/**
 * Swap to a theme, animating with the View Transitions API where available:
 * the old-theme removal and new-theme injection happen synchronously inside
 * the transition's update callback so the browser snapshots both states.
 * Falls back to an instant swap. Resolves once the new styles are in the DOM
 * (`updateCallbackDone`) — the crossfade finishes on its own.
 *
 * DOM-only: call client-side (e.g. inside `onMount`/`$effect`).
 */
export async function swapTheme(theme: Theme, options: SwapThemeOptions = {}): Promise<() => void> {
  const doc = options.target ?? (typeof document === 'undefined' ? undefined : document);
  if (!doc) {
    throw new Error('swapTheme needs a DOM document — call it client-side or pass options.target.');
  }
  if (!theme || typeof theme !== 'object' || !theme.overrides) {
    throw new Error('swapTheme: a valid Theme is required — check result.ok before using result.theme.');
  }
  safeSelector(options.selector ?? ':root');
  // No-op init instead of a non-null assertion: the disposer stays safe to
  // call even if an exotic View Transitions implementation resolves without
  // running the update callback.
  let next: () => void = () => {};
  const mutate = () => {
    options.dispose?.();
    next = applyTheme(theme, options);
  };
  // Runtime feature detection — jsdom and older engines lack View Transitions.
  if (typeof doc.startViewTransition === 'function') {
    await doc.startViewTransition(mutate).updateCallbackDone;
  } else {
    mutate();
  }
  return next;
}
