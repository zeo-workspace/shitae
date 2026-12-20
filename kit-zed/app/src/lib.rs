//! Zed's design system for Shitae: theme colors, fonts, icons and `ui` controls.

pub mod components;
pub mod generated;
pub mod original_context_usage;

use assets::Assets;
use gpui::{App, SharedString};
use shitae::ShitaeTheme;
use theme::{ActiveTheme, GlobalTheme, LoadThemes, ThemeRegistry};

/// Zed's own start, reduced to what drawing needs, with its default settings: no user file is
/// read, so a document looks the same on every machine.
pub fn set_up(cx: &mut App) -> Result<ShitaeTheme, String> {
    settings::init(cx);
    theme_settings::init(LoadThemes::All(Box::new(Assets)), cx);
    Assets
        .load_fonts(cx)
        .map_err(|error| format!("loading Zed's fonts: {error:#}"))?;
    // By name, not by the desktop's light or dark setting, which would change the drawing.
    let name = std::env::var("SHITAE_ZED_THEME").unwrap_or_else(|_| "One Dark".to_owned());
    let theme = ThemeRegistry::global(cx)
        .get(&name)
        .map_err(|error| error.to_string())?;
    GlobalTheme::update_theme(cx, theme);
    let theme = cx.theme();
    shitae::log_event("zed_theme", &[("name", theme.name.to_string())]);
    let mono = theme::theme_settings(cx).buffer_font(cx).family.clone();
    // The names are `ThemeColors`' own fields, so generated code can say `colors.<token>`.
    let tokens = theme
        .colors()
        .iter()
        .map(|(field, value)| (SharedString::from(field.as_ref().to_owned()), value));
    Ok(ShitaeTheme::new(tokens)
        .with_palette(theme.accents().0.to_vec())
        .with_mono_font(mono))
}
