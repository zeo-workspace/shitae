//! Zed's controls as Shitae components. A document names sizes, colors and styles in text; an
//! unknown name is an error on the node, never a silent default. Arguments that have a default in
//! Zed may be left out. A click does nothing here: the canvas draws, the product acts.
//!
//! `shitae-gen --kit zed` prints the same controls as Rust (`crates/shitae-gen/src/zed_kit.rs`);
//! `scripts/kit-zed-equivalence.sh` compares the two.

use std::str::FromStr;

use gpui::{AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use shitae::{ComponentRegistry, PropType, Value, take_argument};
use ui::{
    Button, ButtonCommon, ButtonStyle, Color, Disableable, Icon, IconButton, IconName, IconSize,
    Label, LabelCommon, LabelSize, TintColor, Tooltip,
};

pub fn register(registry: &mut ComponentRegistry) {
    use PropType::{Bool, Handler, Text};
    registry.register(
        "label",
        label,
        &[
            ("text", Text),
            ("size", Text),
            ("color", Text),
            ("mono", Bool),
            ("truncate", Bool),
        ],
    );
    registry.register(
        "icon",
        icon,
        &[("name", Text), ("size", Text), ("color", Text)],
    );
    registry.register(
        "button",
        button,
        &[
            ("id", Text),
            ("label", Text),
            ("size", Text),
            ("color", Text),
            ("style", Text),
            ("disabled", Bool),
            ("tooltip", Text),
            ("on_click", Handler),
        ],
    );
    registry.register(
        "icon_button",
        icon_button,
        &[
            ("id", Text),
            ("icon", Text),
            ("size", Text),
            ("color", Text),
            ("aria_label", Text),
            ("disabled", Bool),
            ("tooltip", Text),
            ("on_click", Handler),
        ],
    );
}

fn unknown(what: &str, name: &str) -> String {
    format!("unknown {what} {name:?}")
}

fn color(name: &str) -> Result<Color, String> {
    Ok(match name {
        "default" => Color::Default,
        "accent" => Color::Accent,
        "disabled" => Color::Disabled,
        "error" => Color::Error,
        "hidden" => Color::Hidden,
        "hint" => Color::Hint,
        "info" => Color::Info,
        "muted" => Color::Muted,
        "placeholder" => Color::Placeholder,
        "selected" => Color::Selected,
        "success" => Color::Success,
        "warning" => Color::Warning,
        _ => return Err(unknown("color", name)),
    })
}

fn label_size(name: &str) -> Result<LabelSize, String> {
    Ok(match name {
        "default" => LabelSize::Default,
        "large" => LabelSize::Large,
        "small" => LabelSize::Small,
        "xsmall" => LabelSize::XSmall,
        _ => return Err(unknown("label size", name)),
    })
}

fn icon_size(name: &str) -> Result<IconSize, String> {
    Ok(match name {
        "indicator" => IconSize::Indicator,
        "xsmall" => IconSize::XSmall,
        "small" => IconSize::Small,
        "medium" => IconSize::Medium,
        "xlarge" => IconSize::XLarge,
        _ => return Err(unknown("icon size", name)),
    })
}

fn button_style(name: &str) -> Result<ButtonStyle, String> {
    Ok(match name {
        "subtle" => ButtonStyle::Subtle,
        "filled" => ButtonStyle::Filled,
        "outlined" => ButtonStyle::Outlined,
        "transparent" => ButtonStyle::Transparent,
        "accent" => ButtonStyle::Tinted(TintColor::Accent),
        "error" => ButtonStyle::Tinted(TintColor::Error),
        "warning" => ButtonStyle::Tinted(TintColor::Warning),
        "success" => ButtonStyle::Tinted(TintColor::Success),
        _ => return Err(unknown("button style", name)),
    })
}

/// Zed's icon names are the file names of `assets/icons`, without `.svg`.
fn icon_name(name: &str) -> Result<IconName, String> {
    IconName::from_str(name).map_err(|_| unknown("icon", name))
}

fn text(arguments: &mut Value, name: &str) -> Result<String, String> {
    take_argument::<String>(arguments, name)
}

fn is_set(arguments: &Value, name: &str) -> bool {
    matches!(arguments, Value::Record(fields) if fields.contains_key(name))
}

/// A named choice, or Zed's default when the document leaves it out.
fn named<T: Default>(
    arguments: &mut Value,
    name: &str,
    parse: fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    if is_set(arguments, name) {
        parse(&text(arguments, name)?)
    } else {
        Ok(T::default())
    }
}

fn flag(arguments: &mut Value, name: &str) -> Result<bool, String> {
    Ok(is_set(arguments, name) && take_argument::<bool>(arguments, name)?)
}

/// A control that reads the app's settings when it is drawn; a component is built without them.
#[derive(IntoElement)]
struct WithApp<F: FnOnce(&App) -> AnyElement + 'static>(F);

impl<F: FnOnce(&App) -> AnyElement + 'static> RenderOnce for WithApp<F> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(cx)
    }
}

fn tooltip<T: ButtonCommon>(control: T, arguments: &mut Value) -> Result<T, String> {
    if !is_set(arguments, "tooltip") {
        return Ok(control);
    }
    Ok(control.tooltip(Tooltip::text(text(arguments, "tooltip")?)))
}

fn element_id(arguments: &mut Value) -> Result<ElementId, String> {
    text(arguments, "id").map(|id| ElementId::Name(SharedString::from(id)))
}

fn label(mut arguments: Value) -> Result<AnyElement, String> {
    let mut label = Label::new(text(&mut arguments, "text")?)
        .size(named(&mut arguments, "size", label_size)?)
        .color(named(&mut arguments, "color", color)?);
    let mono = flag(&mut arguments, "mono")?;
    if flag(&mut arguments, "truncate")? {
        label = label.truncate();
    }
    if !mono {
        return Ok(label.into_any_element());
    }
    Ok(WithApp(move |cx: &App| label.buffer_font(cx).into_any_element()).into_any_element())
}

fn icon(mut arguments: Value) -> Result<AnyElement, String> {
    Ok(Icon::new(icon_name(&text(&mut arguments, "name")?)?)
        .size(named(&mut arguments, "size", icon_size)?)
        .color(named(&mut arguments, "color", color)?)
        .into_any_element())
}

fn button(mut arguments: Value) -> Result<AnyElement, String> {
    let id = element_id(&mut arguments)?;
    let mut button = Button::new(id, text(&mut arguments, "label")?)
        .label_size(named(&mut arguments, "size", label_size)?)
        .style(named(&mut arguments, "style", button_style)?)
        .disabled(flag(&mut arguments, "disabled")?);
    // Without a color, the style picks one.
    if is_set(&arguments, "color") {
        button = button.color(color(&text(&mut arguments, "color")?)?);
    }
    Ok(tooltip(button, &mut arguments)?.into_any_element())
}

fn icon_button(mut arguments: Value) -> Result<AnyElement, String> {
    let id = element_id(&mut arguments)?;
    let mut button = IconButton::new(id, icon_name(&text(&mut arguments, "icon")?)?)
        .icon_size(named(&mut arguments, "size", icon_size)?)
        .icon_color(named(&mut arguments, "color", color)?)
        .disabled(flag(&mut arguments, "disabled")?);
    if is_set(&arguments, "aria_label") {
        button = button.aria_label(text(&mut arguments, "aria_label")?);
    }
    Ok(tooltip(button, &mut arguments)?.into_any_element())
}
