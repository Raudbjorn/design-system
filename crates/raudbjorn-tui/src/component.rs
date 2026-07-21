//! Production Crepus component renderer and embedded template store.
//!
//! See plan §5. Public surface is the exact contract from the Task 5
//! brief: [`ComponentId`], [`TemplateFile`], [`TemplateRef`],
//! [`TemplateStore`], [`ComponentRenderer`], [`ComponentError`], and
//! [`TemplateIssue`].
//!
//! The renderer threads an upstream [`BufferRenderer`] so the same
//! component can be painted into a caller-owned
//! [`ratatui::buffer::Buffer`] (and so the include cache survives
//! across renders — see test 4 in `tests/component_renderer.rs`).
//! Production code never paints warnings itself: missing sections
//! and render errors are returned through [`ComponentError`].

use crate::profile::{TerminalProfile, apply_profile};
use crate::theme::TerminalPalette;
use crepuscularity_tui::{
    BufferRenderer, ComponentDef, ComponentFile, CrepusError, RenderCacheStats, TemplateContext,
    parse_component_file,
};
use ratatui::{buffer::Buffer, layout::Rect};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
};

/// Inventory of every component rendered by the native gallery.
///
/// The order here is the canonical ordering used by both the typed
/// catalog and the snapshot matrix; do not reorder without updating
/// the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentId {
    Text,
    Heading,
    Button,
    Link,
    Badge,
    Icon,
    Kbd,
    Avatar,
    Stack,
    Card,
    CodeBlock,
    NavBar,
    StatCard,
    Input,
    Select,
    Checkbox,
    Radio,
    Switch,
    Alert,
    Tooltip,
    Spinner,
    Progress,
    Tabs,
    Table,
    Timeline,
    Breadcrumb,
    Modal,
    Sheet,
}

impl ComponentId {
    /// Canonical list of every component rendered by the gallery.
    /// Used by the catalog coverage test and the snapshot matrix.
    pub const ALL: [Self; 28] = [
        Self::Text,
        Self::Heading,
        Self::Button,
        Self::Link,
        Self::Badge,
        Self::Icon,
        Self::Kbd,
        Self::Avatar,
        Self::Stack,
        Self::Card,
        Self::CodeBlock,
        Self::NavBar,
        Self::StatCard,
        Self::Input,
        Self::Select,
        Self::Checkbox,
        Self::Radio,
        Self::Switch,
        Self::Alert,
        Self::Tooltip,
        Self::Spinner,
        Self::Progress,
        Self::Tabs,
        Self::Table,
        Self::Timeline,
        Self::Breadcrumb,
        Self::Modal,
        Self::Sheet,
    ];

    /// Spelled name as it appears in the `.crepus` section header
    /// (`--- <Name>`) and in Pantry's `(group, name)` label pairs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Heading => "Heading",
            Self::Button => "Button",
            Self::Link => "Link",
            Self::Badge => "Badge",
            Self::Icon => "Icon",
            Self::Kbd => "Kbd",
            Self::Avatar => "Avatar",
            Self::Stack => "Stack",
            Self::Card => "Card",
            Self::CodeBlock => "CodeBlock",
            Self::NavBar => "NavBar",
            Self::StatCard => "StatCard",
            Self::Input => "Input",
            Self::Select => "Select",
            Self::Checkbox => "Checkbox",
            Self::Radio => "Radio",
            Self::Switch => "Switch",
            Self::Alert => "Alert",
            Self::Tooltip => "Tooltip",
            Self::Spinner => "Spinner",
            Self::Progress => "Progress",
            Self::Tabs => "Tabs",
            Self::Table => "Table",
            Self::Timeline => "Timeline",
            Self::Breadcrumb => "Breadcrumb",
            Self::Modal => "Modal",
            Self::Sheet => "Sheet",
        }
    }

    /// Resolve a `ComponentId` to its (file, section) pair. This is
    /// the contract used by the typed catalog and the Pantry adapter
    /// in Task 6; tests and applications should not hard-code
    /// `TemplateRef`s.
    pub const fn template_ref(self) -> TemplateRef {
        let (file, section) = match self {
            Self::Text
            | Self::Heading
            | Self::Icon
            | Self::Kbd
            | Self::Badge
            | Self::Avatar
            | Self::Spinner
            | Self::Progress => (TemplateFile::Atoms, self.as_str()),
            Self::Stack | Self::Card | Self::NavBar | Self::Breadcrumb | Self::Tabs => {
                (TemplateFile::Layout, self.as_str())
            }
            Self::Button
            | Self::Link
            | Self::StatCard
            | Self::Input
            | Self::Select
            | Self::Checkbox
            | Self::Radio
            | Self::Switch
            | Self::Alert
            | Self::Tooltip
            | Self::Table
            | Self::Timeline
            | Self::CodeBlock => (TemplateFile::Molecules, self.as_str()),
            Self::Modal | Self::Sheet => (TemplateFile::Views, self.as_str()),
        };
        TemplateRef { file, section }
    }
}

/// One of the four embedded multi-component `.crepus` files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemplateFile {
    Atoms,
    Layout,
    Molecules,
    Views,
}

impl TemplateFile {
    /// Virtual path used by the embedded virtual file system. The
    /// leading `templates/` segment is part of the contract: every
    /// `--- <Name>` section in `molecules.crepus` is resolved as
    /// `include molecules.crepus#<Name>` from a base directory of
    /// `templates/`, which is what `ComponentRenderer::render` sets
    /// on the cloned context.
    pub const fn path(self) -> &'static str {
        match self {
            Self::Atoms => "templates/atoms.crepus",
            Self::Layout => "templates/layout.crepus",
            Self::Molecules => "templates/molecules.crepus",
            Self::Views => "templates/views.crepus",
        }
    }
}

/// Pointer to one section inside one embedded template file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TemplateRef {
    pub file: TemplateFile,
    pub section: &'static str,
}

/// In-memory store of the four embedded `.crepus` files. Sources are
/// loaded via `include_str!` at compile time and parsed exactly once
/// at startup; subsequent lookups return references into the stored
/// AST without reparsing.
///
/// The store also owns the virtual-file map that `ComponentRenderer`
/// installs on every cloned render context so the upstream
/// `BufferRenderer` can resolve transitive `include` directives
/// without touching the host filesystem.
pub struct TemplateStore {
    files: HashMap<TemplateFile, ComponentFile>,
    virtual_files: Arc<HashMap<String, String>>,
}

/// A non-fatal problem found while loading the embedded templates.
/// Aggregated into [`ComponentError::InvalidTemplates`] and returned
/// in one shot; production code never silently skips a broken file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateIssue {
    pub file: TemplateFile,
    pub message: String,
}

/// Errors produced by [`TemplateStore`] and [`ComponentRenderer`].
///
/// The variants are the exact set mandated by the plan: no extras,
/// no fallback rendering, no warning painting. Callers that ignore
/// this error will see unrendered buffer cells.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    #[error("invalid embedded templates")]
    InvalidTemplates(Vec<TemplateIssue>),
    #[error("missing component {section} in {file:?}")]
    MissingComponent {
        file: TemplateFile,
        section: &'static str,
    },
    #[error("render failed for {section} in {file:?}: {source}")]
    Render {
        file: TemplateFile,
        section: &'static str,
        #[source]
        source: CrepusError,
    },
}

impl TemplateStore {
    /// Load and parse every embedded `.crepus` file exactly once.
    /// All parse failures are aggregated into
    /// [`ComponentError::InvalidTemplates`]; a single broken file
    /// fails the entire load.
    pub fn load_embedded() -> Result<Self, ComponentError> {
        let mut files: HashMap<TemplateFile, ComponentFile> = HashMap::with_capacity(4);
        let mut virtual_files: HashMap<String, String> = HashMap::with_capacity(4);
        let mut issues: Vec<TemplateIssue> = Vec::new();

        let entries: [(TemplateFile, &str); 4] = [
            (TemplateFile::Atoms, include_str!("../templates/atoms.crepus")),
            (TemplateFile::Layout, include_str!("../templates/layout.crepus")),
            (
                TemplateFile::Molecules,
                include_str!("../templates/molecules.crepus"),
            ),
            (TemplateFile::Views, include_str!("../templates/views.crepus")),
        ];

        for (file, content) in entries {
            let path = file.path();
            virtual_files.insert(path.to_string(), content.to_string());
            match parse_component_file(content) {
                Ok(parsed) => {
                    files.insert(file, parsed);
                }
                Err(err) => {
                    issues.push(TemplateIssue {
                        file,
                        message: err.to_string(),
                    });
                }
            }
        }

        if !issues.is_empty() {
            return Err(ComponentError::InvalidTemplates(issues));
        }

        Ok(Self {
            files,
            virtual_files: Arc::new(virtual_files),
        })
    }

    /// Look up a parsed [`ComponentDef`] by `(file, section)`. The
    /// returned reference borrows from the store's cached AST; do
    /// not hold it past a `load_embedded` call (there is none in
    /// production, but the lifetime is `&self` to make that
    /// explicit).
    pub fn component(&self, template: TemplateRef) -> Result<&ComponentDef, ComponentError> {
        let file = self.files.get(&template.file).ok_or(ComponentError::MissingComponent {
            file: template.file,
            section: template.section,
        })?;
        file.components
            .get(template.section)
            .ok_or(ComponentError::MissingComponent {
                file: template.file,
                section: template.section,
            })
    }

    /// Snapshot of the embedded virtual files keyed by
    /// `templates/<file>.crepus`. `ComponentRenderer` installs this
    /// on every cloned render context so transitive `include`
    /// directives resolve without touching the host filesystem.
    pub fn virtual_files(&self) -> Arc<HashMap<String, String>> {
        Arc::clone(&self.virtual_files)
    }
}

/// Production renderer. Owns the [`TemplateStore`] (via `Arc` so the
/// same parsed AST can be shared across threads) plus a private
/// [`BufferRenderer`] for the include cache.
pub struct ComponentRenderer {
    store: Arc<TemplateStore>,
    renderer: BufferRenderer,
}

impl ComponentRenderer {
    /// Build a renderer over a parsed store. The store is taken by
    /// `Arc` so applications can build a single store and fan it
    /// out to multiple renderers (one per thread, one per Pantry
    /// ingredient, etc.) without reparsing.
    pub fn new(store: Arc<TemplateStore>) -> Self {
        Self {
            store,
            renderer: BufferRenderer::new(),
        }
    }

    /// Render a component into a caller-owned [`Buffer`]. The
    /// pipeline is the brief-mandated sequence:
    ///
    /// 1. Resolve the `ComponentDef` (missing sections return
    ///    [`ComponentError::MissingComponent`]).
    /// 2. Clone the supplied context, set `base_dir = "templates"`,
    ///    install the store's virtual files, set `w` / `h` /
    ///    `viewport_width` / `viewport_height` from `area`.
    /// 3. Delegate to the upstream
    ///    [`BufferRenderer::render_component`].
    /// 4. Apply [`apply_profile`] to the whole buffer.
    pub fn render(
        &mut self,
        template: TemplateRef,
        ctx: &TemplateContext,
        _palette: TerminalPalette,
        profile: TerminalProfile,
        buf: &mut Buffer,
        area: Rect,
    ) -> Result<(), ComponentError> {
        // (1) Resolve the AST node up front so missing sections are
        //     surfaced before the upstream renderer allocates.
        let component: &ComponentDef = self.store.component(template)?;
        if area.is_empty() {
            return Ok(());
        }

        // (2) Clone the caller context and install the embedded
        //     virtual files. The clone is shallow on `vars` and
        //     `slot`; we replace `base_dir` and `virtual_files` with
        //     fresh values so a render never mutates the caller's
        //     context.
        let mut render_ctx = ctx.clone();
        render_ctx.base_dir = Some(PathBuf::from("templates"));
        render_ctx.virtual_files = self.store.virtual_files();
        render_ctx.set("w", area.width as i64);
        render_ctx.set("h", area.height as i64);
        render_ctx.set("viewport_width", area.width as i64);
        render_ctx.set("viewport_height", area.height as i64);

        // (3) Paint into the caller-owned buffer. The upstream
        //     renderer reads from `self.renderer`'s include cache
        //     for transitive `include` directives, so repeated
        //     renders of the same component hit the cache (see
        //     test 4 in `tests/component_renderer.rs`).
        self.renderer
            .render_component(component, &render_ctx, buf, area)
            .map_err(|source| ComponentError::Render {
                file: template.file,
                section: template.section,
                source,
            })?;

        // (4) Apply the terminal profile last. `apply_profile`
        //     walks every cell in the whole buffer, which is what
        //     the brief mandates; the caller's area-isolation
        //     contract (test 5) is preserved by the fact that
        //     unrendered cells are still the default `Reset` /
        //     empty-symbol state.
        apply_profile(buf, profile);
        Ok(())
    }

    /// Forward to the underlying [`BufferRenderer::cache_stats`].
    /// Useful for diagnostics and for the cache-hit test in
    /// `tests/component_renderer.rs`.
    pub fn cache_stats(&self) -> RenderCacheStats {
        self.renderer.cache_stats()
    }
}
