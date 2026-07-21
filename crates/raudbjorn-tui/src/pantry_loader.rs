//! Hand-rolled `pantry.toml` loader.
//!
//! This module is the deliberate non-use of
//! `tui_pantry::stylesheet::from_toml`. That function expects a
//! `[palette]` / `[colors.*]` / `[dark.*]/[light.*]` / `[typography]`
//! shape and either consumes or panics on it; our generated
//! `pantry.toml` uses `[colors.<role>]`, `[text_hierarchy.<role>]`,
//! and `[preview_backgrounds.<role>]` instead — verified incompatible
//! by direct reading of `tui-pantry 0.4.0` source at
//! `~/.cargo/registry/src/index.crates.io-*/tui-pantry-0.4.0/src/`
//! during Task 3. Calling `from_toml` on our file would silently
//! produce no stylesheet ingredients (or, in a future Pantry release,
//! panic on the missing sections), and the gallery launcher's typed
//! registry needs every swatch to be a real `Ingredient` we author
//! ourselves.
//!
//! Shape contract (matches `scripts/emitters/emit-pantry-toml.mjs`):
//!
//! ```toml
//! [config]
//! theme = "dark"
//! style_source = "raudbjorn_tui::theme"
//!
//! [colors.bg]
//! bg = "#191919"
//!
//! [text_hierarchy.text]
//! description = "Body text and standard content"
//! color = "#d4d4d4"
//!
//! [preview_backgrounds.bg]
//! description = "Terminal background"
//! color = "#191919"
//! ```
//!
//! Every section is optional as a whole, but if present, every
//! role-mapping entry must be a table with the expected inner key
//! (`<role> = "#hex"` for `colors.<role>`, `color` plus optional
//! `description` for `text_hierarchy.*` and `preview_backgrounds.*`).
//! The loader returns an error rather than guessing on any malformed
//! row, so the brief-mandated "single source of truth =
//! `pnpm run tokens`" drift test stays authoritative.

use ratatui::style::Color;
use thiserror::Error;
use toml::Table;

/// One row of any single-section table. The role name is the key
/// used in the Pantry sidebar (e.g. `bg`, `text`, `surface_1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PantrySwatch {
    pub role: String,
    pub color: Color,
}

/// One typography-level entry. Currently the renderer uses only the
/// color; the description is exposed so the Pantry adapter can
/// surface it in tooltips without growing the loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PantryTextLevel {
    pub name: String,
    pub description: String,
    pub color: Color,
}

/// Tokens loaded from one `pantry.toml`. All three fields are
/// independent `Vec`s keyed on the original TOML table names; an
/// absent `[config]` or absent section yields empty `Vec`s rather
/// than a hard error (the brief permits this for the loader but
/// forbids silent partial loads at the registry layer).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PantryTokens {
    pub swatches: Vec<PantrySwatch>,
    pub text_hierarchy: Vec<PantryTextLevel>,
    pub preview_backgrounds: Vec<PantryTextLevel>,
}

/// Loader errors. Variants describe where in the file the parser
/// gave up; they never leak internal `toml` line/column data so the
/// upstream `Cargo.lock` stays the only place where the parser
/// version appears.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PantryLoaderError {
    #[error("pantry.toml: not valid TOML: {message}")]
    InvalidToml { message: String },
    #[error("pantry.toml: section `{section}` is not a TOML table")]
    SectionNotTable { section: String },
    #[error("pantry.toml: [{section}.{name}] `{key}` is not a string")]
    NonStringValue {
        section: String,
        name: String,
        key: String,
    },
    #[error("pantry.toml: [{section}.{name}] `{key}` is not a valid hex color: `{value}`")]
    InvalidHex {
        section: String,
        name: String,
        key: String,
        value: String,
    },
    #[error("pantry.toml: [{section}.{name}] missing required key `{key}`")]
    MissingKey {
        section: String,
        name: String,
        key: String,
    },
    #[error("pantry.toml: [{section}.{name}] `{key}` is not a table")]
    ValueNotTable {
        section: String,
        name: String,
        key: String,
    },
}

/// Top-level entry point: read the file, return parsed tokens.
/// `path` is typically `CARGO_MANIFEST_DIR/pantry.toml`. Tests pass
/// arbitrary absolute paths.
pub fn load_from_path(path: impl AsRef<std::path::Path>) -> Result<PantryTokens, PantryLoaderError> {
    let raw = std::fs::read_to_string(path.as_ref()).map_err(|e| PantryLoaderError::InvalidToml {
        message: format!("read failed: {e}"),
    })?;
    load_from_str(&raw)
}

/// Parse the contents of a `pantry.toml` already in memory. Used by
/// tests for the round-trip, error-on-bad-hex, and error-on-missing-
/// section cases without touching the filesystem.
pub fn load_from_str(raw: &str) -> Result<PantryTokens, PantryLoaderError> {
    let table: Table = raw
        .parse::<Table>()
        .map_err(|e: toml::de::Error| PantryLoaderError::InvalidToml {
            message: e.to_string(),
        })?;

    let mut tokens = PantryTokens::default();
    if let Some(section) = table.get("colors") {
        tokens.swatches = parse_swatches(section, "colors")?;
    }
    if let Some(section) = table.get("text_hierarchy") {
        tokens.text_hierarchy = parse_text_levels(section, "text_hierarchy")?;
    }
    if let Some(section) = table.get("preview_backgrounds") {
        tokens.preview_backgrounds = parse_text_levels(section, "preview_backgrounds")?;
    }
    Ok(tokens)
}

// ---------------------------------------------------------------------------
// Internal parsers
// ---------------------------------------------------------------------------

/// Parse `[colors.<role>] <role> = "#hex"` rows into swatches.
/// Each child must be a `toml::Table` containing one string-valued
/// entry whose key matches the parent's section name and whose value
/// is a `#rrggbb` hex literal.
fn parse_swatches(
    section: &toml::Value,
    section_name: &str,
) -> Result<Vec<PantrySwatch>, PantryLoaderError> {
    let table = section
        .as_table()
        .ok_or_else(|| PantryLoaderError::SectionNotTable {
            section: section_name.to_owned(),
        })?;

    let mut out = Vec::with_capacity(table.len());
    for (role, group_val) in table {
        let group_table = group_val.as_table().ok_or_else(|| PantryLoaderError::ValueNotTable {
            section: section_name.to_owned(),
            name: role.clone(),
            key: "(group body)".to_owned(),
        })?;
        // The inner key MUST match the parent (the brief's shape
        // uses a self-named key, e.g. `[colors.bg] bg = "..."`).
        // If the inner key is absent we report a missing key, and
        // if it is present but wrong we report a non-string value.
        let value = group_table.get(role).ok_or_else(|| PantryLoaderError::MissingKey {
            section: section_name.to_owned(),
            name: role.clone(),
            key: role.clone(),
        })?;
        let hex = value.as_str().ok_or_else(|| PantryLoaderError::NonStringValue {
            section: section_name.to_owned(),
            name: role.clone(),
            key: role.clone(),
        })?;
        let color = parse_hex(hex).map_err(|_| PantryLoaderError::InvalidHex {
            section: section_name.to_owned(),
            name: role.clone(),
            key: role.clone(),
            value: hex.to_owned(),
        })?;
        out.push(PantrySwatch {
            role: role.clone(),
            color,
        });
    }
    // Stable order so tests can assert the iteration sequence.
    out.sort_by(|a, b| a.role.cmp(&b.role));
    Ok(out)
}

/// Parse `[text_hierarchy.<level>]` and `[preview_backgrounds.<level>]`
/// rows into typed text levels. `description` is optional; `color`
/// is mandatory and must be a hex string.
fn parse_text_levels(
    section: &toml::Value,
    section_name: &str,
) -> Result<Vec<PantryTextLevel>, PantryLoaderError> {
    let table = section
        .as_table()
        .ok_or_else(|| PantryLoaderError::SectionNotTable {
            section: section_name.to_owned(),
        })?;

    let mut out = Vec::with_capacity(table.len());
    for (name, level_val) in table {
        let level_table = level_val.as_table().ok_or_else(|| PantryLoaderError::ValueNotTable {
            section: section_name.to_owned(),
            name: name.clone(),
            key: "(level body)".to_owned(),
        })?;
        let color_str = level_table
            .get("color")
            .and_then(|v| v.as_str())
            .ok_or_else(|| PantryLoaderError::MissingKey {
                section: section_name.to_owned(),
                name: name.clone(),
                key: "color".to_owned(),
            })?;
        let color = parse_hex(color_str).map_err(|_| PantryLoaderError::InvalidHex {
            section: section_name.to_owned(),
            name: name.clone(),
            key: "color".to_owned(),
            value: color_str.to_owned(),
        })?;
        let description = level_table
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        out.push(PantryTextLevel {
            name: name.clone(),
            description,
            color,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Parse a `#rrggbb` (6-digit) hex color into a `Color::Rgb`. Three-
/// digit short form (`#fff`) and `#rrggbbaa` are rejected because
/// the brief's emitter only produces the canonical six-digit form;
/// a tolerance here would mask drift between the JS emitter and
/// the Rust parser.
fn parse_hex(hex: &str) -> Result<Color, ()> {
    let trimmed = hex.strip_prefix('#').ok_or(())?;
    if trimmed.len() != 6 {
        return Err(());
    }
    let r = u8::from_str_radix(&trimmed[0..2], 16).map_err(|_| ())?;
    let g = u8::from_str_radix(&trimmed[2..4], 16).map_err(|_| ())?;
    let b = u8::from_str_radix(&trimmed[4..6], 16).map_err(|_| ())?;
    Ok(Color::Rgb(r, g, b))
}

/// Public re-exports of the test bodies. The catalog test module
/// (`crate::catalog::tests`) trampolines into these so the test
/// names carry the `catalog_` prefix required by the brief's
/// `cargo test -p raudbjorn-tui catalog_` filter. Bodies also
/// keep their `#[test]` attributes so `cargo test` without the
/// filter still exercises them in isolation; the small
/// double-execution cost is accepted.
#[doc(hidden)]
pub mod test_exports {
    #[cfg(test)]
    use super::*;

    #[cfg(test)]
    const GOOD_TOML: &str = r##"
[config]
theme = "dark"
style_source = "raudbjorn_tui::theme"

[colors.bg]
bg = "#191919"

[colors.surface_1]
surface_1 = "#1e1e1e"

[colors.accent]
accent = "#4ec9b0"

[text_hierarchy.text]
description = "Body text and standard content"
color = "#d4d4d4"

[text_hierarchy.text_strong]
description = "Strong text for headings and primary values"
color = "#f5f5f5"

[preview_backgrounds.bg]
description = "Terminal background"
color = "#191919"
"##;

    #[test]
    pub fn pantry_loader_round_trip_known_string() {
        let tokens = load_from_str(GOOD_TOML).expect("good TOML must parse");
        // Sorted by role / name, so order is deterministic.
        assert_eq!(tokens.swatches.len(), 3);
        assert_eq!(tokens.swatches[0].role, "accent");
        assert_eq!(tokens.swatches[0].color, Color::Rgb(0x4e, 0xc9, 0xb0));
        assert_eq!(tokens.swatches[1].role, "bg");
        assert_eq!(tokens.swatches[1].color, Color::Rgb(0x19, 0x19, 0x19));
        assert_eq!(tokens.swatches[2].role, "surface_1");
        assert_eq!(tokens.swatches[2].color, Color::Rgb(0x1e, 0x1e, 0x1e));

        assert_eq!(tokens.text_hierarchy.len(), 2);
        assert_eq!(tokens.text_hierarchy[0].name, "text");
        assert_eq!(tokens.text_hierarchy[0].description, "Body text and standard content");
        assert_eq!(tokens.text_hierarchy[0].color, Color::Rgb(0xd4, 0xd4, 0xd4));

        assert_eq!(tokens.preview_backgrounds.len(), 1);
        assert_eq!(tokens.preview_backgrounds[0].name, "bg");
        assert_eq!(
            tokens.preview_backgrounds[0].description,
            "Terminal background"
        );
        assert_eq!(tokens.preview_backgrounds[0].color, Color::Rgb(0x19, 0x19, 0x19));
    }

    #[test]
    pub fn pantry_loader_error_on_bad_hex() {
        let bad = r#"
[colors.bg]
bg = "not-a-color"
"#;
        let err = load_from_str(bad).expect_err("non-hex value must fail");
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
    pub fn pantry_loader_error_on_short_hex() {
        // Brief mandates six-digit hex; three-digit short form is rejected.
        let bad = r##"
[colors.bg]
bg = "#fff"
"##;
        let err = load_from_str(bad).expect_err("short hex must fail");
        assert!(matches!(err, PantryLoaderError::InvalidHex { .. }));
    }

    #[test]
    pub fn pantry_loader_error_on_missing_color_key() {
        let bad = r#"
[text_hierarchy.text]
description = "no color key"
"#;
        let err = load_from_str(bad).expect_err("missing color must fail");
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
    pub fn pantry_loader_error_on_non_table_section() {
        let bad = r#"
colors = "this should be a table"
"#;
        let err = load_from_str(bad).expect_err("non-table section must fail");
        assert!(matches!(err, PantryLoaderError::SectionNotTable { section } if section == "colors"));
    }

    #[test]
    pub fn pantry_loader_empty_sections_are_ok() {
        // Real generated file may omit any of the three sections.
        let minimal = r#"
[config]
theme = "dark"
"#;
        let tokens = load_from_str(minimal).expect("minimal TOML must parse");
        assert!(tokens.swatches.is_empty());
        assert!(tokens.text_hierarchy.is_empty());
        assert!(tokens.preview_backgrounds.is_empty());
    }

    #[test]
    pub fn pantry_loader_error_on_invalid_toml_syntax() {
        let broken = "this is not = valid = toml";
        let err = load_from_str(broken).expect_err("broken TOML must fail");
        assert!(matches!(err, PantryLoaderError::InvalidToml { .. }));
    }

    #[test]
    pub fn pantry_loader_real_committed_file_parses() {
        // The generated `pantry.toml` ships in the repo root of the
        // raudbjorn-tui crate. Round-tripping it exercises the full
        // 22-color swatch list and every text-hierarchy and preview
        // background, mirroring what the Pantry adapter will see at
        // launch.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pantry.toml");
        let tokens = load_from_path(&path).expect("committed pantry.toml must parse");
        // All 22 semantic palette fields from TerminalPalette are
        // present in [colors]. The current list is bg, surface_1..3,
        // border, text, text_strong/muted/faint, accent, accent_2,
        // accent_rust, mix_target, success, error, warning, and
        // six syntax colors, totaling 22.
        assert!(
            tokens.swatches.len() >= 22,
            "expected at least 22 swatches, got {}",
            tokens.swatches.len()
        );
        // Exactly the four text-hierarchy entries (text, text_strong,
        // text_muted, text_faint) and exactly four preview
        // backgrounds (bg + three surfaces) are emitted by the
        // current generator.
        assert_eq!(tokens.text_hierarchy.len(), 4);
        assert_eq!(tokens.preview_backgrounds.len(), 4);
    }
}
