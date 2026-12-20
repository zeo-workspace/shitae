//! Zed's controls, printed as the calls Zed's own code makes: `Label::new(…).size(…)`. The
//! names are the ones `kit-zed/app/src/components.rs` draws in the canvas; its equivalence
//! proof holds the two together. Nothing of Shitae's is in the output, so a Zed or Zeo tree
//! takes the file with no new dependency.

use std::collections::BTreeMap;

use shitae_doc::expr::{self, Expr};
use shitae_doc::{Node, PropType, Value};

use crate::GenError;
use crate::rust_expr::{argument, compile, condition};
use crate::view::ViewWriter;
use shitae_launch::scan::ArgumentType;

const LABEL_SIZES: &[(&str, &str)] = &[
    ("default", "Default"),
    ("large", "Large"),
    ("small", "Small"),
    ("xsmall", "XSmall"),
];
const ICON_SIZES: &[(&str, &str)] = &[
    ("indicator", "Indicator"),
    ("xsmall", "XSmall"),
    ("small", "Small"),
    ("medium", "Medium"),
    ("xlarge", "XLarge"),
];
const COLORS: &[(&str, &str)] = &[
    ("default", "Default"),
    ("accent", "Accent"),
    ("disabled", "Disabled"),
    ("error", "Error"),
    ("hidden", "Hidden"),
    ("hint", "Hint"),
    ("info", "Info"),
    ("muted", "Muted"),
    ("placeholder", "Placeholder"),
    ("selected", "Selected"),
    ("success", "Success"),
    ("warning", "Warning"),
];
const BUTTON_STYLES: &[(&str, &str)] = &[
    ("subtle", "Subtle"),
    ("filled", "Filled"),
    ("outlined", "Outlined"),
    ("transparent", "Transparent"),
    ("accent", "Tinted(TintColor::Accent)"),
    ("error", "Tinted(TintColor::Error)"),
    ("warning", "Tinted(TintColor::Warning)"),
    ("success", "Tinted(TintColor::Success)"),
];

/// The arguments of one control, taken out one by one so a leftover is an error.
struct Arguments<'a> {
    node: &'a Node,
    control: &'a str,
    left: BTreeMap<&'a str, &'a str>,
}

impl<'a> Arguments<'a> {
    fn refuse(&self, what: String) -> GenError {
        GenError::Unsupported {
            node: self.node.id.clone(),
            what: format!("`{}`: {what}", self.control),
        }
    }

    fn required(&mut self, name: &str) -> Result<&'a str, GenError> {
        self.left
            .remove(name)
            .ok_or_else(|| self.refuse(format!("its argument `{name}` is not set")))
    }

    /// A name fixed in the document: it becomes a Rust path, so it cannot come from data.
    fn literal(&mut self, name: &str) -> Result<Option<String>, GenError> {
        let Some(source) = self.left.remove(name) else {
            return Ok(None);
        };
        match expr::parse(source) {
            Ok(Expr::Literal(Value::Text(text))) => Ok(Some(text)),
            _ => Err(self.refuse(format!(
                "`{name}` is `{source}`; it must be a fixed name, such as \"small\""
            ))),
        }
    }

    /// `.<method>(<ty>::<Variant>)`, or nothing when the argument is not set.
    fn named(
        &mut self,
        name: &str,
        method: &str,
        ty: &str,
        table: &[(&str, &str)],
    ) -> Result<String, GenError> {
        let Some(value) = self.literal(name)? else {
            return Ok(String::new());
        };
        let (_, variant) = table
            .iter()
            .find(|(known, _)| *known == value)
            .ok_or_else(|| self.refuse(format!("unknown {name} {value:?}")))?;
        Ok(format!(".{method}({ty}::{variant})"))
    }

    /// `call` when the argument is `true`. Fixed in the document, like a name: the call takes
    /// no value that data could give.
    fn flag(&mut self, name: &str, call: &str) -> Result<String, GenError> {
        match self.left.remove(name) {
            None | Some("false") => Ok(String::new()),
            Some("true") => Ok(call.to_owned()),
            Some(source) => {
                Err(self.refuse(format!("`{name}` is `{source}`; it must be true or false")))
            }
        }
    }

    fn finish(self) -> Result<(), GenError> {
        match self.left.keys().next() {
            Some(extra) => Err(self.refuse(format!("it does not take `{extra}`"))),
            None => Ok(()),
        }
    }
}

/// `file_stem` → `FileStem`: Zed's icon names are its icon files' names.
fn icon_variant(name: &str) -> String {
    format!("IconName::{}", crate::pascal(name))
}

impl ViewWriter {
    fn typed(
        &mut self,
        arguments: &Arguments,
        name: &str,
        source: &str,
        wanted: &PropType,
    ) -> Result<crate::rust_expr::Compiled, GenError> {
        let compiled = compile(source, &self.scope)?;
        if compiled.ty != *wanted {
            return Err(arguments.refuse(format!(
                "`{name}` is `{source}`, {}, not {}",
                compiled.ty.describe(),
                wanted.describe()
            )));
        }
        self.uses_for(&compiled.code);
        Ok(compiled)
    }

    fn zed_text(
        &mut self,
        arguments: &Arguments,
        name: &str,
        source: &str,
    ) -> Result<String, GenError> {
        let compiled = self.typed(arguments, name, source, &PropType::Text)?;
        // Every Zed constructor takes `impl Into<SharedString>`, so a literal stays one.
        if compiled.code.starts_with('"') {
            return Ok(compiled.code);
        }
        Ok(argument(&compiled, ArgumentType::SharedString))
    }

    /// What a button can do: be disabled, explain itself, be clicked.
    fn zed_button_calls(&mut self, arguments: &mut Arguments) -> Result<Vec<String>, GenError> {
        let mut calls = Vec::new();
        if let Some(source) = arguments.left.remove("disabled") {
            let compiled = self.typed(arguments, "disabled", source, &PropType::Bool)?;
            if compiled.code != "false" {
                calls.push(format!(".disabled({})", condition(&compiled)));
            }
        }
        if let Some(source) = arguments.left.remove("tooltip") {
            let text = self.zed_text(arguments, "tooltip", source)?;
            self.uses.insert("Tooltip");
            calls.push(format!(".tooltip(Tooltip::text({text}))"));
        }
        if let Some(source) = arguments.left.remove("on_click") {
            let compiled = self.typed(arguments, "on_click", source, &PropType::Handler)?;
            if compiled.fallible {
                return Err(arguments.refuse(format!("`on_click` reads an index: `{source}`")));
            }
            calls.push(format!(
                ".when_some({}.clone(), |this, handler| {{\n    \
                 this.on_click(move |event, window, cx| handler(event, window, cx))\n}})",
                compiled.code
            ));
        }
        Ok(calls)
    }

    /// The call chain for one control, continuation lines at `pad`.
    pub(crate) fn zed_control(
        &mut self,
        node: &Node,
        control: &str,
        props: &BTreeMap<String, String>,
        pad: &str,
    ) -> Result<String, GenError> {
        let mut arguments = Arguments {
            node,
            control,
            left: props
                .iter()
                .map(|(name, source)| (name.as_str(), source.as_str()))
                .collect(),
        };
        let mut calls;
        let head;
        match control {
            "label" => {
                let source = arguments.required("text")?;
                head = format!("Label::new({})", self.zed_text(&arguments, "text", source)?);
                calls = vec![
                    arguments.named("size", "size", "LabelSize", LABEL_SIZES)?,
                    arguments.named("color", "color", "Color", COLORS)?,
                    arguments.flag("mono", ".buffer_font(cx)")?,
                    arguments.flag("truncate", ".truncate()")?,
                ];
            }
            "icon" => {
                let name = arguments.literal("name")?;
                let name = name.ok_or_else(|| arguments.refuse("`name` is not set".into()))?;
                head = format!("Icon::new({})", icon_variant(&name));
                calls = vec![
                    arguments.named("size", "size", "IconSize", ICON_SIZES)?,
                    arguments.named("color", "color", "Color", COLORS)?,
                ];
            }
            "button" => {
                let id = arguments.required("id")?;
                let id = self.zed_text(&arguments, "id", id)?;
                let label = arguments.required("label")?;
                let label = self.zed_text(&arguments, "label", label)?;
                head = format!("Button::new({id}, {label})");
                let style = arguments.named("style", "style", "ButtonStyle", BUTTON_STYLES)?;
                if style.contains("TintColor") {
                    self.uses.insert("TintColor");
                }
                calls = vec![
                    arguments.named("size", "label_size", "LabelSize", LABEL_SIZES)?,
                    arguments.named("color", "color", "Color", COLORS)?,
                    style,
                ];
                calls.extend(self.zed_button_calls(&mut arguments)?);
            }
            "icon_button" => {
                let id = arguments.required("id")?;
                let id = self.zed_text(&arguments, "id", id)?;
                let icon = arguments.literal("icon")?;
                let icon = icon.ok_or_else(|| arguments.refuse("`icon` is not set".into()))?;
                head = format!("IconButton::new({id}, {})", icon_variant(&icon));
                calls = vec![
                    arguments.named("size", "icon_size", "IconSize", ICON_SIZES)?,
                    arguments.named("color", "icon_color", "Color", COLORS)?,
                ];
                if let Some(source) = arguments.left.remove("aria_label") {
                    let text = self.zed_text(&arguments, "aria_label", source)?;
                    calls.push(format!(".aria_label({text})"));
                }
                calls.extend(self.zed_button_calls(&mut arguments)?);
            }
            other => {
                return Err(arguments.refuse(format!("the Zed kit has no control `{other}`")));
            }
        }
        arguments.finish()?;
        calls.retain(|call| !call.is_empty());
        if calls.iter().any(|call| call.contains(".when")) {
            self.uses.insert("FluentBuilder");
        }
        let calls: String = calls
            .iter()
            .map(|call| format!("\n{pad}{}", call.replace('\n', &format!("\n{pad}"))))
            .collect();
        Ok(head + &calls)
    }
}
