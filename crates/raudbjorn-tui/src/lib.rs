//! `raudbjorn-tui` — native Ratatui/Crepus counterpart to the
//! `@svnbjorn/design` component library.
//!
//! Stub workspace established by Task 2 of the plan. Downstream tasks
//! populate [`catalog`], [`component`], [`profile`], and [`theme`] with the
//! real typed story registry, the production Crepus component renderer,
//! explicit color/glyph profiles, and the DTCG-derived terminal palette.
//!
//! Pantry is gated behind the `pantry` feature; the default feature surface
//! must not depend on it.

pub mod catalog;
pub mod component;
pub mod pantry_loader;
pub mod profile;
pub mod theme;
