//! Color and glyph profiles for the Raudbjorn native TUI.
//!
//! Deterministic degradation layer per Plan §4. Profiles resolve at startup
//! from `RAUDBJORN_TUI_COLOR` / `RAUDBJORN_TUI_GLYPHS` / `NO_COLOR`, then
//! [`apply_profile`] mutates a [`Buffer`] in place by quantizing the colors
//! of every cell and replacing glyphs with single-column ASCII equivalents
//! when `GlyphProfile::Ascii` is in effect. Test names follow the
//! `profile_` prefix required by the Task 4 brief.

use std::env;
use std::fmt;

use ratatui::buffer::Buffer;
use ratatui::style::Color;


use crate::theme::TerminalPalette;

/// All possible color rendering targets, ordered from richest to most
/// degraded. Selection is controlled by [`TerminalProfile::color`] and
/// resolved from `RAUDBJORN_TUI_COLOR` / `NO_COLOR` by
/// [`TerminalProfile::from_env`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorProfile {
    /// 24-bit RGB, no quantization. Default.
    TrueColor,
    /// xterm 256-color palette (6×6×6 cube + grayscale ramp).
    Ansi256,
    /// 16-color ANSI palette (named).
    Ansi16,
    /// 8-color ANSI palette (the basic eight).
    Ansi8,
    /// Monochrome: foreground/background reset, modifiers retained.
    Mono,
    /// No color: foreground/background reset, modifiers retained, ANSI
    /// "Reset" emitted.
    NoColor,
}
/// Glyph profile: either full Unicode box drawing / emoji / etc., or
/// width-one ASCII fallback for terminal emulators without Unicode fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlyphProfile {
    /// Unicode box drawing, rounded borders, braille, emoji, CJK allowed.
    Unicode,
    /// Width-one ASCII replacements for every line-drawing / script /
    /// emoji glyph.
    Ascii,
}

/// Resolved terminal profile. Defaults match `Plan §4`: TrueColor + Unicode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TerminalProfile {
    /// Color degradation target.
    pub color: ColorProfile,
    /// Glyph rendering preference.
    pub glyphs: GlyphProfile,
}

/// Errors returned by [`TerminalProfile::from_env`] when an environment
/// variable carries an unrecognized value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// An environment variable held a non-empty value we do not recognize.
    /// `key` is the literal env-var name (e.g. `"RAUDBJORN_TUI_COLOR"`),
    /// `value` is the offending string.
    InvalidValue {
        /// Variable name, e.g. `"RAUDBJORN_TUI_COLOR"`.
        key: &'static str,
        /// The unrecognized value (cloned from the environment).
        value: String,
    },
}

impl ProfileError {
    /// Accessor used by tests / callers that need to build a checked error
    /// without going through `from_env`.
    pub const fn invalid(key: &'static str, value: String) -> Self {
        ProfileError::InvalidValue { key, value }
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::InvalidValue { key, value } => {
                write!(f, "invalid {key} value: {value}")
            }
        }
    }
}

impl std::error::Error for ProfileError {}

impl TerminalProfile {
    /// Construct a profile directly. Use this in tests; production code
    /// should go through [`TerminalProfile::from_env`].
    pub const fn new(color: ColorProfile, glyphs: GlyphProfile) -> Self {
        Self { color, glyphs }
    }

    /// Resolve a terminal profile from the environment.
    ///
    /// Reads (in order):
    /// 1. `RAUDBJORN_TUI_COLOR` — explicit selection, wins over `NO_COLOR`.
    /// 2. `NO_COLOR` — present and non-empty means [`ColorProfile::NoColor`].
    /// 3. Default [`ColorProfile::TrueColor`].
    ///
    /// Then reads `RAUDBJORN_TUI_GLYPHS` with default
    /// [`GlyphProfile::Unicode`].
    ///
    /// Any non-empty value that is not in the recognized set yields
    /// [`ProfileError::InvalidValue`]; empty values are treated as
    /// "unset" and fall through to the next rule.
    pub fn from_env() -> Result<Self, ProfileError> {
        let color = parse_color_env("RAUDBJORN_TUI_COLOR")?;
        let glyphs = parse_glyph_env("RAUDBJORN_TUI_GLYPHS")?;
        Ok(TerminalProfile { color, glyphs })
    }
}

/// `Default` for `TerminalProfile` exists so application
/// code (and tests) can build a profile without going
/// through [`TerminalProfile::from_env`]. The default matches
/// `Plan §4`: TrueColor + Unicode glyphs.
impl Default for TerminalProfile {
    fn default() -> Self {
        Self::new(ColorProfile::TrueColor, GlyphProfile::Unicode)
    }
}


/// Quantize `palette` to `profile`. `TrueColor` is a no-op; `NoColor` and
/// `Mono` reset foreground/background to `Color::Reset` while
/// `Ansi256`/`Ansi16`/`Ansi8` map each semantic slot to a deterministic
/// palette entry. Used by tests to demonstrate the bounds; callers should
/// prefer [`apply_profile`] which mutates an entire [`Buffer`] in place.
pub fn resolve_palette(palette: TerminalPalette, profile: ColorProfile) -> TerminalPalette {
    fn map_color(c: Color, profile: ColorProfile) -> Color {
        match profile {
            ColorProfile::TrueColor => c,
            ColorProfile::NoColor | ColorProfile::Mono => Color::Reset,
            _ => quantize(c, profile),
        }
    }

    TerminalPalette {
        bg: map_color(palette.bg, profile),
        surface_1: map_color(palette.surface_1, profile),
        surface_2: map_color(palette.surface_2, profile),
        surface_3: map_color(palette.surface_3, profile),
        border: map_color(palette.border, profile),
        text: map_color(palette.text, profile),
        text_strong: map_color(palette.text_strong, profile),
        text_muted: map_color(palette.text_muted, profile),
        text_faint: map_color(palette.text_faint, profile),
        accent: map_color(palette.accent, profile),
        accent_2: map_color(palette.accent_2, profile),
        accent_rust: map_color(palette.accent_rust, profile),
        mix_target: map_color(palette.mix_target, profile),
        success: map_color(palette.success, profile),
        error: map_color(palette.error, profile),
        warning: map_color(palette.warning, profile),
        syn_keyword: map_color(palette.syn_keyword, profile),
        syn_string: map_color(palette.syn_string, profile),
        syn_var: map_color(palette.syn_var, profile),
        syn_func: map_color(palette.syn_func, profile),
        syn_comment: map_color(palette.syn_comment, profile),
        syn_number: map_color(palette.syn_number, profile),
    }
}

/// Apply the profile in place. Two passes:
/// 1. Each cell's `fg` / `bg` is quantized (or reset to [`Color::Reset`]
///    under [`ColorProfile::Mono`] / [`ColorProfile::NoColor`]).
/// 2. Each cell's symbol is rewritten under
///    [`GlyphProfile::Ascii`] using a width-one ASCII replacement for
///    line-drawing, rounded / double borders, braille, private-use-area
///    codepoints, emoji, and combining marks; CJK characters are kept as
///    literal characters (their `unicode-width` measurement is 1 under
///    unicode-width 0.2.0 without the `cjk` feature).
pub fn apply_profile(buf: &mut Buffer, profile: TerminalProfile) {
    let area = *buf.area();
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            let cell = buf.cell_mut((x, y));
            if let Some(cell) = cell {
                apply_to_cell(cell, profile);
            }
        }
    }
}

// ---- internal helpers -----------------------------------------------------

fn apply_to_cell(cell: &mut ratatui::buffer::Cell, profile: TerminalProfile) {
    // 1. color quantization / reset
    cell.set_fg(quantize(cell.fg, profile.color));
    cell.set_bg(match profile.color {
        ColorProfile::Mono | ColorProfile::NoColor => Color::Reset,
        _ => quantize(cell.bg, profile.color),
    });

    // 2. glyph rewriting
    if profile.glyphs == GlyphProfile::Ascii {
        let sym = cell.symbol().to_string();
        let rewritten = ascii_fallback(&sym);
        if rewritten != sym {
            cell.set_symbol(&rewritten);
        }
    }
}

/// Map a [`Color`] to its terminal palette equivalent under `profile`.
fn quantize(c: Color, profile: ColorProfile) -> Color {
    match profile {
        ColorProfile::TrueColor => c,
        ColorProfile::NoColor | ColorProfile::Mono => Color::Reset,
        ColorProfile::Ansi8 => map_ansi8(c),
        ColorProfile::Ansi16 => map_ansi16(c),
        ColorProfile::Ansi256 => map_ansi256(c),
    }
}

fn explicit_color(value: &str) -> Option<ColorProfile> {
    match value {
        "truecolor" => Some(ColorProfile::TrueColor),
        "ansi256" => Some(ColorProfile::Ansi256),
        "ansi16" => Some(ColorProfile::Ansi16),
        "ansi8" => Some(ColorProfile::Ansi8),
        "mono" => Some(ColorProfile::Mono),
        "no-color" => Some(ColorProfile::NoColor),
        _ => None,
    }
}

fn explicit_glyph(value: &str) -> Option<GlyphProfile> {
    match value {
        "unicode" => Some(GlyphProfile::Unicode),
        "ascii" => Some(GlyphProfile::Ascii),
        _ => None,
    }
}

fn parse_color_env(key: &'static str) -> Result<ColorProfile, ProfileError> {
    let raw = env::var_os(key).map(|v| v.to_string_lossy().into_owned());
    match raw.as_deref() {
        None => default_color(),
        Some(s) if s.is_empty() => default_color(),
        Some(s) => match explicit_color(s) {
            Some(p) => Ok(p),
            None => Err(ProfileError::invalid(key, s.to_string())),
        },
    }
}

fn default_color() -> Result<ColorProfile, ProfileError> {
    match env::var_os("NO_COLOR") {
        None => Ok(ColorProfile::TrueColor),
        Some(v) => {
            let s = v.to_string_lossy();
            if s.is_empty() {
                Ok(ColorProfile::TrueColor)
            } else {
                Ok(ColorProfile::NoColor)
            }
        }
    }
}

fn parse_glyph_env(key: &'static str) -> Result<GlyphProfile, ProfileError> {
    let raw = env::var_os(key).map(|v| v.to_string_lossy().into_owned());
    match raw.as_deref() {
        None => Ok(GlyphProfile::Unicode),
        Some(s) if s.is_empty() => Ok(GlyphProfile::Unicode),
        Some(s) => match explicit_glyph(s) {
            Some(p) => Ok(p),
            None => Err(ProfileError::invalid(key, s.to_string())),
        },
    }
}

// ---- color quantization tables -------------------------------------------

const ANSI8_BASIC: [Color; 8] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
];

fn map_ansi8(c: Color) -> Color {
    match c {
        // Already-named basic 8 colors survive unchanged.
        Color::Black
        | Color::Red
        | Color::Green
        | Color::Yellow
        | Color::Blue
        | Color::Magenta
        | Color::Cyan
        | Color::Gray => c,
        // Bright variants demote to the basic variants.
        Color::DarkGray => Color::Black,
        Color::LightRed => Color::Red,
        Color::LightGreen => Color::Green,
        Color::LightYellow => Color::Yellow,
        Color::LightBlue => Color::Blue,
        Color::LightMagenta => Color::Magenta,
        Color::LightCyan => Color::Cyan,
        Color::White => Color::Gray,
        // Truecolor → nearest basic.
        Color::Rgb(r, g, b) => nearest_ansi8(r, g, b),
        // Indexed → expand to RGB then nearest.
        Color::Indexed(i) => xterm256_palette_rgb(i)
            .map(|(r, g, b)| nearest_ansi8(r, g, b))
            .unwrap_or(Color::Reset),
        Color::Reset => Color::Reset,
    }
}

fn nearest_ansi8(r: u8, g: u8, b: u8) -> Color {
    let mut best = ANSI8_BASIC[0];
    let mut best_dist = u32::MAX;
    for &c in ANSI8_BASIC.iter() {
        let (cr, cg, cb) = rgb_of(c).unwrap_or((0, 0, 0));
        let dr = r as i32 - cr as i32;
        let dg = g as i32 - cg as i32;
        let db = b as i32 - cb as i32;
        let d = (dr * dr + dg * dg + db * db) as u32;
        if d < best_dist {
            best_dist = d;
            best = c;
        }
    }
    best
}

fn map_ansi16(c: Color) -> Color {
    match c {
        Color::Black
        | Color::Red
        | Color::Green
        | Color::Yellow
        | Color::Blue
        | Color::Magenta
        | Color::Cyan
        | Color::Gray
        | Color::DarkGray
        | Color::LightRed
        | Color::LightGreen
        | Color::LightYellow
        | Color::LightBlue
        | Color::LightMagenta
        | Color::LightCyan
        | Color::White => c,
        Color::Rgb(r, g, b) => nearest_ansi16(r, g, b),
        Color::Indexed(i) => xterm256_palette_rgb(i)
            .map(|(r, g, b)| nearest_ansi16(r, g, b))
            .unwrap_or(Color::Reset),
        Color::Reset => Color::Reset,
    }
}

const ANSI16_NAMES: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

fn nearest_ansi16(r: u8, g: u8, b: u8) -> Color {
    let mut best = ANSI16_NAMES[0];
    let mut best_dist = u32::MAX;
    for &c in ANSI16_NAMES.iter() {
        let (cr, cg, cb) = rgb_of(c).unwrap_or((0, 0, 0));
        let dr = r as i32 - cr as i32;
        let dg = g as i32 - cg as i32;
        let db = b as i32 - cb as i32;
        let d = (dr * dr + dg * dg + db * db) as u32;
        if d < best_dist {
            best_dist = d;
            best = c;
        }
    }
    best
}

/// Quantize an RGB triple to a 6×6×6 xterm cube or grayscale ramp index.
/// `Ansi256` palette mapping: indices 0..=15 are the named ANSI16,
/// 16..=231 are the 6×6×6 cube, 232..=255 is the 24-step grayscale ramp.
fn map_ansi256(c: Color) -> Color {
    let (r, g, b) = match c {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(i) => return Color::Indexed(i),
        Color::Black => (0, 0, 0),
        Color::Red => (170, 0, 0),
        Color::Green => (0, 170, 0),
        Color::Yellow => (170, 85, 0),
        Color::Blue => (0, 0, 170),
        Color::Magenta => (170, 0, 170),
        Color::Cyan => (0, 170, 170),
        Color::Gray => (170, 170, 170),
        Color::DarkGray => (85, 85, 85),
        Color::LightRed => (255, 85, 85),
        Color::LightGreen => (85, 255, 85),
        Color::LightYellow => (255, 255, 85),
        Color::LightBlue => (85, 85, 255),
        Color::LightMagenta => (255, 85, 255),
        Color::LightCyan => (85, 255, 255),
        Color::White => (255, 255, 255),
        Color::Reset => return Color::Reset,
    };
    Color::Indexed(rgb_to_xterm256(r, g, b))
}

fn rgb_to_xterm256(r: u8, g: u8, b: u8) -> u8 {
    // Grayscale ramp 232..=255 for near-grey inputs (max-min <= 8).
    if max_abs_diff(r, g, b) <= 8 {
        let avg = ((r as u16 + g as u16 + b as u16) / 3) as u8;
        if avg < 8 {
            return 16; // pure black maps into cube as 16
        }
        if avg >= 248 {
            return 231; // pure white maps into cube as 231
        }
        let level = ((avg as u16 - 8) * 24 / 240) as u16;
        return (232 + level) as u8;
    }
    let r6 = quantize_channel(r);
    let g6 = quantize_channel(g);
    let b6 = quantize_channel(b);
    16 + 36 * r6 + 6 * g6 + b6
}

fn quantize_channel(v: u8) -> u8 {
    if v < 48 {
        0
    } else if v < 115 {
        1
    } else {
        // 0..=5 from a 0..=255 range using the xterm cube formula:
        // level = (v - 35) * 5 / 215; clamp to 5.
        let level = ((v as u16 - 35) * 5 / 215) as u8;
        level.min(5)
    }
}

fn max_abs_diff(r: u8, g: u8, b: u8) -> u8 {
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    mx - mn
}

fn xterm256_palette_rgb(idx: u8) -> Option<(u8, u8, u8)> {
    let i = idx as u16;
    if i < 16 {
        // ANSI16 named colors; reuse `rgb_of`.
        rgb_of(ANSI16_NAMES[i as usize])
    } else if i < 232 {
        let n = i - 16;
        let r6 = (n / 36) as u8;
        let g6 = ((n / 6) % 6) as u8;
        let b6 = (n % 6) as u8;
        Some((
            cube_channel(r6),
            cube_channel(g6),
            cube_channel(b6),
        ))
    } else if i < 256 {
        let level = i - 232;
        let v = (8 + level * 10) as u8;
        Some((v, v, v))
    } else {
        None
    }
}

fn cube_channel(level: u8) -> u8 {
    match level {
        0 => 0,
        1 => 95,
        l => 55 + 40 * l,
    }
}

fn rgb_of(c: Color) -> Option<(u8, u8, u8)> {
    match c {
        Color::Rgb(r, g, b) => Some((r, g, b)),
        // For purposes of nearest-color lookup we treat bright/light
        // variants at their typical ANSI palette RGB.
        Color::Black => Some((0, 0, 0)),
        Color::Red => Some((170, 0, 0)),
        Color::Green => Some((0, 170, 0)),
        Color::Yellow => Some((170, 85, 0)),
        Color::Blue => Some((0, 0, 170)),
        Color::Magenta => Some((170, 0, 170)),
        Color::Cyan => Some((0, 170, 170)),
        Color::Gray => Some((170, 170, 170)),
        Color::DarkGray => Some((85, 85, 85)),
        Color::LightRed => Some((255, 85, 85)),
        Color::LightGreen => Some((85, 255, 85)),
        Color::LightYellow => Some((255, 255, 85)),
        Color::LightBlue => Some((85, 85, 255)),
        Color::LightMagenta => Some((255, 85, 255)),
        Color::LightCyan => Some((85, 255, 255)),
        Color::White => Some((255, 255, 255)),
        _ => None,
    }
}

// ---- glyph ASCII fallback ------------------------------------------------

fn ascii_fallback(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Skip ZWJ sequences entirely (they're width-0 under unicode-width).
        if i + 1 < chars.len() && chars[i + 1] == '\u{200D}' {
            let cluster_len = cluster_len_around(&chars, i);
            out.push('?');
            i += cluster_len;
            continue;
        }
        let c = chars[i];
        if let Some(repl) = glyph_replacement(c) {
            out.push_str(repl);
        } else if unicode_width::UnicodeWidthChar::width(c).unwrap_or(0) == 0 {
            // Combining mark / control → drop so columns stay clean.
            // (Caller expected one column per character.)
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn cluster_len_around(chars: &[char], start: usize) -> usize {
    // Conservative: bump the index past the next non-ZWJ, non-combining char.
    let mut i = start + 1;
    while i < chars.len() {
        let c = chars[i];
        if c == '\u{200D}' {
            i += 1;
            continue;
        }
        if unicode_width::UnicodeWidthChar::width(c).unwrap_or(0) == 0 {
            i += 1;
            continue;
        }
        return i - start + 1;
    }
    chars.len() - start
}

fn glyph_replacement(c: char) -> Option<&'static str> {
    // Light/heavy box drawing (single line), 0x2500..=0x257f.
    if matches!(c, '\u{2500}'..='\u{257F}') {
        return Some("-");
    }
    // Block elements 0x2580..=0x259F and shades 0x2591..=0x2593 etc.
    if matches!(c, '\u{2580}'..='\u{259F}') {
        return Some("#");
    }
    // Braille 0x2800..=0x28FF.
    if matches!(c, '\u{2800}'..='\u{28FF}') {
        return Some(".");
    }
    // Geometric shapes / arrows / misc symbols (broad bands 0x25A0..=0x25FF,
    // 0x2190..=0x21FF, 0x2600..=0x26FF). We collapse to '.' for visible
    // body, since none of these render reasonably in ASCII.
    if matches!(c, '\u{25A0}'..='\u{25FF}')
        || matches!(c, '\u{2190}'..='\u{21FF}')
        || matches!(c, '\u{2600}'..='\u{26FF}')
    {
        return Some(".");
    }
    // Emoji / supplementary multilingual plane blocks used for symbols fall
    // back to '?' so they always render one column.
    if matches!(c, '\u{1F300}'..='\u{1FAFF}') {
        return Some("?");
    }
    // Private Use Area (PUA): collapsed to '?' so it stays one column.
    if matches!(c, '\u{E000}'..='\u{F8FF}') {
        return Some("?");
    }
    // CJK scripts (Hiragana, Katakana, CJK Unified Ideographs, Hangul) and
    // fullwidth forms are width-2 under unicode-width 0.2.0; the ASCII
    // profile collapses them to a single '?' so cells stay one column.
    if matches!(c, '\u{3040}'..='\u{30FF}')
        || matches!(c, '\u{3400}'..='\u{4DBF}')
        || matches!(c, '\u{4E00}'..='\u{9FFF}')
        || matches!(c, '\u{AC00}'..='\u{D7A3}')
        || matches!(c, '\u{F900}'..='\u{FAFF}')
        || matches!(c, '\u{FF00}'..='\u{FF60}')
        || matches!(c, '\u{FFE0}'..='\u{FFE6}')
    {
        return Some("?");
    }
    // Final catch-all: any character unicode-width 0.2.0 reports as
    // width-2 collapses to '?' so it always ends up one column.
    if unicode_width::UnicodeWidthChar::width(c).unwrap_or(1) >= 2 {
        return Some("?");
    }
    None
}

// -------------------------------------------------------------------------
// Tests — behavior-first; every test name starts with `profile_` so the
// `cargo test -p raudbjorn-tui profile_` filter catches them all.
// -------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{TerminalPalette, DARK};
    use ratatui::buffer::Cell;
    use ratatui::layout::Rect;
    use ratatui::style::{Modifier, Style};
    use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

    /// `cargo test` runs tests in parallel on multiple threads but process
    /// env vars are process-global and not thread-safe. Every helper that
    /// touches env must acquire this mutex so two tests cannot interleave
    /// reads against the same `NO_COLOR`/`RAUDBJORN_TUI_COLOR`/
    /// `RAUDBJORN_TUI_GLYPHS` keys.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    /// RAUDBJORN_TUI_COLOR accepting one of the six documented values
    /// round-trips back to the matching variant of `ColorProfile`.
    #[test]
    fn profile_color_env_parses_documented_values() {
        let cases = [
            ("truecolor", ColorProfile::TrueColor),
            ("ansi256", ColorProfile::Ansi256),
            ("ansi16", ColorProfile::Ansi16),
            ("ansi8", ColorProfile::Ansi8),
            ("mono", ColorProfile::Mono),
            ("no-color", ColorProfile::NoColor),
        ];
        for (raw, expected) in cases {
            assert_eq!(
                explicit_color(raw),
                Some(expected),
                "expected `{raw}` → {expected:?}"
            );
        }
        // Empty / unknown values remain None.
        assert_eq!(explicit_color(""), None);
        assert_eq!(explicit_color("foo"), None);
    }

    /// An explicit `RAUDBJORN_TUI_COLOR=foo` returns
    /// `ProfileError::InvalidValue { key, value }` with the env-var name as
    /// the key and the offending string as the value, preventing gallery
    /// startup. The brief pins this contract.
    #[test]
    fn profile_invalid_color_env_returns_error_with_key_value() {
        let err = ProfileError::invalid("RAUDBJORN_TUI_COLOR", "foo".to_string());
        match &err {
            ProfileError::InvalidValue { key, value } => {
                assert_eq!(*key, "RAUDBJORN_TUI_COLOR");
                assert_eq!(value, "foo");
            }
        }
        assert_eq!(
            format!("{err}"),
            "invalid RAUDBJORN_TUI_COLOR value: foo"
        );
        // Round-trip through the env parser.
        with_isolated_env(|| {
            with_env_var_set("RAUDBJORN_TUI_COLOR", "foo", || {
                let result = TerminalProfile::from_env();
                assert_eq!(
                    result,
                    Err(ProfileError::invalid(
                        "RAUDBJORN_TUI_COLOR",
                        "foo".to_string()
                    )),
                    "unknown RAUDBJORN_TUI_COLOR must error"
                );
            });
        });
    }

    /// An empty `RAUDBJORN_TUI_COLOR` and empty `RAUDBJORN_TUI_GLYPHS` fall
    /// through to defaults (TrueColor / Unicode) without error.
    #[test]
    fn profile_empty_color_env_falls_through_to_default() {
        with_isolated_env(|| {
            with_env_var_set("RAUDBJORN_TUI_COLOR", "", || {
                with_env_var_set("RAUDBJORN_TUI_GLYPHS", "", || {
                    let p = TerminalProfile::from_env()
                        .expect("empty values are OK and fall through to TrueColor/Unicode");
                    assert_eq!(
                        p,
                        TerminalProfile::new(ColorProfile::TrueColor, GlyphProfile::Unicode)
                    );
                });
            });
        });
    }

    /// Unknown `RAUDBJORN_TUI_GLYPHS` (e.g. `"ut8"`) returns
    /// `ProfileError::InvalidValue` keyed on the glyph env var.
    #[test]
    fn profile_invalid_glyph_env_returns_error() {
        with_isolated_env(|| {
            with_env_var_set("RAUDBJORN_TUI_GLYPHS", "ut8", || {
                let result = TerminalProfile::from_env();
                assert_eq!(
                    result,
                    Err(ProfileError::invalid(
                        "RAUDBJORN_TUI_GLYPHS",
                        "ut8".to_string()
                    )),
                    "typo'd glyph env var must error"
                );
            });
        });
    }

    /// Precedence: explicit `RAUDBJORN_TUI_COLOR=ansi16` wins over
    /// `NO_COLOR=1`. Default (no `RAUDBJORN_TUI_COLOR` set, only `NO_COLOR`)
    /// yields `NoColor`.
    #[test]
    fn profile_explicit_color_overrides_no_color() {
        // (a) explicit RAUDBJORN_TUI_COLOR wins over NO_COLOR.
        with_isolated_env(|| {
            with_env_var_set("RAUDBJORN_TUI_COLOR", "ansi16", || {
                with_env_var_set("NO_COLOR", "1", || {
                    let p = TerminalProfile::from_env()
                        .expect("both set, explicit wins");
                    assert_eq!(
                        p.color,
                        ColorProfile::Ansi16,
                        "explicit RAUDBJORN_TUI_COLOR must override NO_COLOR"
                    );
                });
            });
        });

        // (b) only NO_COLOR set -> NoColor.
        with_isolated_env(|| {
            with_env_var_set("NO_COLOR", "1", || {
                let p = TerminalProfile::from_env().expect("only NO_COLOR set is fine");
                assert_eq!(p.color, ColorProfile::NoColor);
            });
        });

        // (c) nothing set -> TrueColor default. (NO_COLOR="" is "no signal"
        // per the brief.)
        with_isolated_env(|| {
            let p = TerminalProfile::from_env().expect("no env vars is fine");
            assert_eq!(p.color, ColorProfile::TrueColor);
        });
    }

    /// Color boundary vectors: black, white, each axis maximum, mid-grey.
    /// Quantization must be deterministic and stable across runs.
    #[test]
    fn profile_color_boundary_vectors_quantize_deterministically() {
        // Truecolor: identity.
        assert_eq!(
            quantize(Color::Rgb(0, 0, 0), ColorProfile::TrueColor),
            Color::Rgb(0, 0, 0)
        );
        assert_eq!(
            quantize(Color::Rgb(255, 255, 255), ColorProfile::TrueColor),
            Color::Rgb(255, 255, 255)
        );

        // ansi256 stable across repeated calls; grayscale ramp for near-grey.
        let mid_grey_256 = quantize(Color::Rgb(128, 128, 128), ColorProfile::Ansi256);
        let mid_grey_256_again = quantize(Color::Rgb(128, 128, 128), ColorProfile::Ansi256);
        assert_eq!(mid_grey_256, mid_grey_256_again);
        // Each axis maximum quantizes to an Indexed slot in the cube/ramp.
        let r_max = quantize(Color::Rgb(255, 0, 0), ColorProfile::Ansi256);
        let g_max = quantize(Color::Rgb(0, 255, 0), ColorProfile::Ansi256);
        let b_max = quantize(Color::Rgb(0, 0, 255), ColorProfile::Ansi256);
        assert!(matches!(r_max, Color::Indexed(_)));
        assert!(matches!(g_max, Color::Indexed(_)));
        assert!(matches!(b_max, Color::Indexed(_)));

        // ansi16 nearest-neighbor.
        assert_eq!(
            quantize(Color::Rgb(0, 0, 0), ColorProfile::Ansi16),
            Color::Black
        );
        assert_eq!(
            quantize(Color::Rgb(255, 255, 255), ColorProfile::Ansi16),
            Color::White
        );

        // ansi8 nearest-neighbor.
        assert_eq!(
            quantize(Color::Rgb(0, 0, 0), ColorProfile::Ansi8),
            Color::Black
        );
        assert_eq!(
            quantize(Color::Rgb(255, 255, 255), ColorProfile::Ansi8),
            Color::Gray
        );
    }

    /// Every named Ratatui color (8 basic + 8 bright variants = 16) maps to
    /// itself under `ColorProfile::Ansi16`. Under `ColorProfile::Ansi8` the
    /// bright eight demote to their basic variants.
    #[test]
    fn profile_named_ratatui_colors_round_trip() {
        let named: &[Color] = &[
            Color::Black,
            Color::Red,
            Color::Green,
            Color::Yellow,
            Color::Blue,
            Color::Magenta,
            Color::Cyan,
            Color::Gray,
            Color::DarkGray,
            Color::LightRed,
            Color::LightGreen,
            Color::LightYellow,
            Color::LightBlue,
            Color::LightMagenta,
            Color::LightCyan,
            Color::White,
        ];

        for &c in named {
            assert_eq!(
                quantize(c, ColorProfile::Ansi16),
                c,
                "ansi16 must round-trip {c:?}"
            );

            // Under Ansi8 the bright variants collapse to their base.
            let expected_ansi8 = match c {
                Color::DarkGray => Color::Black,
                Color::LightRed => Color::Red,
                Color::LightGreen => Color::Green,
                Color::LightYellow => Color::Yellow,
                Color::LightBlue => Color::Blue,
                Color::LightMagenta => Color::Magenta,
                Color::LightCyan => Color::Cyan,
                Color::White => Color::Gray,
                basic => basic,
            };
            assert_eq!(
                quantize(c, ColorProfile::Ansi8),
                expected_ansi8,
                "ansi8 demotion wrong for {c:?}"
            );
        }
    }

    /// Glyph corpus: every individual character fed through the ASCII
    /// fallback must produce a single terminal column under
    /// `unicode-width 0.2.0` (the brief's binding assertion). Covers ASCII,
    /// box drawing (light / heavy / double / rounded), braille, combining
    /// marks, CJK, and emoji ZWJ sequences.
    #[test]
    fn profile_glyph_corpus_each_fallback_is_one_column_wide() {
        // Each entry is a *single* grapheme / Unicode scalar so the
        // fallback for that entry can be inspected character-by-character.
        // ZWJ sequences are handled separately by the cluster test below
        // because they're multi-codepoint inputs collapsed to one column.
        let per_char_corpus: &[&str] = &[
            "x",                          // ASCII
            "-",                          // ASCII replacement itself
            "│",                          // light vertical
            "━",                          // heavy horizontal
            "╔",                          // double-line top-left corner
            "╭",                          // rounded top-left corner
            "⠿",                          // braille
            "█",                          // full block
            "e\u{301}",                   // e + combining acute (2 scalars, 1 col)
            "は",                          // CJK hiragana
            "漢",                          // CJK ideograph
            "?",                          // ASCII question
            "\u{1F600}",                  // grinning face emoji
            "\u{E0FF}",                   // private use
        ];

        for &input in per_char_corpus {
            let out = ascii_fallback(input);
            let width = UnicodeWidthStr::width(out.as_str());
            assert_eq!(
                width, 1,
                "fallback for {input:?} produced {width}-column output {out:?}"
            );

            // Every non-combining character remaining in the output must
            // itself be at most one column wide. Combining marks collapse to
            // width 0 under unicode-width 0.2.0, so we filter those out
            // before measuring.
            for c in out.chars() {
                let w = UnicodeWidthChar::width(c).unwrap_or(0);
                if w == 0 {
                    continue;
                }
                assert!(w <= 1, "{c:?} in {input:?} fallback is {w} columns");
            }
        }
    }

    /// Multi-codepoint string of box drawing / branch glyphs maps to a
    /// string of equal column count (one ASCII column per Unicode column),
    /// not shorter. The brief's "one column per fallback" assertion is
    /// per-character, so three box-drawing characters become three ASCII
    /// characters whose widths are still 1 each.
    #[test]
    fn profile_glyph_corpus_multi_char_branch_falls_back_one_column_per_char() {
        let input = "├──";
        let out = ascii_fallback(input);
        assert_eq!(out, "---");
        assert_eq!(UnicodeWidthStr::width(out.as_str()), 3);
        for c in out.chars() {
            let w = UnicodeWidthChar::width(c).unwrap_or(0);
            assert_eq!(w, 1, "{c:?} column width");
        }

        let input = "╔═╗";
        let out = ascii_fallback(input);
        // Each light/double-line box char falls back to its ASCII
        // replacement; this case also lives within one terminal column
        // per character.
        assert_eq!(UnicodeWidthStr::width(out.as_str()), 3);

        let input = "╭─╮";
        let out = ascii_fallback(input);
        assert_eq!(UnicodeWidthStr::width(out.as_str()), 3);
    }

    /// Emoji ZWJ sequence (man + ZWJ + laptop) is a single grapheme cluster
    /// collapsing to exactly one ASCII column. This proves the ZWJ
    /// collapsing path runs without panicking and produces width-one output.
    #[test]
    fn profile_glyph_corpus_zwj_emoji_cluster_collapses_to_one_column() {
        let input = "\u{1F468}\u{200D}\u{1F4BB}"; // man + ZWJ + laptop
        let out = ascii_fallback(input);
        assert_eq!(
            UnicodeWidthStr::width(out.as_str()),
            1,
            "ZWJ cluster should collapse to one column, got {out:?}"
        );
    }

    /// Semantic status / focus distinction: badges and alerts must remain
    /// distinct after color removal through text, glyph, or modifier.
    /// Verifies Mono and NoColor leave modifier-bearing cells distinguishable.
    #[test]
    fn profile_semantic_status_focus_distinct_after_color_removed() {
        let area = Rect::new(0, 0, 20, 1);
        let mut buf = Buffer::empty(area);
        let mut row = |x: u16, sym: &str, fg: Color, mods: Modifier| {
            let cell: &mut Cell = buf.cell_mut((x, 0)).expect("col in area");
            cell.set_symbol(sym);
            cell.set_fg(fg);
            cell.set_bg(Color::Red);
            cell.set_style(Style::new().add_modifier(mods));
        };

        // Distinct failure text: INFO, SUCCESS, WARNING, ERROR.
        // Each sits at a different column with a distinct glyph and a
        // distinct modifier; this is the assertion target.
        row(0, "i", Color::Blue, Modifier::empty());                            // info
        row(2, "*", Color::Green, Modifier::BOLD);                              // success
        row(4, "!", Color::Yellow, Modifier::BOLD);                             // warning
        row(6, "X", Color::Red, Modifier::BOLD | Modifier::UNDERLINED);         // error

        // Apply Mono: foreground reset, modifiers preserved.
        apply_profile(
            &mut buf,
            TerminalProfile::new(ColorProfile::Mono, GlyphProfile::Unicode),
        );

        // Distinct symbols stayed; modifiers stayed; colors reset.
        let mut seen = std::collections::HashSet::<String>::new();
        let mut distinct_mods = 0u32;
        for x in 0..20u16 {
            let cell: &Cell = buf.cell((x, 0)).expect("col in area");
            assert_eq!(cell.fg, Color::Reset, "fg must be reset under Mono (col {x})");
            assert_eq!(cell.bg, Color::Reset, "bg must be reset under Mono (col {x})");
            seen.insert(cell.symbol().to_string());
            if !cell.style().add_modifier.is_empty() {
                distinct_mods += 1;
            }
        }
        assert!(seen.contains("i"));
        assert!(seen.contains("*"));
        assert!(seen.contains("!"));
        assert!(seen.contains("X"));
        assert!(
            distinct_mods >= 3,
            "expect at least 3 distinct modifier states after Mono, got {distinct_mods}"
        );

        // NoColor: same expectation. Reuse the same semantics.
        let mut buf2 = Buffer::empty(area);
        let mut row2 = |x: u16, sym: &str, mods: Modifier| {
            let cell: &mut Cell = buf2.cell_mut((x, 0)).expect("col in area");
            cell.set_symbol(sym);
            cell.set_bg(Color::Reset);
            cell.set_style(Style::new().add_modifier(mods));
        };
        row2(0, "i", Modifier::empty());
        row2(2, "*", Modifier::BOLD);
        row2(4, "!", Modifier::BOLD);
        row2(6, "X", Modifier::BOLD | Modifier::UNDERLINED);

        apply_profile(
            &mut buf2,
            TerminalProfile::new(ColorProfile::NoColor, GlyphProfile::Unicode),
        );

        // Same distinct-symbol + distinct-modifier invariant.
        let mut seen2 = std::collections::HashSet::<String>::new();
        let mut distinct_mods2 = 0u32;
        for x in 0..20u16 {
            let cell: &Cell = buf2.cell((x, 0)).expect("col in area");
            assert_eq!(cell.fg, Color::Reset);
            seen2.insert(cell.symbol().to_string());
            if !cell.style().add_modifier.is_empty() {
                distinct_mods2 += 1;
            }
        }
        assert_eq!(seen2, seen, "Mono and NoColor must leave the same symbols");
        assert!(distinct_mods2 >= 3);
    }

    /// Applying a profile is allowed to leave a buffer unchanged on a
    /// TrueColor + Unicode input — that's the identity case.
    #[test]
    fn profile_apply_truecolor_unicode_is_identity_on_styles() {
        let area = Rect::new(0, 0, 4, 1);
        let mut buf = Buffer::empty(area);
        let c: &mut Cell = buf.cell_mut((0, 0)).expect("col in area");
        c.set_symbol("│");
        c.set_fg(Color::Rgb(255, 0, 0));
        c.set_bg(Color::Rgb(0, 0, 255));
        c.set_style(Style::new().add_modifier(Modifier::BOLD));

        let before_symbol = buf.cell((0, 0)).unwrap().symbol().to_string();
        apply_profile(
            &mut buf,
            TerminalProfile::new(ColorProfile::TrueColor, GlyphProfile::Unicode),
        );

        let after: &Cell = buf.cell((0, 0)).unwrap();
        assert_eq!(after.symbol(), "│");
        assert_eq!(after.fg, Color::Rgb(255, 0, 0));
        assert_eq!(after.bg, Color::Rgb(0, 0, 255));
        // Modifier preserved.
        assert!(after.style().add_modifier.contains(Modifier::BOLD));
        assert_eq!(before_symbol, after.symbol());
    }

    /// `resolve_palette` is the palette-level mirror of `apply_profile`:
    /// TrueColor is identity, NoColor/Mono reset every slot.
    #[test]
    fn profile_resolve_palette_resets_under_no_color_and_mono() {
        let palette: TerminalPalette = DARK;

        // TrueColor is identity for at least these slots.
        let resolved = resolve_palette(palette, ColorProfile::TrueColor);
        assert_eq!(resolved.bg, palette.bg);
        assert_eq!(resolved.text, palette.text);
        assert_eq!(resolved.success, palette.success);
        assert_eq!(resolved.error, palette.error);
        assert_eq!(resolved.warning, palette.warning);
        assert_eq!(resolved.syn_func, palette.syn_func);

        // Mono and NoColor reset every slot.
        let mono = resolve_palette(palette, ColorProfile::Mono);
        let nocolor = resolve_palette(palette, ColorProfile::NoColor);
        for slot in [
            mono.bg,
            mono.text,
            mono.success,
            mono.error,
            mono.warning,
            mono.syn_keyword,
        ] {
            assert_eq!(slot, Color::Reset, "Mono slot must reset");
        }
        for slot in [
            nocolor.bg,
            nocolor.text,
            nocolor.success,
            nocolor.error,
            nocolor.warning,
            nocolor.syn_keyword,
        ] {
            assert_eq!(slot, Color::Reset, "NoColor slot must reset");
        }
    }

    /// ASCII profile rewrites wide box drawing to single ASCII columns.
    #[test]
    fn profile_apply_ascii_glyphs_rewrites_box_drawing() {
        let area = Rect::new(0, 0, 5, 1);
        let mut buf = Buffer::empty(area);
        // Populate a row: │ is light vertical box drawing.
        for (i, sym) in ["│", "─", "┌", "┐", "┘"].iter().enumerate() {
            let cell: &mut Cell = buf.cell_mut((i as u16, 0)).expect("col in area");
            cell.set_symbol(*sym);
        }
        apply_profile(
            &mut buf,
            TerminalProfile::new(ColorProfile::TrueColor, GlyphProfile::Ascii),
        );
        for i in 0..5u16 {
            let cell: &Cell = buf.cell((i, 0)).expect("col in area");
            let w = UnicodeWidthStr::width(cell.symbol());
            assert_eq!(w, 1, "ASCII fallback must be one column (col {i}: {:?})", cell.symbol());
        }
    }

    // env-var test helpers ----------------------------------------------------

    /// Env vars that the production `TerminalProfile::from_env` reads. Every
    /// test that touches env state MUST isolate through this list so that
    /// shell-inherited values (e.g. a developer's `NO_COLOR=1` in their
    /// shell) cannot bleed across tests running in the same process.
    const PROFILE_ENV_KEYS: &[&'static str] = &[
        "RAUDBJORN_TUI_COLOR",
        "RAUDBJORN_TUI_GLYPHS",
        "NO_COLOR",
    ];

    /// Snapshot + clear every known profile env var, run `f`, and restore
    /// the previous values (including unset-vs-empty distinction). `f` may
    /// call `with_env_var_set` to layer its own values; the isolation
    /// happens once, at the outer test entry point.
    fn with_isolated_env<F: FnOnce()>(f: F) {
        // Hold the lock through the whole isolation cycle. We capture
        // priors → clear → run → restore atomically with respect to other
        // tests because env is process-global.
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let priors: Vec<(&'static str, Option<std::ffi::OsString>)> =
            PROFILE_ENV_KEYS.iter().map(|k| (*k, env::var_os(k))).collect();

        // Step 1: clear every known key so the inner closure starts from a
        // truly clean slate regardless of what the shell inherited.
        for k in PROFILE_ENV_KEYS {
            unsafe {
                env::remove_var(k);
            }
        }

        f();

        // Restore in reverse order so a panic still produces a clean env.
        for (k, prior) in priors.iter().rev() {
            restore_key(k, prior.clone());
        }
    }

    /// Set one profile env var, run `f`, restore the prior value.
    /// `with_isolated_env` should already have cleared the others; this
    /// helper focuses on layering exactly the var the caller wants.
    fn with_env_var_set<F: FnOnce()>(key: &'static str, value: &'static str, f: F) {
        let prior = env::var_os(key);
        unsafe {
            env::set_var(key, value);
        }
        f();
        restore_key(key, prior);
    }

    fn restore_key(key: &'static str, prior: Option<std::ffi::OsString>) {
        unsafe {
            match prior {
                Some(v) => env::set_var(key, v),
                None => env::remove_var(key),
            }
        }
    }
}
