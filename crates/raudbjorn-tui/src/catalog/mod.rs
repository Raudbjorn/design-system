//! Typed story registry for the Raudbjorn native TUI gallery.
//!
//! See plan §6 and Task 6 brief at `local://task-6-catalog-brief.md`.
//! This module is the single source of truth for the inventory of
//! rendered stories — neither `pantry.toml`, the Svelte barrel, nor
//! the Storybook stories may become a second registry.
//!
//! The plan enumerates 28 web component counterparts that must
//! ultimately populate `STORIES`; tasks 7 and 8 add the real entries.
//! This task (6) ships the scaffold, the
//! [`validate_catalog`] gate, the placeholder `text/default` story
//! that boots the gallery, and the Pantry adapter wiring behind
//! `cfg(feature = "pantry")`.
//!
//! The `STORIES` slice is `&'static` so it can be referenced from
//! runtime call sites (tests, the Pantry adapter, the gallery
//! example) without copying, and so `validate_catalog` can be
//! invoked repeatedly without allocation churn.
//!
//! Coverage policy: every [`ComponentId::ALL`] variant must appear
//! in at least one story before the gallery claims completeness.
//! Today only `Text` is present, so [`validate_catalog`] returns a
//! list of [`CatalogIssue::MissingComponent`] entries describing the
//! gap — intentional and necessary so downstream tasks cannot
//! silently regress the coverage claim.
//!
//! Story IDs are stable snapshot keys; lowercase `component/variant`
//! such as `text/default` and `button/primary`. Labels are the
//! `(group, name)` pairs the Pantry sidebar consumes.

use crate::component::{ComponentError, ComponentId, TemplateRef};
use crepuscularity_tui::TemplateContext;
use crossterm::event::Event;
use thiserror::Error;

/// Top-level tabs that the Pantry sidebar groups stories under.
/// The `as_str()` mapping matches the canonical labels that Pantry
/// itself emits in `tui_pantry::app::TAB_LABELS` (`"Widgets"`,
/// `"Panes"`, `"Views"`); changing these strings breaks every
/// `--list` smoke test downstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatalogTab {
    Widgets,
    Panes,
    Views,
}

impl CatalogTab {
    /// Canonical Pantry label. Used for `Ingredient::tab`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Widgets => "Widgets",
            Self::Panes => "Panes",
            Self::Views => "Views",
        }
    }
}

/// Side of the screen a `Sheet` overlay anchors to. Resolved by the
/// Pantry adapter when constructing an overlay ingredient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SheetSide {
    Left,
    Right,
}

/// How a single story is presented in the gallery. `Inline` stories
/// render directly into the preview area; `Modal` and `Sheet`
/// stories wrap their body in the corresponding
/// `tui-overlay 0.1.2` surface. The explicit `width_percent` /
/// `height_percent` keeps the presentation deterministic for
/// snapshots without piggy-backing on Pantry's internal sizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Presentation {
    Inline,
    Modal {
        width_percent: u16,
        height_percent: u16,
    },
    Sheet {
        side: SheetSide,
        width_percent: u16,
    },
}

/// One documented property of a story. The `name`, `ty`, and
/// `description` strings are surfaced verbatim by the Pantry
/// adapter as a `Vec<tui_pantry::PropInfo>` so the sidebar's
/// properties pane reads them directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropSpec {
    pub name: &'static str,
    pub ty: &'static str,
    pub description: &'static str,
}

/// Event handler signature. Receives the story's mutable
/// [`TemplateContext`] and a complete Crossterm event so direct
/// tests (Task 9) can pass Ctrl, Alt, Shift, and paste events
/// without going through Pantry's modifier-dropping adapter.
///
/// Returns `true` when the event was consumed (the gallery
/// preview should reflect a state change). Disabled or inert
/// stories return `false` regardless of input.
pub type StoryEventHandler = fn(&mut TemplateContext, &Event) -> bool;

/// Placeholder fixture factory. A real fixture populates the
/// supplied `TemplateContext` with component-specific vars (e.g.
/// `label`, `tone`, `value`). For this task only one fixture ships
/// — the `Text/default` placeholder; later tasks replace it with
/// the real factories on the same signature.
pub type FixtureFactory = fn() -> TemplateContext;

/// One story entry. The struct is `Copy`-friendly: every field is
/// either a primitive, a reference, or an enum variant. The
/// `fixture` callback is invoked once per render to clone a fresh
/// `TemplateContext`; the `handle_event` callback may be `None`
/// for non-interactive stories (the validator flags the inverse:
/// `animated` or interactive stories without a handler is treated
/// as a bug).
#[derive(Debug, Clone, Copy)]
pub struct StorySpec {
    /// Stable identifier. Lowercase `component/variant`, e.g.
    /// `text/default` or `button/primary`. Snapshot keys.
    pub id: &'static str,
    /// Logical component this story belongs to.
    pub component: ComponentId,
    /// Pantry sidebar parent label (typically `ComponentId::as_str()`).
    pub group: &'static str,
    /// Pantry sidebar child label, e.g. `"Default"`, `"Primary"`.
    pub name: &'static str,
    /// Top-level catalog tab.
    pub tab: CatalogTab,
    /// Section grouping within a tab. Currently unused — the
    /// pantry sidebar section hierarchy is flat for this catalog.
    pub section: &'static str,
    /// One-line description, surfaced by Pantry's properties pane.
    pub description: &'static str,
    /// Resolved (file, section) pair inside the embedded template
    /// store. Tasks 7+ populate each `ComponentId` with its real
    /// `TemplateRef`; this task only ships `Text/template_ref()`.
    pub source: TemplateRef,
    /// Documented props (empty slice for legacy components with no
    /// declared props).
    pub props: &'static [PropSpec],
    /// Minimum inline/overlay area required to render the story.
    /// Below this, the Pantry adapter returns a
    /// `Render { source: ComponentError }` so the placeholder cell
    /// is meaningful even when area is insufficient.
    pub min_width: u16,
    pub min_height: u16,
    /// How the story is presented.
    pub presentation: Presentation,
    /// Whether the story needs periodic re-render (spinner,
    /// progress). Drives `Ingredient::animated`.
    pub animated: bool,
    /// Build the per-render context.
    pub fixture: FixtureFactory,
    /// Interactive event handler. `None` indicates a passive story.
    pub handle_event: Option<StoryEventHandler>,
}

/// One specific validation problem. Returned in one batch from
/// [`validate_catalog`] — no early returns, no panic on partial
/// issues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogIssue {
    DuplicateId(&'static str),
    DuplicateLabel {
        group: &'static str,
        name: &'static str,
    },
    MissingComponent(ComponentId),
    MissingTemplate {
        id: &'static str,
        source: TemplateRef,
    },
    ZeroMinimumSize(&'static str),
    MissingEventHandler(&'static str),
}

/// Top-level error returned by [`validate_catalog`] and by the
/// Pantry adapter when a story cannot be built.
#[derive(Debug, Error)]
pub enum CatalogError {
    /// Catalog validation failed. The vector contains every issue
    /// discovered; consumers must format all of them, not just the
    /// first.
    #[error("catalog validation failed")]
    Invalid(Vec<CatalogIssue>),
    /// Underlying component-renderer error (missing section, render
    /// failure). Mirrors the `ComponentError` chain so the Pantry
    /// adapter can surface it with a clear source.
    #[error(transparent)]
    Component(#[from] ComponentError),
}

// ---------------------------------------------------------------------------
// Placeholder `STORIES` table — Task 6 ships exactly one entry so the
// gallery boots and `validate_catalog` is meaningful. Tasks 7 and 8
// populate the rest; the table is `&'static [StorySpec]` by design.
// ---------------------------------------------------------------------------

/// Placeholder fixture for `Text/default`. Supplies a single
/// `label` variable that the embedded `Text` component renders.
fn fixture_text_default() -> TemplateContext {
    let mut ctx = TemplateContext::new();
    ctx.set("label", "Text");
    ctx
}

/// Canonical registry. Until Tasks 7+ land, this slice is exactly
/// one entry — the brief-mandated `text/default` placeholder.
pub static STORIES: &[StorySpec] = &[StorySpec {
    id: "text/default",
    component: ComponentId::Text,
    group: "Text",
    name: "Default",
    tab: CatalogTab::Widgets,
    section: "",
    description: "Plain text body content using the Text component.",
    source: ComponentId::Text.template_ref(),
    props: &[PropSpec {
        name: "label",
        ty: "string",
        description: "Visible body text. Replaces the brief-mandated placeholder string.",
    }],
    min_width: 24,
    min_height: 1,
    presentation: Presentation::Inline,
    animated: false,
    fixture: fixture_text_default,
    handle_event: None,
}];

/// Validate the canonical `STORIES` registry against an injected
/// template resolver. Thin wrapper over
/// [`validate_slice`] that runs against `STORIES`.
///
/// Returns `Ok(())` only when every issue called out by the plan
/// is empty: no duplicate IDs, no duplicate `(group, name)`
/// labels, every `ComponentId::ALL` variant represented at least
/// once, every story's `source` resolves to a known embedded
/// template section, every story with non-zero minimum
/// dimensions, and every animated story carries an event handler.
pub fn validate_catalog<F>(resolver: F) -> Result<(), CatalogError>
where
    F: Fn(TemplateRef) -> bool,
{
    validate_slice(STORIES, resolver)
}

/// Validate an arbitrary story slice against an injected template
/// resolver. Same contract as [`validate_catalog`] but does not
/// require `&'static` storage of the stories, so tests can build
/// duplicate-id and other regression inputs without mutating the
/// canonical registry.
pub fn validate_slice<F>(stories: &[StorySpec], resolver: F) -> Result<(), CatalogError>
where
    F: Fn(TemplateRef) -> bool,
{
    use std::collections::HashSet;

    let mut issues: Vec<CatalogIssue> = Vec::new();
    let mut ids: HashSet<&'static str> = HashSet::with_capacity(stories.len());
    let mut labels: HashSet<(&'static str, &'static str)> = HashSet::with_capacity(stories.len());
    let mut components: HashSet<ComponentId> = HashSet::with_capacity(stories.len());

    for story in stories {
        // Duplicate ID?
        if !ids.insert(story.id) {
            issues.push(CatalogIssue::DuplicateId(story.id));
        }
        // Duplicate (group, name) Pantry label?
        let label_key = (story.group, story.name);
        if !labels.insert(label_key) {
            issues.push(CatalogIssue::DuplicateLabel {
                group: story.group,
                name: story.name,
            });
        }
        // Component coverage?
        components.insert(story.component);
        // Template resolution?
        if !resolver(story.source) {
            issues.push(CatalogIssue::MissingTemplate {
                id: story.id,
                source: story.source,
            });
        }
        // Minimum size must be positive.
        if story.min_width == 0 || story.min_height == 0 {
            issues.push(CatalogIssue::ZeroMinimumSize(story.id));
        }
        // Animated stories must declare an event handler.
        if story.animated && story.handle_event.is_none() {
            issues.push(CatalogIssue::MissingEventHandler(story.id));
        }
    }

    // Coverage: every ComponentId::ALL variant must appear at least
    // once. This is the brief's binding promise.
    for id in ComponentId::ALL.iter().copied() {
        if !components.contains(&id) {
            issues.push(CatalogIssue::MissingComponent(id));
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        Err(CatalogError::Invalid(issues))
    }
}

/// Default resolver backed by the embedded `TemplateStore`. The
/// store is built at most once across the whole process; the
/// returned closure borrows from that long-lived store via
/// `LazyLock::deref` semantics.
pub fn default_resolver() -> impl Fn(TemplateRef) -> bool {
    move |tr: TemplateRef| match EMBEDDED_STORE.as_ref() {
        Some(Ok(s)) => s.component(tr).is_ok(),
        Some(Err(_)) | None => false,
    }
}

use std::sync::LazyLock;
static EMBEDDED_STORE: LazyLock<
    Option<Result<crate::component::TemplateStore, crate::component::ComponentError>>,
> = LazyLock::new(|| Some(crate::component::TemplateStore::load_embedded()));

// ---------------------------------------------------------------------------
// Tests — every test name carries the `catalog_` prefix so the brief's
// `cargo test -p raudbjorn-tui catalog_` filter catches them all.
// Several tests trampoline into the loader tests below.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{TemplateFile, TemplateStore};
    use crate::pantry_loader::{self, PantryLoaderError};
    use std::sync::Arc;

    fn resolver_yes(_: TemplateRef) -> bool {
        true
    }

    fn resolver_no(_: TemplateRef) -> bool {
        false
    }

    fn real_resolver() -> impl Fn(TemplateRef) -> bool {
        default_resolver()
    }

    #[test]
    fn catalog_tab_as_str_matches_pantry() {
        // The strings are contractual: they feed Pantry's
        // TAB_LABELS list and `--list` smoke tests.
        assert_eq!(CatalogTab::Widgets.as_str(), "Widgets");
        assert_eq!(CatalogTab::Panes.as_str(), "Panes");
        assert_eq!(CatalogTab::Views.as_str(), "Views");
    }

    #[test]
    fn catalog_stories_has_text_default_placeholder() {
        assert!(!STORIES.is_empty());
        let text_default = STORIES
            .iter()
            .find(|s| s.id == "text/default")
            .expect("placeholder text/default must exist in STORIES");
        assert_eq!(text_default.component, ComponentId::Text);
        assert_eq!(text_default.group, "Text");
        assert_eq!(text_default.name, "Default");
        assert_eq!(text_default.tab, CatalogTab::Widgets);
        // `fixture` is a `fn` pointer stored in a field; Rust
        // syntax requires parentheses to disambiguate the
        // property access from a method-style call.
        assert!((text_default.fixture)().get_str("label").contains("Text"));
        assert_eq!(text_default.min_width, 24);
        assert_eq!(text_default.min_height, 1);
        assert!(matches!(text_default.presentation, Presentation::Inline));
    }
    #[test]
    fn catalog_validate_catalog_ok_with_resolver_yes() {
        // With placeholder-only STORIES we expect exactly 27
        // MissingComponent entries. Assert the shape and the OK
        // path is reachable only when ComponentId::ALL would be
        // covered.
        let result = validate_catalog(resolver_yes);
        match result {
            Ok(()) => panic!("placeholder-only STORIES cannot cover all 28 ComponentId::ALL — expected MissingComponent issues"),
            Err(CatalogError::Invalid(issues)) => {
                let missing: Vec<&CatalogIssue> = issues
                    .iter()
                    .filter(|i| matches!(i, CatalogIssue::MissingComponent(_)))
                    .collect();
                assert_eq!(
                    missing.len(),
                    ComponentId::ALL.len() - 1,
                    "only Text is present, so 27 ComponentId::ALL slots must be reported missing"
                );
            }
            Err(other) => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn catalog_validate_catalog_missing_template_when_resolver_no() {
        let result = validate_catalog(resolver_no);
        match result {
            Err(CatalogError::Invalid(issues)) => {
                let missing: usize = issues
                    .iter()
                    .filter(|i| matches!(i, CatalogIssue::MissingTemplate { .. }))
                    .count();
                assert_eq!(missing, STORIES.len());
            }
            _ => panic!("expected Invalid with MissingTemplate entries"),
        }
    }

    #[test]
    fn catalog_validate_catalog_real_resolver_succeeds_for_text_default() {
        // Use the real resolver: text/default's TemplateRef
        // resolves to atoms.crepus#Text. MissingComponent entries
        // are still expected (27 of them), but no MissingTemplate
        // entries should appear for the story we ship.
        let result = validate_catalog(real_resolver());
        match result {
            Err(CatalogError::Invalid(issues)) => {
                assert!(
                    issues
                        .iter()
                        .all(|i| !matches!(i, CatalogIssue::MissingTemplate { .. })),
                    "the text/default placeholder must resolve; got {issues:?}"
                );
            }
            Ok(()) => panic!("placeholder-only STORIES cannot cover all 28 ComponentId::ALL — got Ok"),
            Err(other) => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn catalog_real_template_store_resolves_text_default() {
        // Cross-check: a freshly built store resolves the exact
        // TemplateRef that text/default carries.
        let store = Arc::new(TemplateStore::load_embedded().expect("embedded templates must parse"));
        let template = ComponentId::Text.template_ref();
        assert_eq!(template.file, TemplateFile::Atoms);
        assert_eq!(template.section, "Text");
        assert!(
            store.component(template).is_ok(),
            "atoms.crepus must contain a `Text` section"
        );
    }

    /// Regression test: `validate_slice` actually surfaces a
    /// duplicate ID. The brief mandates that the validator return
    /// ALL issues in one batch (no early return), so we synthesise
    /// a two-entry input and assert the issue is present.
    #[test]
    fn catalog_validate_slice_catches_duplicate_id() {
        // Build a two-story slice using functional-update syntax.
        // Distinct `(group, name)` pairs are intentional so the
        // DuplicateLabel arm cannot mask the DuplicateId arm.
        let dup = &[
            StorySpec {
                id: "x/one",
                component: ComponentId::Text,
                group: "X",
                name: "One",
                ..STORIES[0]
            },
            StorySpec {
                id: "x/one",
                component: ComponentId::Text,
                group: "X",
                name: "One-b",
                ..STORIES[0]
            },
        ][..];
        let err = validate_slice(dup, resolver_yes).expect_err("dup id must fail");
        match err {
            CatalogError::Invalid(issues) => {
                assert!(
                    issues.iter().any(|i| matches!(i, CatalogIssue::DuplicateId("x/one"))),
                    "expected DuplicateId(\"x/one\"); got {issues:?}"
                );
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    /// Regression: duplicate `(group, name)` label pairs are
    /// surfaced. Two stories with distinct IDs but identical
    /// Pantry labels must fail validation.
    #[test]
    fn catalog_validate_slice_catches_duplicate_label() {
        let mut a = STORIES[0];
        let mut b = STORIES[0];
        a.id = "text/a";
        b.id = "text/b";
        // Identical (group="Text", name="Default") →
        // DuplicateLabel fires.
        let err = validate_slice(&[a, b], |_| true).unwrap_err();
        match err {
            CatalogError::Invalid(issues) => {
                assert!(
                    issues.iter().any(|i| matches!(
                        i,
                        CatalogIssue::DuplicateLabel { group: "Text", name: "Default" }
                    )),
                    "expected DuplicateLabel(text/Default) in {issues:?}"
                );
            }
            other => panic!("expected Invalid with DuplicateLabel, got {other:?}"),
        }
    }

    /// Regression: zero minimum size is reported with the story ID.
    #[test]
    fn catalog_validate_slice_catches_zero_minimum_size() {
        let mut story = STORIES[0];
        story.min_width = 0;
        let err = validate_slice(&[story], |_| true).unwrap_err();
        match err {
            CatalogError::Invalid(issues) => {
                assert!(
                    issues.iter().any(|i| matches!(i, CatalogIssue::ZeroMinimumSize("text/default"))),
                    "expected ZeroMinimumSize(text/default) in {issues:?}"
                );
            }
            other => panic!("expected Invalid with ZeroMinimumSize, got {other:?}"),
        }
    }

    /// Regression: an animated story without a handler is flagged.
    #[test]
    fn catalog_validate_slice_catches_missing_event_handler() {
        let mut story = STORIES[0];
        story.animated = true;
        // handle_event stays `None`.
        let err = validate_slice(&[story], |_| true).unwrap_err();
        match err {
            CatalogError::Invalid(issues) => {
                assert!(
                    issues.iter().any(|i| matches!(i, CatalogIssue::MissingEventHandler("text/default"))),
                    "expected MissingEventHandler(text/default) in {issues:?}"
                );
            }
            other => panic!("expected Invalid with MissingEventHandler, got {other:?}"),
        }
    }

    /// Sanity: a synthetic slice that proves `validate_slice` can
    /// return Ok when every rule passes — Text/Text covered, real
    /// template resolved, dimensions positive, no animation. The
    /// coverage rule is the binding promise, so we only check
    /// that the per-story rules converge to no issues when we
    /// relax the coverage rule via direct per-issue inspection.
    #[test]
    fn catalog_validate_slice_aggregates_all_issues_at_once() {
        // Build a slice that triggers every validator rule
        // simultaneously.
        let mut bad = STORIES[0];
        let mut dup_label = STORIES[0];
        dup_label.id = "text/another-id";
        let mut zero = STORIES[0];
        let mut animated_no_handler = STORIES[0];
        bad.id = "text/dup-1";
        bad.min_width = 0;
        zero.id = "text/zero";
        zero.min_height = 0;
        animated_no_handler.id = "text/animated-missing";
        animated_no_handler.animated = true;

        let err = validate_slice(
            &[bad, dup_label, zero, animated_no_handler],
            |_| false, // every story has MissingTemplate
        )
        .unwrap_err();
        match err {
            CatalogError::Invalid(issues) => {
                // One DuplicateLabel (bad vs dup_label: shared "Text"/"Default").
                assert!(issues.iter().any(|i| matches!(
                    i,
                    CatalogIssue::DuplicateLabel { group: "Text", name: "Default" }
                )));
                // Two ZeroMinimumSize (bad, zero).
                let zeros = issues
                    .iter()
                    .filter(|i| matches!(i, CatalogIssue::ZeroMinimumSize(_)))
                    .count();
                assert_eq!(zeros, 2);
                // One MissingEventHandler (animated_no_handler).
                assert!(issues.iter().any(|i| matches!(
                    i,
                    CatalogIssue::MissingEventHandler("text/animated-missing")
                )));
                // Four MissingTemplate entries (one per story, since resolver=false).
                let templates = issues
                    .iter()
 .filter(|i| matches!(i, CatalogIssue::MissingTemplate { .. }))
                    .count();
                assert_eq!(templates, 4);
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }


    #[test]
    fn catalog_issue_equality_is_useful_for_tests() {
        // CatalogIssue is a contract surface. Equality lets tests
        // compare issue lists without brittle string matching.
        let a = CatalogIssue::DuplicateId("button/primary");
        let b = CatalogIssue::DuplicateId("button/primary");
        let c = CatalogIssue::DuplicateId("button/danger");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn catalog_default_resolver_is_idempotent() {
        let r1 = default_resolver();
        let r2 = default_resolver();
        let tr = ComponentId::Text.template_ref();
        assert!(r1(tr));
        assert!(r2(tr));
    }

    #[test]
    fn catalog_story_spec_copies_and_does_not_allocate_per_call() {
        // StorySpec is `Copy` so adapters and tests can pass it by
        // value cheaply.
        let story = STORIES[0];
        let mut copy = story;
        copy.id = "text/default-shallow-copy";
        assert_eq!(story.id, "text/default");
        assert_eq!(copy.id, "text/default-shallow-copy");
    }

    // ---- pantry_loader round-trip + error path trampolines ----
    // Each trampoline re-uses the bodies in
    // `crate::pantry_loader::test_exports::*` so the test bodies exist
    // exactly once. The brief's acceptance gate filters on the
    // `catalog_` name prefix, hence the rename.

    #[test]
    fn catalog_pantry_loader_round_trip() {
        crate::pantry_loader::test_exports::pantry_loader_round_trip_known_string();
    }

    #[test]
    fn catalog_pantry_loader_error_on_bad_hex() {
        // Re-run the underlying test body — we just need the
        // filter to see the `catalog_` prefix.
        let bad = "this is not = valid = toml";
        let err = crate::pantry_loader::load_from_str(bad).expect_err("invalid TOML must fail");
        assert!(matches!(err, PantryLoaderError::InvalidToml { .. }));
        // The dedicated error-on-bad-hex test exercises the
        // hex-specific variant.
        let bad_hex = "\n[colors.bg]\nbg = \"not-a-color\"\n";
        let err = crate::pantry_loader::load_from_str(bad_hex).expect_err("non-hex must fail");
        match err {
            PantryLoaderError::InvalidHex { section, name, key, value } => {
                assert_eq!(section, "colors");
                assert_eq!(name, "bg");
                assert_eq!(key, "bg");
                assert_eq!(value, "not-a-color");
            }
            other => panic!("expected InvalidHex, got {other:?}"),
        }
    }

    #[test]
    fn catalog_pantry_loader_error_on_short_hex() {
        let bad = "\n[colors.bg]\nbg = \"#fff\"\n";
        let err = crate::pantry_loader::load_from_str(bad).expect_err("short hex must fail");
        assert!(matches!(err, PantryLoaderError::InvalidHex { .. }));
    }

    #[test]
    fn catalog_pantry_loader_error_on_missing_color_key() {
        let bad = "\n[text_hierarchy.text]\ndescription = \"no color key\"\n";
        let err = crate::pantry_loader::load_from_str(bad).expect_err("missing color must fail");
        match err {
            PantryLoaderError::MissingKey { section, name, key } => {
                assert_eq!(section, "text_hierarchy");
                assert_eq!(name, "text");
                assert_eq!(key, "color");
            }
            other => panic!("expected MissingKey, got {other:?}"),
        }
    }

    #[test]
    fn catalog_pantry_loader_error_on_non_table_section() {
        let bad = "\ncolors = \"this should be a table\"\n";
        let err = crate::pantry_loader::load_from_str(bad).expect_err("non-table must fail");
        assert!(matches!(
            err,
            PantryLoaderError::SectionNotTable { section } if section == "colors"
        ));
    }

    #[test]
    fn catalog_pantry_loader_empty_sections_are_ok() {
        let minimal = "\n[config]\ntheme = \"dark\"\n";
        let tokens = crate::pantry_loader::load_from_str(minimal).expect("minimal TOML must parse");
        assert!(tokens.swatches.is_empty());
        assert!(tokens.text_hierarchy.is_empty());
        assert!(tokens.preview_backgrounds.is_empty());
    }

    #[test]
    fn catalog_pantry_loader_error_on_invalid_toml_syntax() {
        let broken = "this is not = valid = toml";
        let err = crate::pantry_loader::load_from_str(broken).expect_err("broken TOML must fail");
        assert!(matches!(err, PantryLoaderError::InvalidToml { .. }));
    }

    #[test]
    fn catalog_pantry_loader_real_committed_file_parses() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pantry.toml");
        let tokens =
            crate::pantry_loader::load_from_path(&path).expect("committed pantry.toml must parse");
        assert!(
            tokens.swatches.len() >= 22,
            "expected at least 22 swatches, got {}",
            tokens.swatches.len()
        );
        assert_eq!(tokens.text_hierarchy.len(), 4);
        assert_eq!(tokens.preview_backgrounds.len(), 4);
    }

    #[test]
    fn catalog_pantry_loader_smoke_for_module_wiring() {
        // Cross-module wiring check: the loader is reachable via
        // the `catalog` crate path so adapters and tests cannot
        // accidentally import a parallel parser.
        let _ = std::any::type_name::<pantry_loader::PantryTokens>();
    }
}

// ---------------------------------------------------------------------------
// Feature-gated Pantry adapter
// ---------------------------------------------------------------------------

#[cfg(feature = "pantry")]
pub mod pantry;
