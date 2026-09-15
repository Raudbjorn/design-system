---
name: "@svnbjrn/design"
description: "Dark-first Svelte 5 components and tokens: a code editor after dark, readable on paper and under amber light."
colors:
  bg: "#191919"
  surface-1: "#1e1e1e"
  surface-2: "#252526"
  surface-3: "#2d2d2d"
  border: "#3c3c3c"
  text: "#d4d4d4"
  text-strong: "#f5f5f5"
  text-muted: "#9a9a9a"
  text-faint: "#858585"
  accent: "#4ec9b0"
  accent-2: "#e06c75"
  accent-rust: "#ce9178"
  success: "#74a55e"
  error: "#ff4a01"
  warning: "#ffa500"
  info: "#6fa8c7"
  syn-keyword: "#569cd6"
  syn-string: "#ce9178"
  syn-var: "#9cdcfe"
  syn-func: "#dcdcaa"
  syn-comment: "#74a55e"
  syn-number: "#b5cea8"
typography:
  display:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "2.074rem"
    fontWeight: 650
    lineHeight: 1.2
  headline:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "1.728rem"
    fontWeight: 650
    lineHeight: 1.2
  title:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "1.44rem"
    fontWeight: 650
    lineHeight: 1.2
  title-small:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "1.2rem"
    fontWeight: 650
    lineHeight: 1.2
  body:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  body-small:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.5
  label-caps:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 600
    letterSpacing: "0.03em"
  code:
    fontFamily: "Iosevka, ui-monospace, 'Courier New', monospace"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.7
  figure:
    fontFamily: "Iosevka, ui-monospace, 'Courier New', monospace"
    fontSize: "2.074rem"
    fontWeight: 400
    lineHeight: 1.2
    fontFeature: "\"tnum\" 1"
  mono-small:
    fontFamily: "Iosevka, ui-monospace, 'Courier New', monospace"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.5
rounded:
  sm: "4px"
  md: "6px"
  lg: "10px"
spacing:
  "0": "0"
  "1": "0.25rem"
  "2": "0.5rem"
  "3": "0.75rem"
  "4": "1rem"
  "6": "1.5rem"
  "8": "2rem"
  "12": "3rem"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.bg}"
    rounded: "{rounded.md}"
    padding: "0.5rem 1rem"
  button-primary-hover:
    backgroundColor: "color-mix(in oklab, #4ec9b0, #ffffff 15%)"
  button-secondary:
    backgroundColor: "{colors.accent-2}"
    textColor: "{colors.bg}"
    rounded: "{rounded.md}"
    padding: "0.5rem 1rem"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.text}"
    rounded: "{rounded.md}"
    padding: "0.5rem 1rem"
  button-ghost-hover:
    backgroundColor: "{colors.surface-2}"
  button-danger:
    backgroundColor: "{colors.error}"
    textColor: "{colors.bg}"
    rounded: "{rounded.md}"
    padding: "0.5rem 1rem"
  input:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.text}"
    typography: "{typography.body-small}"
    rounded: "{rounded.md}"
    padding: "0.5rem 0.75rem"
  badge:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.text}"
    typography: "{typography.mono-small}"
    rounded: "{rounded.sm}"
    padding: "0.1em 0.55em"
  kbd:
    backgroundColor: "{colors.surface-3}"
    textColor: "{colors.text-strong}"
    typography: "{typography.mono-small}"
    rounded: "{rounded.sm}"
    padding: "0.1em 0.4em"
  card:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.text}"
    rounded: "{rounded.lg}"
    padding: "1rem"
  card-header:
    backgroundColor: "{colors.surface-2}"
    padding: "0.75rem 1rem"
  statcard-value:
    textColor: "{colors.text-strong}"
    typography: "{typography.figure}"
  navbar:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.text}"
    padding: "0.75rem 1rem"
  tab:
    textColor: "{colors.text-muted}"
    typography: "{typography.body-small}"
    padding: "0.5rem 1rem"
  tab-active:
    textColor: "{colors.text-strong}"
  crumb:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.text}"
    padding: "0.5rem 1.5rem"
  crumb-current:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.bg}"
  codeblock:
    backgroundColor: "{colors.surface-3}"
    textColor: "{colors.text}"
    typography: "{typography.code}"
    rounded: "{rounded.md}"
    padding: "1rem"
  codeblock-caption:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.text-muted}"
    padding: "0.5rem 0.75rem"
  tooltip:
    backgroundColor: "{colors.surface-3}"
    textColor: "{colors.text-strong}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "0.5rem 0.75rem"
  switch:
    backgroundColor: "{colors.surface-3}"
    rounded: "999px"
    width: "44px"
    height: "24px"
  switch-on:
    backgroundColor: "{colors.accent}"
  modal:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.text}"
    rounded: "{rounded.lg}"
    width: "420px"
---

# Design System: @svnbjrn/design

## Overview

**Creative North Star: "The Editor After Dark"**

The core system is a code editor at night. Its near-black ramp comes straight from VS Code Dark+, its syntax colors are first-class tokens rather than a highlighter's private palette, and Iosevka carries code, figures, and keycaps as a deliberate voice. The screen stays quiet so one teal accent can be lit. Changing the light does not break the metaphor: the light theme is ink on warm manual paper, and the amber theme is the same editor under a sodium lamp.

Components behave like a precise instrument. Surfaces are flat and separated by hairlines, spacing runs on a tight 4px rhythm, figures are tabular, and state changes land in about 120ms. The few tactile moments (a springy checkmark, a skewed breadcrumb, a keycap's heavier bottom edge) are exceptions, not a vocabulary to extend. Readability is built into the palette rather than audited afterward: token values carry their contrast reasons, and palette tests enforce WCAG 2 AA on the pairs components actually render.

The system rejects four looks by name: SaaS gradient gloss, the neon hacker cliché, stock framework defaults, and pure black-and-white glare. Two opt-in design languages, Vermis and Carter, are documented in their own sections at the end. They share no tokens with core, and opting into one never restyles core components.

**Key Characteristics:**
- Near-black editor ramp, warm paper light theme, sodium-amber dark variant.
- One lit interactive accent (teal); coral is reserved for a single emphasis or the unavailable state.
- Inter for words, Iosevka for anything counted, copied, or read character by character.
- Flat at rest: hairlines and tonal steps carry structure; shadows mean something floats.
- Three radii, a 4px spacing rhythm, and 120ms state transitions.
- Every value is a `--sv-*` token layered `sv.base < sv.theme < sv.world < sv.user`.

## Colors

A restrained near-black ramp with one lit accent, one reserved secondary, and a syntax palette that doubles as the status vocabulary.

### Primary
- **Syntax Teal** (#4ec9b0; Deep Syntax Teal #1f6659 on paper): the only interactive color. Links, focus rings, primary buttons, checked checkboxes and radios, switch-on tracks, the active tab underline, the current breadcrumb, and accent-toned figures.

### Secondary
- **Diff Coral** (#e06c75; Deep Diff Coral #8d3740 on paper): secondary buttons, the second data series (`accent-2` tone on StatCard and Progress), at most one emphasis per view, and the locked "unavailable" tint on disabled checkbox and radio labels (mixed 40% toward faint text).

### Tertiary
- **String Rust** (#ce9178; #874a30 on paper): a warm variant that shares its value with syntax strings. It is available to consumers as `--sv-accent-rust`; no core component spends it.

### Neutral
- **Editor Ink** (#191919): the app background. Also the text color on teal and coral fills.
- **Panel Gray** (#1e1e1e): cards, stat cards, inputs, selects, the navbar, modals, and sheets.
- **Raised Gray** (#252526): header and footer bands on cards and dialogs, table headers, the code caption and line-number gutter, badges, breadcrumb crumbs, and ghost-button hover.
- **Inset Gray** (#2d2d2d): the most separated tone, used for insets (code body, switch and progress tracks, keycaps, avatars) and for small floating chips (tooltips).
- **Hairline** (#3c3c3c): every border and divider.
- **Body Ink** (#d4d4d4): default text.
- **Bright Ink** (#f5f5f5): headings, figures, tooltip text, keycap legends, the switch knob.
- **Muted Ink** (#9a9a9a): field labels, captions, inactive tabs, table headers, line numbers.
- **Faint Ink** (#858585): placeholders, hints, timeline timestamps. Clears AA on Editor Ink and Panel Gray only; on Raised Gray or deeper, use Muted Ink.

### Status and Syntax
- **Status:** Pass Green (#74a55e), Fault Red (#ff4a01), Caution Orange (#ffa500), Note Blue (#6fa8c7). Alerts tint their background 12% toward the tone, border at 40% tone, and carry a 3px solid tone bar on the left. Badges recolor text and border only, never the fill.
- **Syntax:** keyword #569cd6, string #ce9178, variable #9cdcfe, function #dcdcaa, comment #74a55e, number #b5cea8. The build-time highlighter's `tok-*` classes map onto these; CodeBlock ships no client highlighter.

### Built-in Theme Variants
- **Manual Paper** (light, #f1e7c4): a soft pale-yellow page, held below full brightness, with the ramp warmed toward its hue so it reads as ink on paper instead of glare. Ink eases off black (Paper Ink #2a2617, about 12:1), accents deepen to clear AA, and the syntax palette is desaturated and warmed so the code panel is not a stab of primary blue and red. Selected by `prefers-color-scheme: light` or `data-theme="light"`.
- **Sodium Amber** (amber, accent #d4a017 on #0f0e0d): a warm-dark variant where amber replaces teal as the lit accent and Manual Paper's value (#f1e7c4) returns as the brightest ink. Selected only by `data-theme="amber"`; it is not a persisted mode and not a base for world themes.

### Named Rules
**The One Lit Accent Rule.** Teal is the only interactive color. Everything clickable, focused, checked, or current speaks teal, and nothing decorative does.

**The Coral Reservation Rule.** Coral carries at most one emphasis per view, a second data series, or the unavailable state on a disabled choice. The unavailable meaning is locked.

**The Contrast Has Receipts Rule.** A color changes only together with its contrast reason. Pass Green is #74a55e because VS Code's #6a9955 reached only 4.13:1 on the code background, and Fault Red moved from #ff5b48 to #ff4a01 to stand apart from coral while staying AA as text and under Editor Ink on the danger fill. Palette tests reject any built-in pairing below WCAG 2 AA, including button text on every filled variant at rest and on hover.

## Typography

**Display Font:** Inter Variable, self-hosted (with system-ui, sans-serif)
**Body Font:** Inter Variable, self-hosted (with system-ui, sans-serif)
**Label/Mono Font:** Iosevka, a Nerd Font subset that keeps the icon glyphs (with ui-monospace, 'Courier New', monospace)

**Character:** Inter does the talking and Iosevka does the counting. The mono face is not a fallback for code; it is the voice for anything a reader compares, copies, or scans character by character.

### Hierarchy
- **Display** (650, 2.074rem, 1.2): Heading level 1.
- **Headline** (650, 1.728rem, 1.2): Heading level 2.
- **Title** (650, 1.44rem, 1.2): Heading level 3. Level 4 steps down to 1.2rem; modal and sheet titles use 1.2rem at 600.
- **Body** (400, 1rem, 1.5): default reading text. Dense UI (inputs, selects, tabs, table cells, alerts, modal bodies, choice labels) sets at 0.875rem.
- **Label** (400, 0.75rem): field labels in Muted Ink, hints in Faint Ink, tooltips. Table headers use the caps variant: 600, uppercase, 0.03em tracking.
- **Code** (Iosevka 400, 0.875rem, 1.7): CodeBlock body and gutter. The relaxed leading keeps gutter numbers and code rows aligned one to one.
- **Figure** (Iosevka 400, 2.074rem, 1.2, tabular numbers): StatCard values.
- **Mono Small** (Iosevka 400, 0.75rem): badges, keycaps, file names, timeline timestamps.

The scale is a 1.2 modular ramp: 0.75, 0.875, 1, 1.2, 1.44, 1.728, 2.074rem.

### Named Rules
**The 650 Bold Rule.** Bold is 650 on Inter's variable axis, lighter than the 700 keyword. Medium is 550 (buttons, active tabs) and semibold is 600 (dialog titles, table headers, alert titles, avatars). Use the weight tokens, never CSS weight keywords.

**The Mono Counts Rule.** Code, numbers, IDs, file names, timestamps, and key names set in Iosevka. Numbers that line up in columns or tiles use tabular figures.

## Layout

Spacing runs on a 4px base with eight steps (0, 0.25, 0.5, 0.75, 1, 1.5, 2, 3rem); there is no step between 1.5rem and 2rem or between 2rem and 3rem. `Stack` is the layout primitive, and consumers compose with it and the spacing scale rather than utility classes.

Density is compact and even. Buttons pad 0.25rem 0.75rem (sm), 0.5rem 1rem (md), and 0.75rem 1.5rem (lg). Inputs pad 0.5rem 0.75rem. Card bodies pad 0.75, 1, or 1.5rem; card header and footer bands pad 0.75rem 1rem, dialog title bands 1rem 1.5rem, and table header cells 0.5rem 1rem. Field labels sit 0.5rem above their control.

Breakpoints are mobile-first at 640, 768, and 1024px. CSS custom properties cannot appear in `@media` conditions, so component queries hardcode these values; the NavBar collapses its links behind a toggle below 768px. Modals are 420px wide, capped at the viewport width and at the viewport height minus 2rem. Sheets are 340px wide, capped at the viewport width minus 48px. The z-index ramp is base 0, elevated 10, sticky 100 (NavBar), dropdown 1000 (tooltips, the collapsed nav panel), and overlay 2000 plus a stack index so nested overlays layer correctly.

**The Locked Grid Rule.** Themes and worlds may restyle color, font families, font weights, and radius. They never change breakpoints or z-index.

## Elevation & Depth

The system is flat at rest. Depth comes from four tonal steps (Editor Ink, Panel Gray, Raised Gray, Inset Gray) and 1px hairlines, with Raised Gray header bands marking the top of a container. Shadows appear only when an element floats above the page: an explicitly elevated card, a modal, a tooltip, or a sheet. Overlays dim the page behind them with a scrim.

### Shadow Vocabulary
- **Lifted** (`box-shadow: 0 4px 12px rgb(0 0 0 / 0.35)`): elevated cards, modals, tooltips.
- **Subtle** (`box-shadow: 0 1px 2px rgb(0 0 0 / 0.3)`): defined as `--sv-shadow-sm` for consumers; no core component applies it.
- **Sheet Edge** (`box-shadow: -8px 0 28px rgba(0, 0, 0, 0.4)`, mirrored for left sheets): the one directional shadow, cast from the sheet's open edge.
- **Focus Halo** (`box-shadow: 0 0 0 3px color-mix(in oklab, var(--sv-accent), transparent 78%)`): inputs and selects on focus. Checked checkboxes and radios carry a 4px halo at 20% teal.
- **Scrims:** `rgba(0, 0, 0, 0.55)` behind modals; `rgba(0, 0, 0, 0.42)` with an 8px backdrop blur behind sheets.

### Named Rules
**The Borders Before Shadows Rule.** Hairlines and tonal steps separate everything at rest. A shadow is a claim that the element floats; do not spend one on a resting card or a button.

## Shapes

The form language is gently rounded and rectilinear. Small parts (badges, keycaps, checkbox boxes, the nav toggle, the copy button) round at 4px. Controls (buttons, inputs, selects, alerts, tooltips, tables, code blocks) round at 6px. Containers (cards, stat cards, modals) round at 10px and clip their contents. Only physical objects go fully round: avatars, radio rings, timeline dots, and the switch knob are circles; the switch track and progress bar are pills.

Borders are 1px hairlines by default. Heavier strokes carry meaning: 2px outlines on checkbox and radio controls, a 2px bottom edge on keycaps, a 2px teal underline on the active tab, and a 3px tone bar on alerts. Focus is a 2px solid teal outline offset 2px (inset 2px inside tab strips). The one oblique shape is the breadcrumb crumb, a parallelogram skewed −9° with its label counter-skewed upright.

**The Three Radii Rule.** 4px for parts, 6px for controls, 10px for containers. Anything rounder must be a circle or a pill because it represents a physical object.

## Components

Every component is a precise instrument: tight, aligned, token-driven, with tactile feedback reserved for the few controls that are physically toggled.

### Buttons
- **Shape:** gently rounded (6px), 1px border, line-height 1, medium weight (550).
- **Primary:** Syntax Teal fill with Editor Ink text; padding 0.5rem 1rem at 1rem (sm 0.875rem, lg 1.2rem).
- **Hover / Focus:** fill mixes 15% toward `--sv-mix-target` over 120ms (lightens in dark themes, darkens on paper); `:focus-visible` shows the 2px teal outline at 2px offset.
- **Secondary / Ghost / Danger:** secondary uses Diff Coral fill; ghost is transparent with a hairline border and Body Ink text, filling Raised Gray on hover; danger uses Fault Red with Editor Ink text. Disabled buttons drop to 50% opacity.

### Chips
- **Badge:** Mono Small on Raised Gray with a hairline border and 4px radius. Tones (success, error, warning, accent) recolor text and border only.
- **Kbd:** a keycap in Mono Small on Inset Gray with Bright Ink legend, hairline border, and a 2px bottom edge.

### Cards / Containers
- **Corner Style:** softly rounded (10px), contents clipped.
- **Background:** Panel Gray; optional header and footer bands on Raised Gray, divided by hairlines.
- **Shadow Strategy:** none at rest; `elevated` adds Lifted (see Elevation & Depth).
- **Border:** 1px Hairline.
- **Internal Padding:** 0.75, 1, or 1.5rem body; 0.75rem 1rem bands.
- **StatCard:** the same shell padded 1rem, with the value in Figure type (Bright Ink, or teal or coral by tone) above a 0.875rem Muted Ink label.

### Inputs / Fields
- **Style:** Panel Gray fill, hairline border, 6px radius, 0.875rem text, padding 0.5rem 0.75rem; label above in 0.75rem Muted Ink, hint in Faint Ink, message in Fault Red. A `mono` option switches the value to Iosevka.
- **Focus:** border turns teal and the Focus Halo appears, over 120ms.
- **Error / Disabled:** error sets a Fault Red border and a red halo on focus; disabled drops to 50% opacity. Select uses the same shell with a Muted Ink caret.
- **Checkbox / Radio:** 22px boxes and rings with 2px Hairline outlines that spring to teal (180ms, `cubic-bezier(0.2, 0.9, 0.3, 1.3)`) with a 4px halo; the check mark is Editor Ink on the teal fill. Disabled labels take the coral unavailable tint.
- **Switch:** a 44 × 24px pill track on Inset Gray that turns teal when on; the 20px Bright Ink knob slides 20px over 150ms.

### Navigation
- **NavBar:** sticky, Panel Gray with a bottom hairline, padding 0.75rem 1rem; brand in bold Bright Ink, links right-aligned with 1rem gaps. Below 768px the links collapse behind a hairline-bordered toggle into a full-width dropdown panel. The toggle is a 24px box whose hit area spreads over the bar's padding to at least 44px on both axes. The panel closes on Escape (focus returns to the toggle), a press outside the bar, a followed link, or widening past 768px.
- **Tabs:** an underline strip over a hairline. Inactive tabs are 0.875rem Muted Ink, hover to Body Ink, and the active tab turns Bright Ink at medium weight with a 2px teal underline overlapping the strip's hairline.
- **Breadcrumb:** skewed crumbs on Raised Gray with semibold 0.875rem labels. The current crumb and hovered links fill teal with Editor Ink labels over 250ms (`cubic-bezier(0.445, 0.05, 0.55, 0.95)`).
- **Link:** teal with no underline; hover reveals a 1px bottom border at 50% teal.

### Feedback
- **Alert:** 12% tone-tinted Panel Gray, 40% tone border, 3px solid tone bar on the left, a mono glyph icon in the tone, and a semibold Bright Ink title.
- **Tooltip:** Inset Gray chip with Bright Ink 0.75rem text, hairline border, Lifted shadow, 6px radius, an arrow, 8px from its trigger, fading in over 120ms.
- **Progress:** an 8px pill track on Inset Gray with a teal or coral fill that animates width over 200ms; the indeterminate sweep loops every 1.2s and stops under reduced motion.
- **Spinner:** a Hairline ring with a teal leading arc, turning every 0.7s: 16px with a 2px stroke (sm), 24px with a 3px stroke (md), 36px with a 3px stroke (lg). It is labeled "Loading" by default and stops turning under reduced motion.

### Overlays
- **Modal:** a centered 420px dialog over a 55% black scrim with 1rem of clearance, capped at the viewport height minus 2rem so its body scrolls instead of the page. Panel Gray, hairline border, 10px radius, Lifted shadow. The Raised Gray title band pads 1rem 1.5rem around a 1.2rem semibold Bright Ink title, the body pads 1.5rem at 0.875rem, and the footer right-aligns its actions with 0.75rem gaps below a hairline, padded 0.75rem 1.5rem.
- **Sheet:** a full-height 340px panel anchored to the right edge (or left), capped at the viewport width minus 48px. Its scrim is lighter (42% black) with an 8px backdrop blur, and the panel casts the Sheet Edge shadow with a hairline on its open side. Header, body, and footer follow the modal's bands, with the footer padded 1rem 1.5rem.
- **Stacking:** both open at the overlay layer plus a stack index, so an overlay opened from another layers above it. Only the topmost overlay responds to Escape and scrim clicks (scrim dismissal is on by default).

### Timeline
- **Structure:** a vertical event list around a 14px axis column of 13px dots joined by a 2px Hairline rail. Content sits on the start side, the end side, or alternates (the default), and the order can be reversed. Items leave 1.5rem below and 1rem between columns.
- **Dots:** outlined by default (a 2px ring in the dot color over Panel Gray) or filled (a solid dot with a 4px halo at 18% of its color). The dot color defaults to teal and takes a core color token name; a raw CSS color is accepted as an escape hatch. A loading item swaps its dot for a 14px teal-arc spinner.
- **Content:** the title in Mono Small Faint Ink, 3px above 0.875rem Body Ink text.

### Text and Icons
- **Heading:** four levels on the Display, Headline, Title, and Title Small roles, all bold (650) Bright Ink at 1.2 leading with no margins; vertical spacing comes from the surrounding Stack.
- **Text:** Body Ink at 1.5 leading with no margins, sized xs, sm, base (default), or lg, in default, strong, muted, or faint tone, with a `mono` switch to Iosevka. It renders as a paragraph unless another element is requested.
- **Icon:** a Nerd Font glyph set in Iosevka at line-height 1, sized 0.875rem, 1rem (default), or 1.2rem. Unlabeled icons are hidden from assistive technology; labeled icons are announced.

### Avatar
- A circle clipping a cover-fit image at 1.75rem (sm), 2.5rem (md), or 4rem (lg). Without an image it falls back to up to two initials taken from the alt text, semibold Bright Ink on Inset Gray at 0.75, 0.875, or 1.2rem, announced by the alt text.

### Stack
- The layout primitive: a flex container, column by default, whose gap takes a spacing step (0, 1, 2, 3, 4, 6, 8, or 12; default 4, which is 1rem). Alignment, justification, and wrapping are props, and it can render as a list with markers and indents removed. It has no color, border, or padding of its own.

### Table
- A hairline-bordered wrapper with 6px radius that scrolls horizontally. Headers sit on Raised Gray in the caps Label style; cells are 0.875rem Body Ink with a top hairline. Columns can switch to Iosevka and align right or center.

### CodeBlock (signature component)
The system's signature. An Inset Gray body with a hairline border and 6px radius sets code in Iosevka at 0.875rem and 1.7 leading. An optional caption band on Raised Gray shows the file name in Mono Small Muted Ink beside a small hairline-bordered Copy button, at least 24px tall, that turns teal on hover; on touch screens the caption grows to 3rem and the button's hit area to at least 44px on both axes. The optional line-number gutter sits on Raised Gray in Muted Ink (never Faint Ink) behind a right hairline, with numbers right-aligned to a 2ch minimum so rows stay aligned. When a line is clipped, a soft edge shadow marks each side that hides code, and the code becomes a keyboard tab stop. Highlighting arrives pre-tokenized; Copy always copies the raw code.

## Do's and Don'ts

### Do:
- **Do** style only through `--sv-*` tokens and component props; select a built-in theme with `data-theme="dark"`, `"light"`, or `"amber"` on a root element, and override tokens in `@layer sv.user` or unlayered CSS.
- **Do** keep Syntax Teal as the one interactive color: links, focus, primary actions, checked and current states.
- **Do** derive hover fills with `color-mix(in oklab, <fill>, var(--sv-mix-target) 15%)` so the same rule lightens in dark themes and darkens on paper.
- **Do** mark keyboard focus with `:focus-visible` and a 2px solid teal outline at 2px offset (inset 2px inside tab strips).
- **Do** set code, figures, IDs, file names, timestamps, and key names in Iosevka, with tabular figures for aligned numbers.
- **Do** separate surfaces with 1px hairlines and the Editor Ink → Panel Gray → Raised Gray → Inset Gray steps, and reserve the Lifted shadow for elevated cards, modals, and tooltips.
- **Do** hold every text pairing at WCAG 2 AA on the surface it actually sits on; use Muted Ink, not Faint Ink, on Raised Gray and deeper.
- **Do** stop continuous or springy motion under `prefers-reduced-motion: reduce`. Progress, Spinner, and Timeline do this today; the checkbox, radio, switch, and breadcrumb transitions do not yet.

### Don't:
- **Don't** use SaaS gradient gloss: purple-blue gradients, glassy cards, soft glow shadows, or hero blobs.
- **Don't** bring the neon hacker cliché into core: matrix green on black, glitch effects, scanlines, or cyberpunk neon. Carter's phosphor terminal is the only scoped exception.
- **Don't** ship stock framework defaults: default blue buttons, pills on everything, or heavy drop shadows.
- **Don't** paint pure #000000 grounds or #ffffff paper; the grounds are Editor Ink (#191919), Manual Paper (#f1e7c4), and #0f0e0d under amber.
- **Don't** spend coral on anything but one emphasis per view, a second data series, or the unavailable state.
- **Don't** hardcode hex values or hand-pick hover colors in component CSS. The known literals today are the overlay scrim and shadow alphas.
- **Don't** use the 700 weight keyword for bold; bold is 650.
- **Don't** let Vermis `--layform-*` or Carter `--carter-*` tokens reach core components, and don't let either stylesheet restyle core.
- **Don't** change breakpoints or z-index from a theme or world package.

## Vermis: The Illuminated Volume

**Creative North Star: "The Illuminated Volume"**

Vermis is an opt-in, occult-ornate design language for pages that should read like a printed art book: parchment registers, near-black threshold covers, a single red-orange accent, ruled frames, and illuminated initials. It is ported from layform's pattern language, grounded in 16 sampled pages of *Vermis I* and *Vermis II* (and Plurabelle Comix). Every value in its token source carries a page citation or a confidence verdict, so read the pattern notes before changing one. Import `@svnbjrn/design/vermis/styles.css` and components from `@svnbjrn/design/vermis`; tokens use the `--layform-*` namespace, and components consume only its semantic aliases. Its contrast is documented in layform's source notes, not enforced by this repository's palette tests.

### Colors
- **Parchment registers:** Body Parchment (#f0e6d2) for page interiors, Panel Sepia (#d8cfb8) for insets and supporting panels, Rule Sepia (#c9bfa0) for separators and low-emphasis edges.
- **Inks:** Reading Ink (#1c1c1c) is text on parchment only. Threshold Ink (#0a0a0a) is the background of covers and section openers only.
- **Accent:** Rubric Red (#c0432c) at full saturation for small elements; Caption Red (#e8604f) for caption and detail borders; Banner Red (#8b3a2a) for large-area fills.
- **Secondary:** Forest Ink (#1f3d1f), reserved for nested contexts.
- **Status:** error #a52a2a, success #3a4a2f, draft #8b6f47, deprecated #7a1f1f.
- Raw families (cool counterpoints, gold, tan, plum) exist in the token file as sourced evidence; components never use them directly.

**The Two Inks Rule.** Near-black is either reading ink on parchment or a threshold background. Never use the same ink as both foreground and background in one context.

**The Size-Bound Accent Rule.** Rubric Red at full saturation belongs to small elements. Large fills step down to Banner Red.

### Typography
- **Display and reading:** Inter Variable; **marginalia:** Iosevka.
- **Heading ladder:** h1 2.5rem, 800, 0.02em tracking; h2 1.875rem, 700, 0.01em; h3 1.5rem, 600; h4 1.125rem, 600.
- **Reading:** 400 weight at 1.55 line-height; display sets at 1.15. `<strong>` steps one weight heavier (500) with no italic and no color change.
- **Captions:** 0.9em in the reading face, upright by default, with an opt-in italic narrative variant.
- **Illuminated initial:** the first letter drawn as a 2rem display glyph in Rubric Red inside a 3em box. The SVG glyph is hidden from assistive technology, and a visually hidden copy of the letter keeps the word readable.

### Layout and Shapes
- **Spacing:** an 8px base (0.5, 1, 1.5, 2, 3, 4, 6rem).
- **Borders:** hairline 1px, thin 2px, medium 3px, heavy 5px.
- **Radius:** binary, either sharp (0) or panel (8px).
- **Icons:** 16, 24, and 32px on a 24px construction canvas.
- **Layering:** base, frame, ornament, and overlay tiers (0–3), local to one component and never competing with an app's own z-index.
- **Frames and rules:** a double-line frame (hairline, 2px gap, hairline) for cover frames and title dividers only; a tapered rule pointed over 2rem at each end; an aged vignette that darkens toward sepia at the edges.
- **Texture:** opacity ceilings of 0.35 for edge-only texture and 0.12 wherever texture shares a layer with text.

### Components
Vermis components read only the semantic aliases above. Keyboard focus is a 2px Rubric Red outline at 2px offset throughout.

**Actions and links**
- **Button:** Inter at weight 600 with the 8px panel radius, padded 0.5rem 1.5rem (sm), 1rem 2rem (md), or 1.5rem 3rem (lg) at 1, 1.125, or 1.25em. Primary is a Rubric Red fill with Body Parchment text; callout is transparent with Rubric Red text and border. Hover mixes 10% toward ink over 120ms, a press sets a shallow inset shadow, and disabled drops to 50% opacity.
- **Link:** Rubric Red, underlined 1px at a 0.15em offset. Hover darkens 10% toward ink and thickens the underline to 2px; visited links turn crimson (#a52a2a).

**Chips and markers**
- **CategoryChip:** 0.8125rem reading text in a hairline ink outline with the 8px radius; a pressed chip fills Forest Ink with Body Parchment text.
- **CreditChip:** marginalia text in a hairline Rubric Red pill, for credits.
- **StatusTag:** 0.8125rem Body Parchment text on the draft (#8b6f47) or deprecated (#7a1f1f) fill, with the 8px radius.
- **Badge:** a sigil from the divider glyph set (spiral sigil, radiating burst, eye in circle, skull tile, crescent moon, serpentine divider) in a 16, 24, or 32px circle or square outlined by a Forest Ink hairline. Muted badges drop to 60% opacity; an optional reading-text label sits 1ch away.
- **PositionChip:** a "current of total" position in marginalia with tabular figures.
- **StatMeter:** a row of 16 × 8px hairline-ink segments, filled Rubric Red up to the value.

**Headings and forms**
- **Heading:** the four-level ladder at display leading; the kicker variant goes uppercase with 0.08em tracking.
- **FormLabel:** reading text in Reading Ink.
- **FormField:** a sharp frame with a 2px ink border on Body Parchment, padded 0.5rem 1rem, around a borderless control in the reading face. Focus within the field draws the Rubric Red outline.

**Containers and data**
- **Card:** a grid of media, heading, body, and footer meta, padded 1.5rem with 1rem gaps and the 8px radius. Plain sits on Body Parchment with a hairline ink border; callout drops the fill for a 2px Rubric Red border and italic body; reversed fills Banner Red with parchment text. A featured card carries one 32px rosette ornament over its top corner, never as a default. Collapsible cards open over 180ms, and a closed callout hides its border.
- **DataTable:** a sharp 2px ink frame on Body Parchment. Headers set uppercase in the display face at weight 600 over a 3px ink rule; rows are divided by hairlines and padded 1rem 1.5rem. Figures use tabular numbers, and marginalia columns set 0.8125rem Iosevka.
- **NavList:** a vertical list divided by Rule Sepia hairlines. Items pad 0.5rem 1rem behind a 3px transparent start border that turns Rubric Red, with strong weight, on the active item.

**Images and pages**
- **FramedImage:** an image in a 3px accent frame (Rubric Red by default) with the 8px radius, and a Body Parchment caption band below a matching 3px rule.
- **HeroFrame:** full-bleed art on Threshold Ink. Photos take a sepia treatment (sepia 0.35, saturation 1.1, contrast 1.05) multiplied over Panel Sepia. The frame fades up 12px over 240ms when it scrolls into view, appears immediately under reduced motion, and captions sit below a 3px Caption Red rule.
- **CoverPage:** a Threshold Ink cover with a hairline accent outline and a 3px frame, padded 2rem. A left column of icons runs beside a 32px marginalia badge, the kicker, an 800-weight Body Parchment title, and a Panel Sepia subtitle, above the hero and a marginalia credit line.
- **SectionDivider:** a Threshold Ink section opener in a 5px Rubric Red frame with a 2px Banner Red outline inset over it, a strip of 16px crimson skull tiles across the top, and a Body Parchment title band padded 2rem.
- **IlluminatedInitial:** see Typography above.
- **Stack:** the same flex primitive as core, with gaps drawn from the Vermis spacing scale.

## Carter: The Case File

**Creative North Star: "The Case File"**

Carter is an opt-in, modern-mystery and cosmic-horror design language, named for Chris Carter, creator of *The X-Files*. Pages read like a filed record: ink on archival paper, Delta teal, stamp amber, redaction oxblood, handler-night navy, and a phosphor terminal. Its physical vocabulary is redaction bars, torn edges, adhesive tape, rubber stamps, paper grain, CRT scanlines, and vignettes. Import `@svnbjrn/design/carter/styles.css` and components from `@svnbjrn/design/carter`; tokens use the `--carter-*` namespace, and components consume only semantic aliases. Two modes are set with `data-carter-theme`: `field` (dark, the default at `:root`) and `dossier` (light). Its contrast is not enforced by this repository's palette tests.

### Colors
- **Field (dark):** background #0e1310 (sunk #0a0d0b), surface #14110f (raised #1c211d); text #ecece7, muted #b3ab98, faint #857e6f; border #3a3e33 (strong #676c5b); primary Delta Teal #2a6f6b with paper ink #f4f2ec and soft #0c2422; warning Stamp Amber #e8b32d; danger Redaction Oxblood #984d40; stamp #c0685a; links #f2cf6b; focus #e8b32d; classified fill #0a0d0b.
- **Dossier (light):** background #ecece7 (sunk #e0dccf), surface #f4f2ec (raised #fbfaf5); text #14110f, muted #514d43, faint #7a7365; border #c3bca9 (strong #857d6c); primary #14403e with soft #d5ddd7; warning #a97f2c; danger, stamp, links, and focus all #5f2115; classified fill #0e1310.
- **Phosphor:** #33ff9a (dim #1f9d63), for terminal surfaces only.

**The Case Colors Rule.** Teal files the case, amber warns, and oxblood marks danger and stamps. In the field, links and focus glow amber; in the dossier, they take oxblood ink.

### Typography
- **Reading and data:** Anonymous Pro, a mono face, at 1rem and 1.55 line-height; strong is 700.
- **Display:** Oswald, uppercase, 700. h1 3.75rem, h2 2.5rem, h3 1.75rem (0.03em tracking), h4 1.25rem at 500 (0.06em); 1.15 line-height.
- **Serif:** Spectral for literary asides, quotations, and italic emphasis in prose.
- **Labels:** mono, 700, 0.6875rem, uppercase, 0.18em tracking (TOP SECRET, EYES ONLY). Buttons track at 0.14em.

### Layout and Shapes
- **Spacing:** a 4px base (0.25, 0.5, 0.75, 1, 1.5, 2, 3, 4, 6rem).
- **Borders:** bureaucratic and hard, at hair 1px, rule 2px, heavy 3px, slab 5px.
- **Radius:** near-sharp filed paper, at 0, 1px, 2px, and 4px for panels.
- **Layering:** base, frame, stamp, and overlay tiers (0, 1, 20, 100), all local.
- **Motion:** fast 90ms and medium 180ms on `cubic-bezier(0.16, 1, 0.3, 1)`. Buttons press 1px down and right on `:active`.
- **Effects:**
  - Redaction bars fill with the classified color over matching text.
  - Torn bottom edges are a mask.
  - Tape strips are 70% paper at 0.55 opacity.
  - Stamp frames are double-ruled at 0.85 opacity with uneven ink.
  - Grain sits at 0.06 opacity and scanlines at 0.28; scanlines soften under reduced motion.
  - Vignettes darken the edges of full-bleed panels.
  - Evidence photos rotate −1.5°.

### Components
Carter components read only the semantic aliases of the active mode. Keyboard focus is a 2px outline in the focus color (amber in the field, oxblood in the dossier), offset 2px, or inset 2px inside lists and tab panels. Interactive transitions run 90ms and switch off under reduced motion.

**Actions and inputs**
- **Button:** mono, uppercase, 0.14em tracking, on the raised surface with a 2px strong border and 2px radius, padded 0.35em 0.75em at 0.6875rem (sm), 0.55em 1.1em at 0.75rem (md), or 0.7em 1.5em at 0.875rem (lg). Hover sharpens the border to text color and a press nudges the button 1px down and right. Primary is Delta Teal and danger is oxblood, both brightening 12% on hover.
- **Link:** the link color, underlined 1px at 55% strength with a 3px offset; hover and focus thicken the underline to 2px at full strength. External links add a marker.
- **Checkbox:** a real checkbox drawn as a typewriter glyph, `[X]` or `[ ]`, in bold teal mono beside a 0.875rem mono label. Disabled drops to 45% opacity.
- **Input:** 0.875rem mono with no fill, underlined by a dotted strong-border hairline; a textarea takes a full dotted frame with a 1px radius. Focus turns the line solid in the focus color, invalid turns it oxblood, and the hint sits below in 0.6875rem faint mono.
- **FormField:** label, control, and message stacked 0.5rem apart. Required fields add an oxblood mark; hints are faint and errors oxblood, both in 0.6875rem mono.

**Labels, tags, and marks**
- **Kicker:** the classification-label voice (bold mono, 0.6875rem, uppercase, 0.18em), muted by default or in primary or danger tone.
- **Heading:** Oswald uppercase on the four-level ladder, with an optional kicker above.
- **ClassificationBanner:** a full-width strip in the classified colors (primary, warning, and danger tones available) with the level centered between two short rules in 0.75rem bold mono tracked 0.18em, and the caveat at the far end.
- **ClearanceBadge:** a 0.6875rem uppercase mono badge with a hairline border and square dot in the tone color (primary, danger, warning, or muted), with a 1px radius.
- **StatusTag:** an uppercase label on the raised surface with a 5px slab on its left edge in the status tone.
- **Stamp:** Oswald uppercase at 1.25rem in the stamp color, rotated by its angle (default −8°, clamped to ±45°), inside the double-ruled stamp frame unless that is turned off.
- **Timestamp:** a 0.75rem muted mono date with an optional tracked uppercase prefix.
- **Redaction:** a bar in the classified color over matching text. A revealable redaction opens to body text on a 20% amber wash; a locked one cannot be opened.
- **SanityMeter:** a muted label, then 0.9 × 1em segments with 2px gaps, strong hairline borders, and a 1px radius, filled in the tone color up to the value, followed by a faint readout.

**Containers and data**
- **CaseFile:** a folder tab clipped into a trapezoid in the tone color (primary, danger, or warning) over a surface sheet with a 5px slab top border, 4px lower corners, a `0 4px 12px rgba(0, 0, 0, 0.28)` shadow, 1.5rem padding, and a torn bottom edge by default. The header carries the case number in the label voice.
- **Callout:** a margin note behind a 5px left slab with a leading mono mark: `//` for a note (muted), `!` for a warning (amber), `☢` for the unnatural (oxblood, with a 10% oxblood wash), and `▸` for a directive (teal).
- **DataReadout:** a 0.875rem mono data table. Headers are tracked uppercase labels over a 2px strong rule, rows are divided by dashed hairlines, and a hovered row takes a 12% teal wash.
- **Terminal:** phosphor-green 0.875rem mono with a two-layer glow, a blinking block caret, and a faint flicker every 6s. Lines type out at a clamped speed; under reduced motion the text appears at once and the flicker and caret stop.
- **EvidencePhoto:** a photo in a surface mat with a strong hairline, rotated −2° by default under a soft drop shadow, either pinned with a red pin or taped at two corners, with an optional stamp overlay. A dashed placeholder stands in when there is no image.
- **NavList:** an optional title over a 2px strong rule, then mono rows divided by hairlines. Rows are 0.875rem muted text with a small square marker; hover lifts a row to body text on the surface, and the active row goes bold with a teal marker.
- **Tabs:** file-folder tabs clipped narrower at the top, with 2px strong borders, 2px top corners, and tracked uppercase 0.75rem mono labels. The active tab joins the raised panel below it.

**Layout and templates**
- **Desk:** a grid on the sunk background with a hairline border and 4px radius, padded 1.5rem by default.
- **Stack:** a flex primitive whose gap maps to the Carter spacing scale (default 1rem); an unknown gap falls back to the default.
- **BriefingLayout:** a classification banner over a single column that becomes a 14rem file index beside the body from 48rem wide, plus a 16rem notes column in muted mono behind a hairline when annotated.
- **DossierCover:** classification banners top and bottom around a vignetted focal image at least 22rem tall with a stamp cluster in the lower right, then a title block under a 2px strong rule with a large muted subtitle and faint tracked metadata.
- **EvidenceBoard:** a grained, sunk board at least 32rem tall where evidence photos pin at percentage positions, joined by thin oxblood strings at 75% opacity.
- **SectionThreshold:** a vignetted section opener at least 24rem tall, with a ghosted 3.75rem Oswald number behind a kicker, a level-2 heading, a 4rem rule, and a muted subtitle; the mortal tone turns the number and rule oxblood.
