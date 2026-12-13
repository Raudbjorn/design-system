---
version: 1
slug: "src-dev-svelte"
primary_target: "src/Dev.svelte"
related_targets: ["src/dev/ThemeLab.svelte","src/dev/Targets.svelte","src/dev/Inventory.svelte"]
---

# Preview page (src/Dev.svelte)

Scope: the standalone Vite preview page served by `pnpm dev`: `src/Dev.svelte` plus `src/dev/*`. Mode: Persuade, proof-led.
Audience and job: developers evaluating `@svnbjrn/design` decide whether to adopt it. They should leave knowing what it is, that its readability claims hold, how much it covers, and how to install it from source.
Proof and content: live contrast receipts, real world-theme packages through the real gate, all components from the barrel, excerpts from committed generated targets, install and docs. Sample data is labeled.
Constraints: established world (DESIGN.md, The Editor After Dark). No library files change. No image generation, so the build is code-led. No claims beyond repository evidence.
Build path: code-led for this run only. Image generation is unavailable on this machine (OPENAI_API_KEY unset, no harness image tool); `.impeccable/config.json` keeps `comp` as the team default.
Response: one idea carries every acknowledgement. A value that was just measured arrives lit in the accent and settles into its own tone: the token chips answer a theme change, the lab receipts answer a package change, and a receipt the gate saved names the package's own failing ratio. T cycles the theme, which is the binding the keycap cell documents. Colour only, so reduced motion keeps the feedback.
Layout: a 72rem frame with two densities. Prose and code keep a 55ch reading measure; paired evidence (tokens with receipts, themed pane with engine report, install code with next steps) and grids use the width from 1024px up. Proof sections come before the inventory.

## Direction contract

THESIS: The page is the library proving itself, not describing itself. It refuses the component-gallery-with-hero default: every claim on it is computed from the running code or committed files.
OWN-WORLD: The Editor After Dark: near-black ramp, one lit teal accent, coral held for one emphasis, Iosevka for selectors, values, and ratios, Inter for prose, hairlines instead of shadows.
STORY: The visitor reads the token file with measured ratios, watches untrusted themes pass or get reverted by the gate, sees one token land in five targets, checks the type ramp, scans every component grouped by job, and copies the install line.
FIRST VIEWPORT: Mono package name with caret, a corrected one-sentence deck, a meta line derived from package.json and the barrel, the theme picker, then the colors.css CodeBlock with its live receipts beside it from 1024px up (below it on narrower screens).
FORM: Extension of an established surface; no concept roll, no seed key.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
