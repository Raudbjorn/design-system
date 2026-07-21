//! Gallery launcher — Populated by Task 6 (Plan §6).
//!
//! Resolves the terminal profile from the environment, builds the
//! typed story + swatch ingredients from the catalog module, and
//! hands them to `tui_pantry::run` with `CARGO_MANIFEST_DIR` as
//! the manifest directory. The launcher uses Pantry's
//! supplied-ingredients entry point; it does **not** invoke
//! `pantry_ingredients!` and does **not** add `[ingredients]` to
//! the generated `pantry.toml` (per Plan §6).

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let profile = raudbjorn_tui::profile::TerminalProfile::from_env()?;
    let ingredients = raudbjorn_tui::catalog::pantry::ingredients(profile)?;
    tui_pantry::run(ingredients, env!("CARGO_MANIFEST_DIR"))?;
    Ok(())
}
