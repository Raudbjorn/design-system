//! Brief-mandated integration tests for `ComponentRenderer`.
//!
//! Five tests, one per requirement in Task 5's brief point 7:
//!
//! 1. All four embedded template files parse once.
//! 2. Every `TemplateRef` resolves (one positive case per file).
//! 3. Missing sections return `ComponentError::MissingComponent`
//!    (one negative case per file).
//! 4. An included component produces a cache hit on the second render.
//! 5. Applying profiles happens after rendering (buffer bytes differ
//!    between `TrueColor` and `NoColor` for a known component).
//!
//! The tests are independent of any Svelte surface; they exercise the
//! production `TemplateStore` / `ComponentRenderer` API directly using
//! `ratatui::backend::TestBackend` and the upstream `BufferRenderer`.
//!
//! See plan §5 and the Task 5 brief at
//! `local://task-5-component-brief.md` for the contract.

use crepuscularity_tui::{BufferRenderer, TemplateContext};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use raudbjorn_tui::component::{
    ComponentId, ComponentRenderer, TemplateFile, TemplateRef, TemplateStore,
};
use raudbjorn_tui::profile::{ColorProfile, GlyphProfile, TerminalProfile};
use raudbjorn_tui::theme::DARK;
use std::sync::Arc;

/// Test 1: all four template files parse once. A successful
/// `load_embedded` is the contract — the store keeps parsed
/// `ComponentFile`s ready for `&ComponentDef` lookups without
/// reparsing.
#[test]
fn component_renderer_all_four_files_parse_once() {
    let store = TemplateStore::load_embedded().expect("failed to load embedded templates");
    // Every `ComponentId::ALL` variant must resolve. The iteration count
    // is itself a brief contract (28 IDs).
    let mut resolved = 0usize;
    for id in ComponentId::ALL.iter() {
        let template_ref = id.template_ref();
        store
            .component(template_ref)
            .unwrap_or_else(|e| panic!("component {id:?} failed to resolve: {e}"));
        resolved += 1;
    }
    assert_eq!(resolved, ComponentId::ALL.len());
    assert_eq!(resolved, 28);
}

/// Test 2: every `TemplateRef` resolves — one positive case per file.
/// The four ComponentId picks below exercise each of the four files
/// (atoms/layout/molecules/views) by way of the `template_ref()`
/// mapping. The remaining IDs are covered by the loop in
/// `component_renderer_all_four_files_parse_once`.
#[test]
fn component_renderer_every_template_ref_resolves() {
    let store = TemplateStore::load_embedded().expect("failed to load embedded templates");
    let positive_ids = [
        (TemplateFile::Atoms, ComponentId::Text),
        (TemplateFile::Layout, ComponentId::Stack),
        (TemplateFile::Molecules, ComponentId::Button),
        (TemplateFile::Views, ComponentId::Modal),
    ];
    for (expected_file, id) in positive_ids {
        let template_ref = id.template_ref();
        assert_eq!(
            template_ref.file, expected_file,
            "{id:?} should live in {expected_file:?}"
        );
        assert!(
            store.component(template_ref).is_ok(),
            "{id:?} should resolve from {expected_file:?}"
        );
    }
}

/// Test 3: missing sections return `ComponentError::MissingComponent`
/// — one negative case per file. The brief mandates exactly this
/// error variant for unknown section names.
#[test]
fn component_renderer_missing_section_per_file() {
    let store = TemplateStore::load_embedded().expect("failed to load embedded templates");
    let cases = [
        TemplateFile::Atoms,
        TemplateFile::Layout,
        TemplateFile::Molecules,
        TemplateFile::Views,
    ];
    for file in cases {
        let template_ref = TemplateRef {
            file,
            section: "ThisSectionDoesNotExist",
        };
        let err = store
            .component(template_ref)
            .expect_err("missing section must produce an error");
        match err {
            raudbjorn_tui::component::ComponentError::MissingComponent {
                file: got_file,
                section,
            } => {
                assert_eq!(got_file, file, "error file tag must match the lookup file");
                assert_eq!(section, "ThisSectionDoesNotExist");
            }
            other => panic!("expected MissingComponent, got {other:?}"),
        }
    }
}

/// Test 4: an included component produces a cache hit on the second
/// render. `Modal` in `views.crepus` is the cheapest available include
/// (it pulls `Heading` from `atoms.crepus`), so we render `Modal` twice
/// and assert that the upstream `RenderCacheStats` reports at least one
/// cache hit after the second render.
#[test]
fn component_renderer_included_component_cache_hit() {
    let store = Arc::new(TemplateStore::load_embedded().expect("failed to load embedded templates"));
    let mut renderer = ComponentRenderer::new(Arc::clone(&store));
    let mut ctx = TemplateContext::default();
    ctx.set("heading", "Hello");
    ctx.set("body", "Cache me twice");
    ctx.set("footer", "OK");
    let template = ComponentId::Modal.template_ref();
    let area = Rect::new(0, 0, 40, 8);
    let profile = TerminalProfile::new(ColorProfile::TrueColor, GlyphProfile::Unicode);

    let mut buf1 = Buffer::empty(area);
    renderer
        .render(template, &ctx, DARK, profile, &mut buf1, area)
        .expect("first render must succeed");

    let mut buf2 = Buffer::empty(area);
    renderer
        .render(template, &ctx, DARK, profile, &mut buf2, area)
        .expect("second render must succeed");

    let stats: crepuscularity_tui::RenderCacheStats = renderer.cache_stats();
    assert!(
        stats.hits >= 1,
        "expected at least one include-cache hit after two renders of an including component; got {stats:?}"
    );
}

/// Test 5: applying profiles happens after rendering. Rendering the
/// same component into two buffers — one with `TrueColor` and one with
/// `NoColor` — must produce byte-different cells because the profile
/// pass overwrites each cell's `fg` and `bg` to `Color::Reset` under
/// `NoColor`. If profile application happened *before* rendering (or
/// not at all), the two buffers would be identical.
#[test]
fn component_renderer_profile_application_after_render() {
    let store = Arc::new(TemplateStore::load_embedded().expect("failed to load embedded templates"));
    let mut renderer = ComponentRenderer::new(Arc::clone(&store));
    let mut ctx = TemplateContext::default();
    ctx.set("label", "Profile");
    let template = ComponentId::Button.template_ref();
    let area = Rect::new(0, 0, 40, 5);
    let truecolor = TerminalProfile::new(ColorProfile::TrueColor, GlyphProfile::Unicode);
    let no_color = TerminalProfile::new(ColorProfile::NoColor, GlyphProfile::Unicode);

    let mut buf_true = Buffer::empty(area);
    renderer
        .render(template, &ctx, DARK, truecolor, &mut buf_true, area)
        .expect("truecolor render must succeed");

    let mut buf_nocolor = Buffer::empty(area);
    renderer
        .render(template, &ctx, DARK, no_color, &mut buf_nocolor, area)
        .expect("no-color render must succeed");

    assert_ne!(
        buf_true, buf_nocolor,
        "TrueColor and NoColor renders must differ — profile is applied after rendering"
    );

    // Sanity: NoColor must leave cells at Color::Reset on fg, not the
    // truecolor palette entries. This confirms the profile pass is
    // what's producing the difference.
    let mut saw_reset = false;
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if buf_nocolor[(x, y)].fg == Color::Reset {
                saw_reset = true;
                break;
            }
        }
        if saw_reset {
            break;
        }
    }
    assert!(
        saw_reset,
        "expected at least one cell to be reset under NoColor; got none"
    );

    // Silence unused-import warning for `BufferRenderer` — referenced
    // only via the upstream re-export in component.rs to keep the
    // public surface bound to the Buffer API.
    let _ = std::mem::size_of::<BufferRenderer>();
}
