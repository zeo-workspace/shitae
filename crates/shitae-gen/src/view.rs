//! The view function: the node tree as one fluent GPUI chain, a call per line.
//!
//! Mirrors `shitae-render`'s walk step for step — base element, style ops, variants, then
//! children — because the equivalence test compares the two pixel for pixel.

use std::collections::BTreeSet;

use shitae_doc::expr::Scope;
use shitae_doc::{Content, Kind, Node, PropType, StyleOp};

use shitae_launch::scan::ArgumentType;

use crate::rust_expr::{self, compile};
use crate::{ComponentCrate, GenError, Target, check_identifier};

/// Names the generated code itself uses, so a loop variable may not take them.
const RESERVED: &[&str] = &[
    "this", "style", "colors", "cx", "get", "palette", "props", "self", "handler", "event",
    "window",
];

pub struct ViewWriter {
    pub(crate) scope: Scope<PropType>,
    pub(crate) target: Target,
    /// Imports the printed code needs; only these are emitted.
    pub uses: BTreeSet<&'static str>,
    components: Option<ComponentCrate>,
    /// The position variable of each enclosing repeat that has an id to make unique inside.
    positions: Vec<String>,
}

fn indent(depth: usize) -> String {
    "    ".repeat(depth)
}

/// Whether the node or anything under it needs an id: GPUI keeps hover and scroll state by it.
fn needs_id(node: &Node) -> bool {
    !node.hover.is_empty() || node.scrolls() || node.children.iter().any(needs_id)
}

fn unstyled(node: &Node) -> bool {
    node.style_ops().next().is_none() && node.variants.is_empty() && node.children.is_empty()
}

impl ViewWriter {
    pub fn new(
        props: Vec<shitae_doc::PropDecl>,
        target: Target,
        components: Option<ComponentCrate>,
    ) -> Self {
        let mut scope = Scope::new();
        scope.push("props", PropType::Record(props));
        ViewWriter {
            scope,
            target,
            uses: BTreeSet::new(),
            components,
            positions: Vec::new(),
        }
    }

    /// An id no other instance of the node has: GPUI keeps hover and scroll state by id.
    fn element_id(&mut self, node: &Node) -> String {
        match self.positions.as_slice() {
            [] => format!("{:?}", node.id),
            [position] => format!("({:?}, {position})", node.id),
            several => {
                self.uses.insert("SharedString");
                let holes = "-{}".repeat(several.len());
                format!(
                    "SharedString::from(format!({:?}, {}))",
                    format!("{}{holes}", node.id),
                    several.join(", ")
                )
            }
        }
    }

    /// A component node's call, as `shitae-render` draws it: the element inside a `div`
    /// that then takes the node's style. Every signature argument must be set, to an
    /// expression of its type; anything else is refused rather than printed to fail rustc.
    fn component_call(
        &mut self,
        node: &Node,
        name: &str,
        props: &std::collections::BTreeMap<String, String>,
    ) -> Result<String, GenError> {
        let refuse = |what: String| GenError::Unsupported {
            node: node.id.clone(),
            what,
        };
        let Some(krate) = &self.components else {
            return Err(refuse(format!(
                "the Rust component `{name}` without the crate that defines it (--components <crate dir>)"
            )));
        };
        let Some(found) = krate.components.iter().find(|found| found.name == name) else {
            return Err(refuse(format!(
                "`{name}`: no #[shitae_component::component] fn of that name in `{}`",
                krate.ident
            )));
        };
        if let Some(extra) = props
            .keys()
            .find(|key| !found.arguments.iter().any(|(argument, _)| argument == *key))
        {
            return Err(refuse(format!(
                "argument `{extra}`, which `{name}` does not take"
            )));
        }
        let path = std::iter::once(krate.ident.as_str())
            .chain(found.module_path.iter().map(String::as_str))
            .chain(std::iter::once(found.name.as_str()))
            .collect::<Vec<_>>()
            .join("::");
        let arguments = found.arguments.clone();
        let mut printed = Vec::new();
        for (argument, ty) in &arguments {
            let Some(source) = props.get(argument) else {
                return Err(refuse(format!(
                    "`{name}` with its argument `{argument}` not set"
                )));
            };
            let compiled = compile(source, &self.scope)?;
            let expected = match ty {
                ArgumentType::SharedString | ArgumentType::String => PropType::Text,
                ArgumentType::Bool => PropType::Bool,
                ArgumentType::Int => PropType::Int,
            };
            if compiled.ty != expected {
                return Err(refuse(format!(
                    "argument `{argument}`: `{source}` is {}, `{name}` takes {}",
                    compiled.ty.describe(),
                    ty.rust()
                )));
            }
            self.uses_for(&compiled.code);
            let value = rust_expr::argument(&compiled, *ty);
            if value.contains("SharedString") {
                self.uses.insert("SharedString");
            }
            printed.push(value);
        }
        Ok(format!("{path}({})", printed.join(", ")))
    }

    /// One instance of `node` (its `repeat` and `when` are the parent's business), as an
    /// expression whose continuation lines sit at `depth`.
    pub fn element(&mut self, node: &Node, depth: usize) -> Result<String, GenError> {
        let pad = indent(depth + 1);
        let mut out = match &node.kind {
            Kind::Div => "div()".to_owned(),
            // Zed's own names for the same calls.
            Kind::Row if self.target == Target::Zed => "h_flex()".to_owned(),
            Kind::Column if self.target == Target::Zed => "v_flex()".to_owned(),
            Kind::Row => format!("div()\n{pad}.flex()\n{pad}.flex_row()\n{pad}.items_center()"),
            Kind::Column => format!("div()\n{pad}.flex()\n{pad}.flex_col()"),
            Kind::Text(content) => {
                let text = match content {
                    Content::Literal(text) => format!("{text:?}"),
                    Content::Bind(source) => {
                        let compiled = compile(source, &self.scope)?;
                        self.uses_for(&compiled.code);
                        let text = rust_expr::text(&compiled);
                        if text.contains("SharedString") {
                            self.uses.insert("SharedString");
                        }
                        text
                    }
                };
                if unstyled(node) {
                    return Ok(format!("div().child({text})"));
                }
                format!("div()\n{pad}.child({text})")
            }
            Kind::Component { name, props } => {
                let call = match self.target {
                    Target::Zed => self.zed_control(node, name, props, &pad)?,
                    Target::Gpui => self.component_call(node, name, props)?,
                };
                // The canvas needs a box to select; the product does not, except around a
                // label that gives way: a box does not shrink the way the label alone would.
                if self.target == Target::Zed && unstyled(node) && !props.contains_key("truncate") {
                    return Ok(call);
                }
                format!("div()\n{pad}.child({call})")
            }
        };
        // The scroll calls exist only on an element that already has its id.
        let scrolls = node.scrolls();
        if scrolls {
            self.uses.insert("InteractiveElement");
            out.push_str(&format!("\n{pad}.id({})", self.element_id(node)));
        }
        for op in &node.style {
            out.push_str(&format!("\n{pad}{}", self.op(op)?));
        }
        for variant in &node.variants {
            let compiled = compile(&variant.when, &self.scope)?;
            self.uses_for(&compiled.code);
            self.uses.insert("FluentBuilder");
            let ops = self.ops(&variant.style)?;
            out.push_str(&format!(
                "\n{pad}.when({}, |this| this{ops})",
                rust_expr::condition(&compiled)
            ));
        }
        if !node.hover.is_empty() {
            self.uses.insert("InteractiveElement");
            let ops = self.ops(&node.hover)?;
            if !scrolls {
                out.push_str(&format!("\n{pad}.id({})", self.element_id(node)));
            }
            out.push_str(&format!("\n{pad}.hover(|style| style{ops})"));
        }
        for child in &node.children {
            out.push_str(&format!("\n{pad}{}", self.child(child, depth + 1)?));
        }
        Ok(out)
    }

    /// The call that adds `child` to its parent: `.child`, `.when(…)` or `.children(…)`.
    fn child(&mut self, child: &Node, depth: usize) -> Result<String, GenError> {
        let pad = indent(depth);
        let inner = indent(depth + 1);
        let Some(repeat) = &child.repeat else {
            let Some(when) = &child.when else {
                let element = self.element(child, depth + 1)?;
                if !element.contains('\n') {
                    return Ok(format!(".child({element})"));
                }
                return Ok(format!(".child(\n{inner}{element},\n{pad})"));
            };
            let compiled = compile(when, &self.scope)?;
            self.uses_for(&compiled.code);
            self.uses.insert("FluentBuilder");
            let element = self.element(child, depth + 1)?;
            if !element.contains('\n') {
                return Ok(format!(
                    ".when({}, |this| this.child({element}))",
                    rust_expr::condition(&compiled)
                ));
            }
            return Ok(format!(
                ".when({}, |this| {{\n{inner}this.child(\n{inner}    {}\n{inner})\n{pad}}})",
                rust_expr::condition(&compiled),
                element.replace('\n', "\n    ")
            ));
        };
        for name in std::iter::once(&repeat.item).chain(repeat.index.iter()) {
            check_identifier(name)?;
            if RESERVED.contains(&name.as_str()) || name.starts_with("at_") {
                return Err(GenError::Unsupported {
                    node: child.id.clone(),
                    what: format!("the loop name `{name}`, which generated code uses"),
                });
            }
        }
        let list = compile(&repeat.over, &self.scope)?;
        self.uses_for(&list.code);
        let PropType::List(fields) = list.ty.clone() else {
            return Err(GenError::Unsupported {
                node: child.id.clone(),
                what: format!("a repeat over `{}`, which is not a list", repeat.over),
            });
        };
        self.scope
            .push(repeat.item.clone(), PropType::Record(fields));
        if let Some(index) = &repeat.index {
            self.scope.push(index.clone(), PropType::Int);
        }
        let position = needs_id(child).then(|| format!("at_{}", self.positions.len()));
        self.positions.extend(position.clone());
        // With an index the condition needs its `let`, so it stays inside the one closure.
        let filtered = child.when.is_some() && repeat.index.is_none();
        let body = self.repeated_body(child, depth + 1, filtered);
        if position.is_some() {
            self.positions.pop();
        }
        if repeat.index.is_some() {
            self.scope.pop();
        }
        self.scope.pop();
        let (filter, body) = body?;
        let filter = filter.map_or_else(String::new, |condition| {
            let params = if position.is_some() {
                format!("(_, {})", repeat.item)
            } else {
                repeat.item.clone()
            };
            format!(".filter(|{params}| {condition})")
        });
        let (params, iterator, bind_index) = match (&repeat.index, position) {
            (None, Some(position)) => (
                format!("({position}, {})", repeat.item),
                format!("{}.enumerate()", rust_expr::items(&list)),
                String::new(),
            ),
            (Some(index), Some(position)) => (
                format!("({position}, {})", repeat.item),
                format!("{}.enumerate()", rust_expr::items(&list)),
                format!("{inner}let {index} = i64::try_from({position}).unwrap_or(i64::MAX);\n"),
            ),
            (Some(index), None) => (
                format!("({index}, {})", repeat.item),
                format!("{}.enumerate()", rust_expr::items(&list)),
                format!("{inner}let {index} = i64::try_from({index}).unwrap_or(i64::MAX);\n"),
            ),
            (None, None) => (repeat.item.clone(), rust_expr::items(&list), String::new()),
        };
        let mapper = if child.when.is_some() && !filtered {
            "filter_map"
        } else {
            "map"
        };
        Ok(format!(
            ".children({iterator}{filter}.{mapper}(|{params}| {{\n{bind_index}{inner}{body}\n{pad}}}))"
        ))
    }

    /// The body of a repeat's closure. A `when` comes back apart, for the iterator's `filter`,
    /// with `filtered`; otherwise the body is `cond.then(|| element)`.
    fn repeated_body(
        &mut self,
        child: &Node,
        depth: usize,
        filtered: bool,
    ) -> Result<(Option<String>, String), GenError> {
        let element = self.element(child, depth)?;
        let Some(when) = &child.when else {
            return Ok((None, element));
        };
        let compiled = compile(when, &self.scope)?;
        self.uses_for(&compiled.code);
        let condition = rust_expr::condition(&compiled);
        if filtered {
            return Ok((Some(condition), element));
        }
        let pad = indent(depth);
        let receiver = if condition.contains(' ') {
            format!("({condition})")
        } else {
            condition
        };
        let body = format!(
            "{receiver}.then(|| {{\n{pad}    {}\n{pad}}})",
            element.replace('\n', "\n    ")
        );
        Ok((None, body))
    }

    fn ops(&mut self, ops: &[StyleOp]) -> Result<String, GenError> {
        ops.iter().map(|op| self.op(op)).collect()
    }

    pub(crate) fn uses_for(&mut self, code: &str) {
        if code.contains("get(") {
            self.uses.insert("get");
        }
    }
}
