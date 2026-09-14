# @svnbjrn/design

<!-- impeccable:product-schema 1 -->

## Platform

web

The core deliverable is a Svelte 5 component and token library for the browser.
Qt, Ratatui terminal UIs, ExtJS/Proxmox, Astro, and React are downstream
targets generated from or bridged to the same token contract (see Capabilities
and Constraints); they do not change the platform value.

## Users

The primary users are developers building web applications who want a
token-driven Svelte 5 component library with themes they can accept as data at
runtime. Outside developers are a primary audience today, alongside the
owner's own projects.

A second group uses the same tokens outside the browser: developers styling
PySide6/Qt desktop apps, Rust terminal UIs, and Proxmox's ExtJS interface, and
developers on Astro or React who reach the Svelte components through the
adapters.

The owner's projects are the first real consumers and the proving ground:
QMS (a construction quality-management web app that vendors a packed tarball
at a pinned commit), BONES (per-campaign world theming across SvelteKit, Tauri,
and PySide6), the reclaim and Spoon terminal apps, and a Proxmox homelab.

End users of consumer apps are indirect users. Their needs, including reading
difficulties such as dyslexia, bind this library (see Accessibility &
Inclusion).

## Product Purpose

Give an application one design contract that renders the same way on every
target it ships to, and let that application accept themes and UI strings
produced by users, generators, or LLM/CV pipelines without trusting them.

Success means a consumer on any binding target receives the same tokens, every
theme that reaches the screen has passed the same readability gates, generated
outputs never drift from their source, and a public API change never reaches
one surface without the others.

## Positioning

- **Themes are untrusted data, readable by construction.** World-theme packages
  are parsed by a strict per-type grammar, contrast-gated against WCAG 2 AA on
  the pairs components actually render, and re-serialized from typed values, so
  a package string can never reach a stylesheet. The seed-to-theme generator
  treats contrast targets as solver inputs, not as an audit afterward.
- **One token source, many native outputs.** A single DTCG source emits CSS,
  resolved JSON, Qt style sheets, QPalette role maps, ExtJS override sheets,
  and generated Rust for the terminal UI, each guarded against drift by tests.
- **World-flavored UI strings are hostile input too.** Vernacular catalogs are
  Unicode-normalized, stripped of control, bidirectional-override, and
  invisible characters, length-capped, and resolved to component props with a
  world-to-English fallback and a plain-language toggle.

## Operating Context

- Consumers install from source (`pnpm add github:Raudbjorn/design-system`) or
  vendor a packed tarball. Requires Node.js 22.18.0 or newer and Svelte 5 as a
  peer dependency; the repository uses pinned pnpm 11.3.0.
- World-theme packages and vernacular catalogs typically come from uploads
  processed by an LLM or computer-vision pipeline, then pass through the
  library's parsers before use. `design-generate` and the Storybook Theme Lab
  produce packages from seed colors.
- Storybook stories double as browser visual regression tests in every
  built-in theme. The Argos CI job is currently disabled, so visual checks run
  locally.
- AI coding agents work in this repository and its consumers. `AGENTS.md`,
  `CLAUDE.md`, and `.github/copilot-instructions.md` are the change contract
  they follow.

## Capabilities and Constraints

- 28 core components (atoms, `Stack` layout, molecules), a public barrel in
  `src/lib/index.ts`, and subsystem entry points for tokens, theme, generate,
  vernacular, Qt, ExtJS, Astro, Vermis, and Carter.
- Built-in themes: dark (default), light, and explicit amber; runtime world
  themes layer over dark or light. Cascade layers order precedence
  `sv.base < sv.theme < sv.world < sv.user`; consumer unlayered CSS beats all.
- DTCG token files plus the `themes.ts` registry are the source of truth.
  Generated outputs are committed and never hand-edited.
- Binding targets that future work must preserve: Qt (QSS, QPalette JSON,
  PySide6 helper, vendoring installer); the `raudbjorn-tui` Ratatui crate;
  the Astro integration and `.astro` ports; the hand-maintained React bridge in
  `.design-sync`; ExtJS override sheets and the Proxmox installer; and the
  opt-in Vermis and Carter design languages.
- A public component, prop, event, or snippet change must update the
  implementation and tests, the barrel, stories, the React adapter and preview,
  and any Astro port in the same change.
- Vermis (`--layform-*`) and Carter (`--carter-*`) stay isolated: they never
  leak into core `--sv-*` tokens, and opting in never restyles core components.
- Theme, vernacular, and generation APIs return `Result` values or issue
  arrays; expected invalid input never throws.
- Published world-theme contrast thresholds live in `internal/invariants.ts`
  and are versioned; tightening one requires coordinated docs, fixtures, tests,
  and adapter updates.
- No utility-class framework. Consumers style through component props and
  `--sv-*` tokens.
- Terminology: *world theme* (runtime theme package), *world* (the fictional or
  campaign setting a package belongs to), *vernacular* (world-flavored UI
  strings), *locked tokens* (tokens a consumer forbids a world from theming,
  such as status colors).
- Distribution is source-only: install from GitHub or vendor a packed tarball.
  The package will not be published to npm.
- **Undecided:** a versioning and release policy for source consumers (tags,
  changelog, compatibility promises). The package is at `0.0.0`, and outside
  developers are already a primary audience.

## Brand Commitments

- Name `@svnbjrn/design`; source under MIT, bundled fonts under SIL OFL 1.1
  (`LICENSE`, `THIRD_PARTY_NOTICES.md`).
- Vermis is ported from layform's pattern language (Vermis I/II, Plurabelle
  Comix). Carter is a modern-mystery language named for Chris Carter, creator
  of The X-Files.
- Documentation voice is precise and evidence-bound: decisions are recorded as
  verified, non-goals are stated with their reasons, and README examples are
  type-checked or executed before they are claimed to work.

## Evidence on Hand

- Public contracts: `README.md`, `docs/theme-packages.md`,
  `docs/visual-testing.md`, and integration guides for BONES, Qt, ExtJS,
  Astro, and the terminal gallery in `docs/`.
- Storybook stories in `src/stories/` covering dark, light, and amber, with
  an Argos badge in the README.
- Real integrations: QMS vendors the package; reclaim references it;
  `docs/bones-integration.md` documents BONES; `bin/proxmox-theme-install.sh`
  and `bin/qt-theme-install.sh` install the Proxmox and Qt outputs;
  `pnpm run tui:gallery` launches the terminal gallery.
- Research record: the README's "Verified decisions" (CSS Color 4 gamut
  mapping checked against culori) and confirmed non-goals (APCA, View
  Transitions shim).
- Absent, and must not be fabricated: a changelog or release history, named
  outside adopters, usage figures, testimonials, and performance benchmarks.

## Product Principles

1. **Tokens are the contract.** Every target renders from one source, and drift
   fails the build rather than shipping.
2. **Untrusted by default.** Treat every theme package and string catalog as
   hostile input; bound, normalize, validate, and return issues instead of
   throwing.
3. **Readable by construction.** Contrast and inclusion are inputs to how themes
   and components are built, not audits run afterward.
4. **One change, every surface.** A public API change lands in the
   implementation, adapters, ports, stories, and docs together, or not at all.
5. **Opt-in means opt-in.** Alternative languages and world themes never
   silently change what a consumer who did not choose them sees.

## Accessibility & Inclusion

- **Required standard: WCAG 2 AA.** Contrast is gated on the foreground and
  background pairs components actually render, including surfaces, for
  built-in palettes, `defineTheme`, and world themes. APCA/WCAG 3 contrast is a
  documented non-goal while it remains outside the standard.
- Keyboard and assistive-technology behavior is part of the component API:
  `:focus-visible` focus, preserved label, description, and control
  relationships, accessible names that contain the visible label, stable names
  on toggles, and topmost-only overlay handling.
- **Beyond AA, the library carries inclusion needs of consumer apps' users**
  rather than leaving them to each app. Confirmed commitments: support readers
  with dyslexia and other reading difficulties, respect reduced-motion
  preferences, and keep plain-language fallbacks for world-flavored strings.
- Current state: several core components and the theme transition already
  honor `prefers-reduced-motion`, and vernacular resolution has a
  plain-language toggle. **Undecided:** the concrete measures that satisfy the
  reading commitment, and whether reduced-motion handling becomes a
  library-wide rule with test coverage.
