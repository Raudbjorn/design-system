use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalPalette {
    pub bg: Color,
    pub surface_1: Color,
    pub surface_2: Color,
    pub surface_3: Color,
    pub border: Color,
    pub text: Color,
    pub text_strong: Color,
    pub text_muted: Color,
    pub text_faint: Color,
    pub accent: Color,
    pub accent_2: Color,
    pub accent_rust: Color,
    pub mix_target: Color,
    pub success: Color,
    pub error: Color,
    pub warning: Color,
    pub syn_keyword: Color,
    pub syn_string: Color,
    pub syn_var: Color,
    pub syn_func: Color,
    pub syn_comment: Color,
    pub syn_number: Color,
}

mod generated;

pub const DARK: TerminalPalette = generated::DARK;
pub const LIGHT: TerminalPalette = generated::LIGHT;
