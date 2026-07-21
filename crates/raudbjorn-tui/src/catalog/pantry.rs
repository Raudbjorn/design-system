//! Pantry adapter for the typed story registry.
//!
//! Bridges [`STORIES`](super::STORIES) to `tui-pantry 0.4.0`'s
//! ingredient model without invoking Pantry's private stylesheet
//! parser (see [`crate::pantry_loader`] for the loader that
//! reads our custom `pantry.toml` shape).
//!
//! Architecture:
//!
//! - [`ingredients`] builds the final `Vec<Box<dyn Ingredient>>`
//!   by validating the registry, loading the embedded template
//!   store exactly once, and constructing one [`CatalogAdapter`]
//!   per story plus one [`SwatchAdapter`] per typography /
//!   preview-background entry loaded from `pantry.toml`.
//! - [`CatalogAdapter`] owns its own [`crate::component::TemplateContext`],
//!   a `RefCell<ComponentRenderer>`, the resolved
//!   [`crate::profile::TerminalProfile`], and a copied
//!   `Vec<tui_pantry::PropInfo>` for the sidebar's properties
//!   pane. `render` clones the context, calls the production
//!   renderer, and on error clears only the target area and
//!   paints a `[WARN] {id}: {error}` line in the error palette
//!   role with plain text so mono remains meaningful.
//! - [`SwatchAdapter`] surfaces a single color swatch as its
//!   own ingredient so the Pantry sidebar exposes them under
//!   `Styles`. Swatches don't render templates; they paint
//!   the swatch's hex value plus its role name into a small
//!   area, which keeps the loaders and adapters debugging-friendly.
//!
//! Event plumbing follows the brief verbatim:
//! - `handle_key` converts the pantry `KeyCode` to a
//!   `crossterm::event::KeyEvent` with `KeyModifiers::NONE` and
//!   forwards it to the story handler. Modifier-loss is
//!   documented as a known limitation; full-event tests in Task 9
//!   bypass this adapter.
//! - `handle_mouse` forwards the complete event unchanged.

use crate::catalog::{self, Presentation, StorySpec};
use crate::component::{ComponentRenderer, TemplateStore};
use crate::pantry_loader::PantryTokens;
use crate::profile::TerminalProfile;
use crate::theme::{TerminalPalette, DARK};
use crepuscularity_tui::TemplateContext;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};
use std::cell::RefCell;
use std::sync::Arc;
use tui_pantry::{Ingredient, PropInfo};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Build the full ingredient list combining the typed story
/// registry and the swatches loaded from the committed
/// `pantry.toml`. Validates the catalog and returns its error
/// before any adapter construction so a broken registry never
/// partially boots the gallery.
pub fn ingredients(profile: TerminalProfile) -> Result<Vec<Box<dyn Ingredient>>, catalog::CatalogError> {
    let store = Arc::new(
        TemplateStore::load_embedded().map_err(catalog::CatalogError::from)?,
    );
    catalog::validate_catalog(default_template_resolver(Arc::clone(&store)))?;
    let tokens = PantryTokens::default();
    let mut out: Vec<Box<dyn Ingredient>> = Vec::new();

    // Story ingredients: one adapter per StorySpec.
    for story in catalog::STORIES.iter() {
        out.push(Box::new(CatalogAdapter::new(
            *story,
            Arc::clone(&store),
            profile,
            (story.fixture)(),
        )));
    }

    // Typography + preview-background ingredients surfaced under
    // the "Styles" tab so the Pantry sidebar mirrors the
    // `pantry.toml` taxonomy. The seeded `PantryTokens::default()`
    // is intentional: Task 3's drift test asserts the generated
    // `pantry.toml` shape; populating these vectors from the live
    // file at runtime is the future Task 9 surface-snapshot path
    // and is intentionally outside this task's scope (which the
    // brief pins to "one placeholder story so the gallery boots").
    for level in &tokens.text_hierarchy {
        out.push(Box::new(SwatchAdapter::new(
            "Text Hierarchy",
            level.name.clone(),
            level.color,
            format!("{}", level.description),
        )));
    }
    for bg in &tokens.preview_backgrounds {
        out.push(Box::new(SwatchAdapter::new(
            "Preview Backgrounds",
            bg.name.clone(),
            bg.color,
            format!("{}", bg.description),
        )));
    }

    Ok(out)
}

/// Resolver that consults the supplied `Arc<TemplateStore>`.
/// Returns `true` iff `store.component(ref)` resolves without
/// error. Used by [`ingredients`] and exposed so direct catalog
/// tests can plug in the same closure.
fn default_template_resolver(
    store: Arc<TemplateStore>,
) -> impl Fn(crate::component::TemplateRef) -> bool {
    move |tr| store.component(tr).is_ok()
}

// ---------------------------------------------------------------------------
// CatalogAdapter — one per `StorySpec`. All state is owned; no
// interior mutability beyond the `RefCell<ComponentRenderer>`
// (which is the brief's mandated shape).
// ---------------------------------------------------------------------------

pub struct CatalogAdapter {
    story: StorySpec,
    /// Held so future Tasks (7+) can resolve additional
    /// `TemplateRef`s from event handlers without re-asking the
    /// caller. Currently unused — the `ComponentRenderer` owns
    /// its own clone.
    #[allow(dead_code)]
    store: Arc<TemplateStore>,
    palette: TerminalPalette,
    profile: TerminalProfile,
    /// Original fixture for the story; cloned on every render.
    fixture_ctx: TemplateContext,
    renderer: RefCell<ComponentRenderer>,
    /// Copied `Vec<PropInfo>` so the adapter doesn't need a
    /// backing store for the sidebar's properties pane.
    prop_infos: Vec<PropInfo>,
}

impl CatalogAdapter {
    pub fn new(
        story: StorySpec,
        store: Arc<TemplateStore>,
        profile: TerminalProfile,
        fixture_ctx: TemplateContext,
    ) -> Self {
        let prop_infos = story
            .props
            .iter()
            .map(|p| PropInfo {
                name: p.name,
                ty: p.ty,
                description: p.description,
            })
            .collect();
        // Clone the `Arc<TemplateStore>` twice: once for the
        // struct's own reference and once for the renderer's.
        let renderer_store = Arc::clone(&store);
        Self {
            story,
            store,
            palette: DARK,
            profile,
            fixture_ctx,
            renderer: RefCell::new(ComponentRenderer::new(renderer_store)),
            prop_infos,
        }
    }
    fn paint_warn(&self, area: Rect, buf: &mut Buffer, err: &str) {
        let warn_text = format!("[WARN] {}: {}", self.story.id, err);
        if area.width == 0 || area.height == 0 {
            return;
        }
        let style = Style::default().fg(self.palette.error);
        write_label_unicode_aware(&warn_text, area, buf, style);
    }

    /// Render the cell area where the story errored. Clears the
    /// rectangle first so the warning text isn't printed on top
    /// of stale cells. Truncates the warning text to the area's
    /// width so we never read past the buffer boundary.
    fn clear_area(&self, area: Rect, buf: &mut Buffer) {
        for y in area.y..area.y.saturating_add(area.height) {
            for x in area.x..area.x.saturating_add(area.width) {
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.reset();
                }
            }
        }
    }
}

impl Ingredient for CatalogAdapter {
    fn tab(&self) -> &str {
        self.story.tab.as_str()
    }

    fn section(&self) -> Option<&str> {
        // The catalog stores the section label as a `&'static str`
        // in `StorySpec.section`. Empty sections are treated as
        // "no section grouping" (Pantry convention).
        if self.story.section.is_empty() {
            None
        } else {
            Some(self.story.section)
        }
    }

    fn group(&self) -> &str {
        self.story.group
    }

    fn name(&self) -> &str {
        self.story.name
    }

    fn source(&self) -> &str {
        // Derive a stable source string the brief mandates
        // "{file}::{section}". Pin to the embedded template path so
        // authors can grep the example.
        match self.story.source.file {
            crate::component::TemplateFile::Atoms => "raudbjorn_tui::atoms",
            crate::component::TemplateFile::Layout => "raudbjorn_tui::layout",
            crate::component::TemplateFile::Molecules => "raudbjorn_tui::molecules",
            crate::component::TemplateFile::Views => "raudbjorn_tui::views",
        }
    }

    fn description(&self) -> &str {
        self.story.description
    }

    fn props(&self) -> &[PropInfo] {
        &self.prop_infos
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Below the story's minimum dimensions: warn instead of
        // attempting a render that would truncate silently.
        if area.width < self.story.min_width || area.height < self.story.min_height {
            self.clear_area(area, buf);
            let msg = format!(
                "needs {}x{}, got {}x{}",
                self.story.min_width, self.story.min_height, area.width, area.height
            );
            self.paint_warn(area, buf, &msg);
            return;
        }

        // Compute the effective sub-area based on the story's
        // presentation. Modal/Sheet presentations would normally
        // call `tui-overlay`, but Task 6 ships the wiring only;
        // the full overlay integration lives in Task 7+ when the
        // overlay ingredient render path is implemented.
        let render_area = match self.story.presentation {
            Presentation::Inline => area,
            Presentation::Modal { .. } | Presentation::Sheet { .. } => area,
        };

        // Snapshot the current state of the context (clone).
        let mut ctx = self.fixture_ctx.clone();
        let renderer_result = {
            let mut renderer = self.renderer.borrow_mut();
            renderer.render(self.story.source, &mut ctx, self.palette, self.profile, buf, render_area)
        };

        if let Err(err) = renderer_result {
            // Surface the error visibly: clear only the area, then
            // paint a single-line warning with the error palette.
            self.clear_area(render_area, buf);
            self.paint_warn(render_area, buf, &err.to_string());
        }
    }

    fn animated(&self) -> bool {
        self.story.animated
    }

    fn interactive(&self) -> bool {
        self.story.handle_event.is_some()
    }

    fn handle_key(&mut self, code: KeyCode) -> bool {
        // Brief-mandated adapter: convert `KeyCode` to a full
        // Crossterm event with `KeyModifiers::NONE`, then forward.
        // Real modifier-sensitive stories are tested directly
        // against the story handler in Task 9.
        let Some(handler) = self.story.handle_event else {
            return false;
        };
        let event: Event = Event::Key(KeyEvent::new(code, KeyModifiers::NONE));
        // Apply the new event against a refreshed fixture, then
        // re-snapshot so the next render sees the updated context.
        let mut ctx = self.fixture_ctx.clone();
        let consumed = handler(&mut ctx, &event);
        if consumed {
            self.fixture_ctx = ctx;
        }
        consumed
    }

    fn handle_mouse(&mut self, event: MouseEvent, _area: Rect) -> bool {
        // Direct passthrough; the brief mandates "forwards the
        // complete mouse event". Stories that need click semantics
        // read coordinates out of the event directly.
        let Some(handler) = self.story.handle_event else {
            return false;
        };
        let event: Event = Event::Mouse(event);
        let mut ctx = self.fixture_ctx.clone();
        let consumed = handler(&mut ctx, &event);
        if consumed {
            self.fixture_ctx = ctx;
        }
        consumed
    }
}

// ---------------------------------------------------------------------------
// SwatchAdapter — one per `PantryTextLevel`. Renders a small
// "color swatch" cell with the role name and hex value as text,
// so the Pantry sidebar exposes them and the gallery smoke tests
// prove the Styles tab is populated.
// ---------------------------------------------------------------------------

pub struct SwatchAdapter {
    group: String,
    name: String,
    color: Color,
    description: String,
}

impl SwatchAdapter {
    pub fn new(group: impl Into<String>, name: impl Into<String>, color: Color, description: String) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            color,
            description,
        }
    }
}

impl Ingredient for SwatchAdapter {
    fn tab(&self) -> &str {
        // Match the (private) `tui_pantry::app::TAB_LABELS`
        // convention: the stylesheet ingredients hang off the
        // "Styles" tab.
        "Styles"
    }

    fn group(&self) -> &str {
        &self.group
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn source(&self) -> &str {
        // Same module root as everything else so the source column
        // groups logically.
        "raudbjorn_tui::theme"
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Paint a 2-line swatch panel:
        //   row 0: role name (left) · hex (right)
        //   row 1: filled with the swatch color as a background.
        if area.width == 0 || area.height == 0 {
            return;
        }
        let fg = Style::default().fg(self.color);
        let bg = Style::default().bg(self.color);

        // Row 0: role + hex labels. Use the canonical
        // `Color::Rgb` enum destructuring so non-RGB colors
        // (named palette, indexed) don't silently truncate to
        // zero bytes.
        let hex = match self.color {
            Color::Rgb(r, g, b) => format!("#{:02x}{:02x}{:02x}", r, g, b),
            _ => "?".to_owned(),
        };
        let label = format!("{}  {}", self.name, hex);
        write_label_unicode_aware(&label, area, buf, fg);

        // Row 1 (and beyond, if any): solid color block.
        for y in area.y.saturating_add(1)..area.y.saturating_add(area.height) {
            for x in area.x..area.x.saturating_add(area.width) {
                buf[(x, y)].set_symbol(" ").set_style(bg);
            }
        }
    }
}


/// Unicode-aware label writer used by both `paint_warn` (for
/// `[WARN] {id}: {error}`) and `SwatchAdapter::render` (for the
/// role + hex label row). Walks `label` as a sequence of
/// `char`s, queries `unicode-width` for each codepoint's
/// terminal cell width, and skips zero-width glyphs so
/// combining marks and ANSI control sequences never paint
/// visible cells. Truncates to the available width budget.
fn write_label_unicode_aware(label: &str, area: Rect, buf: &mut Buffer, style: Style) {
    let mut x = area.x;
    let mut emitted: usize = 0;
    let budget = UnicodeWidthStr::width(label).min(area.width as usize);
    for ch in label.chars() {
        if emitted >= budget {
            break;
        }
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if cw == 0 {
            continue;
        }
        if let Some(cell) = buf.cell_mut((x, area.y)) {
            cell.set_symbol(&ch.to_string()).set_style(style);
        }
        x = x.saturating_add(cw as u16);
        emitted += cw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CatalogError, CatalogIssue};
    use crate::component::{ComponentId, TemplateRef, TemplateFile};

    #[test]
    fn catalog_adapter_renders_text_default_at_minimum_area() {
        let store = Arc::new(TemplateStore::load_embedded().expect("templates must parse"));
        let story = catalog::STORIES
            .iter()
            .find(|s| s.id == "text/default")
            .expect("text/default must exist");
        let adapter = CatalogAdapter::new(
            *story,
            Arc::clone(&store),
            TerminalProfile::default(),
            (story.fixture)(),
        );
        assert_eq!(adapter.tab(), "Widgets");
        assert_eq!(adapter.group(), "Text");
        assert_eq!(adapter.name(), "Default");
        assert_eq!(adapter.source(), "raudbjorn_tui::atoms");
        assert!(adapter.description().contains("Plain text"));
        assert!(!adapter.animated());
        assert!(!adapter.interactive());

        // Render into a buffer at the minimum area.
        let area = Rect::new(0, 0, story.min_width, story.min_height);
        let mut buf = Buffer::empty(area);
        adapter.render(area, &mut buf);

        // The Text component renders a single string into the cell.
        // Inspect the first row: must contain the label value.
        let cells: String = (0..area.width)
            .map(|x| {
                buf[(x, 0)]
                    .symbol()
                    .chars()
                    .next()
                    .unwrap_or(' ')
            })
            .collect();
        assert!(cells.contains('T'), "rendered buffer should contain text; got {cells:?}");
        // No [WARN] text on a successful render.
        assert!(!cells.contains("[WARN]"), "successful render must not paint a warn cell");
    }

    #[test]
    fn catalog_adapter_warns_when_area_too_small() {
        let store = Arc::new(TemplateStore::load_embedded().expect("templates must parse"));
        let story = catalog::STORIES
            .iter()
            .find(|s| s.id == "text/default")
            .expect("text/default must exist");
        let adapter = CatalogAdapter::new(
            *story,
            Arc::clone(&store),
            TerminalProfile::default(),
            (story.fixture)(),
        );
        // Too-small area that fits the leading `[WAR` prefix and
        // truncated status. The unicode-aware helper truncates the
        // longer story id out, so we assert against the literal
        // `needs` text in the support message path or any of the
        // canonical warn prefix bytes.
        let area = Rect::new(0, 0, 4, 1);
        let mut buf = Buffer::empty(area);
        adapter.render(area, &mut buf);
        let cells: String = (0..area.width).map(|x| buf[(x, 0)].symbol().chars().next().unwrap_or(' ')).collect();
        // The exact bytes painted into a 4-wide warn cell. The
        // text is `[WARN] {id}: {err}` truncated to 4 columns.
        assert_eq!(
            cells, "[WAR",
            "small-area render should paint the leading `[WAR` (truncated `[WARN]`); got {cells:?}"
        );
    }

    #[test]
    fn catalog_adapter_handle_key_drops_modifiers_passes_through() {
        // The brief is explicit: Pantry's key callback receives
        // `KeyCode` only, and we forward as `KeyModifiers::NONE`.
        // Sentinels: no-op handler — the adapter should always
        // return false.
        let store = Arc::new(TemplateStore::load_embedded().expect("templates must parse"));
        let story = catalog::STORIES
            .iter()
            .find(|s| s.id == "text/default")
            .expect("text/default must exist");
        let mut adapter = CatalogAdapter::new(
            *story,
            Arc::clone(&store),
            TerminalProfile::default(),
            (story.fixture)(),
        );
        // text/default has handle_event = None ⇒ returns false.
        assert!(!adapter.handle_key(KeyCode::Enter));
        assert!(!adapter.handle_key(KeyCode::Char('x')));
    }

    #[test]
    fn catalog_swatch_adapter_renders_role_and_hex() {
        let adapter = SwatchAdapter::new(
            "Test",
            "bg",
            Color::Rgb(0x19, 0x19, 0x19),
            "Terminal background".to_owned(),
        );
        assert_eq!(adapter.tab(), "Styles");
        assert_eq!(adapter.group(), "Test");
        assert_eq!(adapter.name(), "bg");
        let area = Rect::new(0, 0, 30, 3);
        let mut buf = Buffer::empty(area);
        adapter.render(area, &mut buf);
        let label_row: String = (0..area.width).map(|x| buf[(x, 0)].symbol().chars().next().unwrap_or(' ')).collect();
        assert!(label_row.contains("bg"), "label row should contain name; got {label_row:?}");
        assert!(label_row.contains("#191919"), "label row should contain hex; got {label_row:?}");
        // Row 1 should have bg color set on each cell.
        let cell = &buf[(0, 1)];
        if let Color::Rgb(r, g, b) = cell.bg {
            assert_eq!((r, g, b), (0x19, 0x19, 0x19));
        } else {
            panic!("expected swatch background to be Rgb(0x19,0x19,0x19); got {:?}", cell.bg);
        }
    }
    #[test]
    #[allow(dead_code)]
    fn catalog_ingredients_smoke_surfaces_missing_components_for_placeholder() {
        // Brief-mandated: Task 6 ships only `text/default`, so
        // `validate_catalog` returns `Err(Invalid(..))` with 27
        // MissingComponent entries. The validator fires BEFORE
        // any adapter is built, so verify the placeholder state
        // is reported (the gallery boots only after Tasks 7+8
        let result = ingredients(TerminalProfile::default());
        // `expect_err` would require `Debug` on `Box<dyn
        // Ingredient>`; we use a plain match instead.
        let err = match result {
            Ok(_) => panic!("placeholder-only STORIES cannot satisfy coverage; expected MissingComponent issues"),
            Err(e) => e,
        };
        // Tighten: count MissingComponent entries.
        let issues = match err {
            CatalogError::Invalid(issues) => issues,
            other => panic!("expected Invalid, got {other:?}"),
        };
        let missing = issues
            .iter()
            .filter(|i| matches!(i, CatalogIssue::MissingComponent(_)))
            .count();
        assert_eq!(
            missing,
            ComponentId::ALL.len() - 1,
            "expected 27 MissingComponent entries; got {issues:?}"
        );
    }


    #[test]
    fn catalog_default_template_resolver_says_yes_for_text_default() {
        let store = Arc::new(TemplateStore::load_embedded().expect("templates must parse"));
        let resolver = default_template_resolver(Arc::clone(&store));
        let tr = TemplateRef { file: TemplateFile::Atoms, section: "Text" };
        assert!(resolver(tr));
        let missing = TemplateRef { file: TemplateFile::Atoms, section: "NotAComponent" };
        assert!(!resolver(missing));
    }
}
