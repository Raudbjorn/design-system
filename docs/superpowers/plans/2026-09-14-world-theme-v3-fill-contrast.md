# World-Theme v3: Filled-Button Contrast Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans` and execute the checkboxes in order.

**Goal:** Add a `world-theme.v3.json` contrast contract under which runtime world themes guarantee readable text on filled buttons. It raises `accent`, `accent-2`, and `error` to 4.5:1 on `bg` and gates `bg` text on each fill's hover mix (15% toward `mix-target`). The v1 and v2 contracts stay byte-for-byte unchanged.

**Why:** Filled Button variants render `--sv-bg` text on `accent`, `accent-2`, and `error` fills (Button.svelte, Button.astro, the QSS emitter). The 2026-09-14 hardening pass brought the other consumers up to 4.5:1 at rest and on hover:
- built-in palettes, tested in `palette.test.ts`;
- `defineTheme`, through `contrastGates` plus `hoverContrastGates`.

World-theme packages still allow 3:1 for all three fills: `accent` and `accent-2` in the frozen v1 table, `error` in the extension tier (`src/lib/internal/invariants.ts`). A valid v2 world theme can therefore ship primary, secondary, or danger button text at 3:1, below WCAG 2 AA for normal-size text. Published thresholds are never tightened in place, so the fix is a new schema version that producers opt into.

**Architecture:** `internal/invariants.ts` stays the single rule table for built-ins, the `/theme` gate, and the `/generate` final gate. Derived-color rules become a first-class rule shape, so the hover mix is checked by the same `checkThemeAA` path rather than by a side channel.

**Tech stack:** Node.js `>=22.18.0` (CI 24), pinned `pnpm@11.3.0`, TypeScript with native type stripping, Vitest (unit, astro, and storybook projects), Svelte 5, Rust/ratatui (unaffected; verify only).

## Context

State at the start of this plan (branch `impeccable`, after the hardening commit):

- `CONTRAST_RULES_V1` and `CONTRAST_RULES_V2` live in `src/lib/internal/invariants.ts`, and `CONTRAST_RULES` aliases V2. `ContrastRule` is a plain token pair (`fg`, `bg`, `floor`, `tier`), and `checkThemeAA` always runs `CONTRAST_RULES`.
- `src/lib/theme/parse.ts:267` picks the rule table with a single ternary on `raw.$schema === WORLD_THEME_SCHEMA_V2`. Schema identifiers live in `src/lib/theme/types.ts` and are re-exported from `src/lib/theme/index.ts`, along with the `CONTRAST_RULES*` tables.
- `src/lib/theme/gate.ts` defaults to `CONTRAST_RULES`, and `src/lib/theme/registry.ts` imports it.
- `src/lib/generate/generate.ts` aims accents at `ACCENT_AIM = 3.2` with `ACCENT_FLOOR = 3.0` (lines 64–65), and error at hue 29, chroma 0.19, chroma floor 0.13 (line 69). It imports `WORLD_THEME_SCHEMA_V2` and runs `checkThemeAA` as a final gate (lines 354, 416).
- Built-in palettes already satisfy the v3 target:
  - rest `bg` on fill ≥ 5.22:1 (dark `error` #ff4a01) in every theme;
  - hover ≥ 6.30:1 (dark `error`) in every theme.
- `docs/theme-packages.md` documents v1 and v2 under "The contrast gate".

Follow the repo contract in `AGENTS.md` and `.github/copilot-instructions.md`:
- tests first;
- errors as values;
- regenerate committed outputs when sources change;
- stage explicit paths only;
- deterministic stories for any user-visible change in dark, light, and amber.

Expected noise is unchanged: three Svelte warnings, jsdom stylesheet messages, and `PfEd NOT subset`.

## Approach

### 1. Pin the v3 contract in tests before changing sources

- [ ] In `src/lib/internal/invariants.test.ts` (create it if absent), assert that:
  - `CONTRAST_RULES_V3` contains every V2 rule, except that `accent`, `accent-2`, and `error` on `bg` carry floor 4.5;
  - V3 contains exactly three hover rules (`bg` on `accent`, `accent-2`, and `error` mixed 0.15 toward `mix-target`, floor 4.5);
  - `CONTRAST_RULES_V1` and `CONTRAST_RULES_V2` deep-equal their current values (snapshot the arrays inline so any in-place tightening fails).
- [ ] Add a `checkThemeAA` test: a palette whose fill passes 4.5:1 at rest but fails on the hover mix reports a failing hover check. A missing `mix-target` must also fail (ratio 0, never skipped), matching the existing "silence must never look like compliance" rule.
- [ ] In `src/lib/theme/parse.test.ts`, add cases for:
  - a v3 package with a 3.5:1 accent: `W_CONTRAST_REVERTED` under `'revert'` and `E_CONTRAST` under `'reject'`;
  - the same package declaring v2: accepted;
  - omitted `$schema`: still v1.
- [ ] In `src/lib/generate/*.test.ts`, assert that generated packages declare v3 and pass `CONTRAST_RULES_V3` for the existing seed fixtures, in both modes.
- [ ] Run `pnpm exec vitest run --project=unit src/lib/internal src/lib/theme src/lib/generate`. Expected: failures only from the missing V3 table, schema constant, and generator aims.

### 2. Add derived-color rules and the V3 table

- [ ] Extend `ContrastRule` with an optional `mix?: { toward: string; weight: number }` meaning "check `fg` against `bg` mixed `weight` toward the `toward` token". Keep the field optional so V1 and V2 entries are untouched.
- [ ] Teach `checkThemeAA` to resolve mixed rules with `mixOklab` from `internal/color.ts`. Validate all three hex values first and return ratio 0 / `pass: false` for anything missing or malformed, so it never throws. Export `CONTRAST_RULES_V3`.
- [ ] Point `CONTRAST_RULES` at V3. Built-ins pass today; `palette.test.ts` proves it.
- [ ] Check every consumer of `ContrastCheck` and issue payloads (gate warnings, `design-generate` JSON output, the Theme Lab story) and add the `mix` detail wherever a ratio is printed, so a hover failure is distinguishable from a rest failure.

### 3. Wire the schema version

- [ ] Add `WORLD_THEME_SCHEMA_V3` to `src/lib/theme/types.ts` and its union, and export it from `src/lib/theme/index.ts`.
- [ ] Replace the ternary at `parse.ts:267` with an explicit lookup: v3 → V3, v2 → V2, anything else → V1. Unknown schema strings stay v1-compatible, as documented.
- [ ] Confirm `boot.ts` caching and the Astro integration (`src/lib/astro/`) parse through the same path, so no cached v2 CSS is re-validated under v3 rules. Add a test if the cache key doesn't already include the schema.
- [ ] Update `.design-sync/react-adapter/index.d.ts` only if it declares the world-theme API (it currently declares the `defineTheme` spine; verify before editing).

### 4. Move the generator to v3

- [ ] Replace the single `ACCENT_AIM`/`ACCENT_FLOOR` pair with fill-aware targets: `accent`, `accent-2`, and `error` aim 4.8 with floor 4.5; other accent-like tokens keep 3.2/3.0.
  - Re-derive the error chroma floor if the higher lightness target pushes hue 29 out of gamut.
  - Record measured requested versus effective chroma, as the existing report does.
- [ ] Hover rules should hold by construction: `mix-target` is white on dark bases and black on light bases, so the hover mix moves each fill away from `bg`.
  - Assert this with a property test over the seed fixtures rather than solving for it.
  - If any seed fails, fix the solver instead of weakening the rule.
- [ ] Emit `WORLD_THEME_SCHEMA_V3` from `generate.ts` and the `design-generate` CLI, and update the CLI and Theme Lab snapshots deliberately, reviewing each changed color.

### 5. Documentation and fixtures

- [ ] `docs/theme-packages.md`: add the v3 row under "The contrast gate", switch the example `$schema` to v3, and add a migration note. v2 packages are unchanged; producers opt in by changing `$schema`, and extracted palettes with low-contrast accents will be reverted more often under `'revert'`.
- [ ] `docs/bones-integration.md`: note that BONES's `lockedTokens` for status colors keep `error` at the base value, which passes v3.
- [ ] `README.md`: update the world-theme snippet and the `design-generate` description if they name v2.
- [ ] `src/lib/theme/fixtures`: add one v3 package that passes and one that fails only on hover.

### 6. Verification

- [ ] `pnpm test`, `pnpm run check`, and `pnpm run build` (publint `All good`).
- [ ] `CI= pnpm run test:visual` for the Theme Lab and Button stories in dark, light, and amber.
- [ ] `pnpm run tui:test` to confirm no token or snapshot drift; this plan changes no token values.

## Out of scope

- Changing v1 or v2 thresholds, or making v3 the default for packages that don't declare it.
- `success`, `warning`, and `info`: no core component renders them as fills under `bg` text today. Revisit if a filled status variant is added.
- Vermis and Carter, which have their own token systems and no world-theme ingestion.

## Risks

- Higher accent aims reduce how much of an extracted seed's character survives generation, especially saturated mid-lightness accents. Measure on the existing seed fixtures before merging, and surface the effective-versus-requested report in Theme Lab.
- Consumers that pin `CONTRAST_RULES` expecting v2 behavior will see the stricter table. Call this out in the release notes and point strict consumers at `CONTRAST_RULES_V2`.
