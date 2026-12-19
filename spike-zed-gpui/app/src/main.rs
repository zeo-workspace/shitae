//! Shitae's editor with two real Zed `ui` components registered, as a launcher would do it.

use std::process::ExitCode;

use shitae::gpui::{AnyElement, App, Font, IntoElement, Pixels, RenderOnce, Window, font, px};
use shitae::{ComponentRegistry, PropType, Value, take_argument};
use theme::{LoadThemes, ThemeSettingsProvider, UiDensity};
use ui::{Button, ButtonCommon, ButtonStyle, Color, Label, LabelCommon, LabelSize, TintColor};

struct PlainSettings(Font);

impl ThemeSettingsProvider for PlainSettings {
    fn ui_font<'a>(&'a self, _: &'a App) -> &'a Font {
        &self.0
    }
    fn buffer_font<'a>(&'a self, _: &'a App) -> &'a Font {
        &self.0
    }
    fn ui_font_size(&self, _: &App) -> Pixels {
        px(14.)
    }
    fn buffer_font_size(&self, _: &App) -> Pixels {
        px(14.)
    }
    fn ui_density(&self, _: &App) -> UiDensity {
        UiDensity::Default
    }
}

/// Sets Zed's theme globals before the first Zed component reads them. `shitae::run` gives a
/// launcher no place to do this, so the spike does it at the first render.
#[derive(IntoElement)]
struct Themed(fn(Value, &mut App) -> Result<AnyElement, String>, Value);

impl RenderOnce for Themed {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            theme::init(LoadThemes::JustBase, cx);
            theme::set_theme_settings_provider(Box::new(PlainSettings(font("Noto Sans"))), cx);
            shitae::log_event("zed_theme_ready", &[]);
        });
        match (self.0)(self.1, cx) {
            Ok(element) => element,
            Err(problem) => {
                shitae::log_event("component_failed", &[("error", problem.clone())]);
                problem.into_any_element()
            }
        }
    }
}

fn zed_button(value: Value) -> Result<AnyElement, String> {
    Ok(Themed(
        |mut arguments, _| {
            let label = take_argument::<String>(&mut arguments, "label")?;
            let primary = take_argument::<bool>(&mut arguments, "primary")?;
            let style = if primary {
                ButtonStyle::Tinted(TintColor::Accent)
            } else {
                ButtonStyle::Outlined
            };
            Ok(Button::new(label.clone(), label)
                .style(style)
                .into_any_element())
        },
        value,
    )
    .into_any_element())
}

fn zed_label(value: Value) -> Result<AnyElement, String> {
    Ok(Themed(
        |mut arguments, _| {
            let text = take_argument::<String>(&mut arguments, "text")?;
            Ok(Label::new(text)
                .size(LabelSize::Small)
                .color(Color::Muted)
                .into_any_element())
        },
        value,
    )
    .into_any_element())
}

fn main() -> ExitCode {
    let mut components = ComponentRegistry::default();
    components.register(
        "zed_button",
        zed_button,
        &[("label", PropType::Text), ("primary", PropType::Bool)],
    );
    components.register("zed_label", zed_label, &[("text", PropType::Text)]);
    shitae::run(std::env::args_os().skip(1), components)
}
