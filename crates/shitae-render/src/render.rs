//! The interpreter: walks a document with one fixture's props and builds GPUI elements.
//! Nothing is compiled, so a saved edit is on screen at the next frame.

use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext, Div, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Point, SharedString, StatefulInteractiveElement, Styled, Window, div, rgb,
};
use shitae_doc::expr::{self, Scope};
use shitae_doc::{Content, Document, Kind, Node, StyleOp, Value};

use crate::apply::apply_ops;
use crate::components::ComponentRegistry;
use crate::drag::{DragPayload, DragPreview};
use crate::scroll::{ScrollPositions, visible_origin};
use crate::theme::ShitaeTheme;

/// The drawn view, and what went wrong while drawing it (an out-of-range index in a
/// fixture, say). A problem draws a red box in place of the node instead of stopping.
pub struct RenderedView {
    pub element: AnyElement,
    pub problems: Vec<String>,
}

/// Called with a node's id when the designer clicks it on the canvas.
pub type SelectHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Called when something is dropped on a node: the payload and the target node's id.
pub type DropHandler = Rc<dyn Fn(&DragPayload, &str, &mut Window, &mut App)>;

/// Called during a drag for every node under the pointer: its id, its area, and the pointer
/// position. The caller keeps the smallest per position, which is the innermost node — the
/// one a drop there would hit.
pub type DragHoverHandler = Rc<dyn Fn(&str, f32, (f32, f32), &mut Window, &mut App)>;

/// What the Design canvas adds on top of the plain drawing; the States gallery uses none.
#[derive(Default, Clone)]
pub struct DesignHooks {
    /// The node outlined in blue pencil (every instance, when it repeats).
    pub selected: Option<String>,
    /// Makes every node clickable; the innermost node under the pointer wins.
    pub on_select: Option<SelectHandler>,
    /// Makes every node draggable and a drop target; the innermost node takes the drop.
    pub on_drop: Option<DropHandler>,
    /// Outline in dashed violet every node that reads props (mockup 03).
    pub show_bindings: bool,
    pub on_drag_hover: Option<DragHoverHandler>,
    /// The node a drop would hit now: outlined in a thick dashed blue.
    pub drop_hover: Option<String>,
    /// The project's Rust components, when a launcher runs Shitae; empty draws placeholders.
    pub components: ComponentRegistry,
    /// Keep one across frames, or a mark on a scrolled node is drawn out of place.
    pub scroll: ScrollPositions,
}

/// The violet of mockup 03: a value that comes from props, not from the design.
const BOUND: u32 = 0xb39df5;

fn has_binding(node: &Node) -> bool {
    node.when.is_some()
        || node.repeat.is_some()
        || !node.variants.is_empty()
        || node.style_ops().any(|op| op.expression().is_some())
        || matches!(node.kind, Kind::Text(Content::Bind(_)))
}

/// A mark drawn over a node without moving anything: an absolute child of the node itself,
/// so the flex layout around it is untouched (a wrapper would become the flex item).
fn overlay(color: u32, dashed: bool) -> Div {
    let mark = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .border_1()
        .border_color(rgb(color));
    if dashed { mark.border_dashed() } else { mark }
}

/// The blue pencil of the mockups: selection drawn over the design, never part of it.
const PENCIL: u32 = 0x6b9bf2;

pub fn render_document(document: &Document, props: Value, theme: &ShitaeTheme) -> RenderedView {
    render_document_with(document, props, theme, &DesignHooks::default())
}

pub fn render_document_with(
    document: &Document,
    props: Value,
    theme: &ShitaeTheme,
    hooks: &DesignHooks,
) -> RenderedView {
    let mut walk = Walk {
        theme,
        hooks,
        scope: Scope::new(),
        problems: Vec::new(),
        instance: 0,
    };
    walk.scope.push("props", props);
    let mut elements = walk.node(&document.root);
    let element = if elements.len() == 1 {
        elements.remove(0)
    } else {
        div().children(elements).into_any_element()
    };
    // A node inside a `repeat` fails once per item, with the same words each time; one
    // line says it.
    let mut problems = walk.problems;
    let mut seen = std::collections::HashSet::new();
    problems.retain(|problem| seen.insert(problem.clone()));
    RenderedView { element, problems }
}

struct Walk<'a> {
    theme: &'a ShitaeTheme,
    hooks: &'a DesignHooks,
    scope: Scope<Value>,
    problems: Vec<String>,
    /// Counts drawn nodes, so every instance of a repeated node gets its own element id.
    instance: usize,
}

impl Walk<'_> {
    fn evaluate(&mut self, node: &Node, source: &str) -> Option<Value> {
        let result = expr::parse(source).and_then(|parsed| expr::evaluate(&parsed, &self.scope));
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.problems
                    .push(format!("node `{}`: `{source}`: {error}", node.id));
                None
            }
        }
    }

    fn condition(&mut self, node: &Node, source: &str) -> Option<bool> {
        match self.evaluate(node, source)? {
            Value::Bool(flag) => Some(flag),
            other => {
                self.problems.push(format!(
                    "node `{}`: `{source}` is {}, not bool",
                    node.id,
                    other.type_name()
                ));
                None
            }
        }
    }

    fn styled<E: Styled>(&mut self, element: E, node: &Node, ops: &[StyleOp]) -> E {
        let theme = self.theme;
        apply_ops(
            element,
            ops,
            theme,
            &mut |source| match self.evaluate(node, source)? {
                Value::Int(number) => Some(number),
                other => {
                    self.problems.push(format!(
                        "node `{}`: `{source}` is {}, not int",
                        node.id,
                        other.type_name()
                    ));
                    None
                }
            },
        )
    }

    /// A node draws zero elements (`when` false, empty list), one, or one per list item.
    fn node(&mut self, node: &Node) -> Vec<AnyElement> {
        let Some(repeat) = &node.repeat else {
            return self.single(node).into_iter().collect();
        };
        let items = match self.evaluate(node, &repeat.over) {
            Some(Value::List(items)) => items,
            Some(other) => {
                self.problems.push(format!(
                    "node `{}`: repeat over {}, not a list",
                    node.id,
                    other.type_name()
                ));
                return vec![problem_box(&node.name)];
            }
            None => return vec![problem_box(&node.name)],
        };
        let mut out = Vec::with_capacity(items.len());
        for (position, item) in items.into_iter().enumerate() {
            self.scope.push(repeat.item.clone(), item);
            if let Some(index) = &repeat.index {
                self.scope.push(
                    index.clone(),
                    Value::Int(i64::try_from(position).unwrap_or(i64::MAX)),
                );
            }
            out.extend(self.single(node));
            if repeat.index.is_some() {
                self.scope.pop();
            }
            self.scope.pop();
        }
        out
    }

    fn single(&mut self, node: &Node) -> Option<AnyElement> {
        if let Some(source) = &node.when {
            match self.condition(node, source) {
                Some(true) => {}
                Some(false) => return None,
                None => return Some(problem_box(&node.name)),
            }
        }
        let mut element: Div = match &node.kind {
            Kind::Div => div(),
            Kind::Row => div().flex().flex_row().items_center(),
            Kind::Column => div().flex().flex_col(),
            Kind::Text(content) => div().child(self.text(node, content)),
            Kind::Component { name, props } => self.component(node, name, props),
        };
        element = self.styled(element, node, &node.style);
        for variant in &node.variants {
            if self.condition(node, &variant.when) == Some(true) {
                element = self.styled(element, node, &variant.style);
            }
        }
        if !node.hover.is_empty() {
            element = element.hover(|style| self.styled(style, node, &node.hover));
        }
        let children: Vec<AnyElement> = node
            .children
            .iter()
            .flat_map(|child| self.node(child))
            .collect();
        self.instance += 1;
        let element_id = SharedString::from(format!("canvas-{}-{}", node.id, self.instance));
        // GPUI keeps hover and scroll position by id; without one hover sticks or never
        // shows, and nothing scrolls.
        let mut element = element.children(children).id(element_id.clone());
        if let Some(on_select) = &self.hooks.on_select {
            let on_select = on_select.clone();
            let id = node.id.clone();
            element = element.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_select(&id, window, cx);
            });
        }
        let mut marks = Vec::new();
        if self.hooks.show_bindings && has_binding(node) {
            marks.push(overlay(BOUND, true));
        }
        if self.hooks.selected.as_deref() == Some(node.id.as_str()) {
            marks.push(overlay(PENCIL, false));
        }
        if self.hooks.drop_hover.as_deref() == Some(node.id.as_str()) {
            marks.push(overlay(PENCIL, true).border_2());
        }
        if let Some(hover) = self.hooks.on_drag_hover.clone() {
            let id = node.id.clone();
            element = element.on_drag_move::<DragPayload>(move |event, window, cx| {
                let position = event.event.position;
                if event.bounds.contains(&position) {
                    let size = event.bounds.size;
                    let area = f32::from(size.width) * f32::from(size.height);
                    let at = (f32::from(position.x), f32::from(position.y));
                    hover(&id, area, at, window, cx);
                }
            });
        }
        // Tracked even without a mark, so that one put on an already scrolled node fits.
        let mut origin = Point::default();
        if node.scrolls() && self.hooks.on_select.is_some() {
            let handle = self.hooks.scroll.handle(&element_id);
            origin = visible_origin(&handle);
            element = element.track_scroll(&handle);
        }
        if !marks.is_empty() {
            // Already what GPUI does by default; an absolute node must stay absolute.
            element = element.children(
                marks
                    .into_iter()
                    .map(|mark| mark.left(origin.x).top(origin.y)),
            );
        }
        let id = node.id.clone();
        let Some(on_drop) = self.hooks.on_drop.clone() else {
            return Some(element.into_any_element());
        };
        Some(
            element
                .on_drop(move |payload: &DragPayload, window, cx| on_drop(payload, &id, window, cx))
                .on_drag(DragPayload::Node(node.id.clone()), |payload, _, _, cx| {
                    cx.new(|_| DragPreview::of(payload))
                })
                .into_any_element(),
        )
    }

    /// A component node: its arguments evaluated in scope, then drawn by the registered
    /// function, inside a `div` that carries the node's own style ops.
    fn component(
        &mut self,
        node: &Node,
        name: &str,
        props: &std::collections::BTreeMap<String, String>,
    ) -> Div {
        if !self.hooks.components.names().any(|known| known == name) {
            return component_placeholder(name);
        }
        let mut arguments = std::collections::BTreeMap::new();
        for (argument, source) in props {
            let Some(value) = self.evaluate(node, source) else {
                return div().child(problem_box(&node.name));
            };
            arguments.insert(argument.clone(), value);
        }
        match self.hooks.components.draw(name, Value::Record(arguments)) {
            Some(Ok(element)) => div().child(element),
            Some(Err(error)) => {
                self.problems
                    .push(format!("node `{}`: component `{name}`: {error}", node.id));
                div().child(problem_box(&node.name))
            }
            None => component_placeholder(name),
        }
    }

    fn text(&mut self, node: &Node, content: &Content) -> SharedString {
        match content {
            Content::Literal(text) => SharedString::from(text.clone()),
            Content::Bind(source) => match self.evaluate(node, source) {
                Some(Value::Text(text)) => text.into(),
                Some(Value::Int(number)) => number.to_string().into(),
                Some(other) => {
                    self.problems.push(format!(
                        "node `{}`: `{source}` is {}, not text",
                        node.id,
                        other.type_name()
                    ));
                    "⚠".into()
                }
                None => "⚠".into(),
            },
        }
    }
}

/// Where a node failed to draw: red, so it cannot be mistaken for the design.
fn problem_box(name: &str) -> AnyElement {
    div()
        .px_1()
        .border_1()
        .border_color(rgb(0xe06c75))
        .text_color(rgb(0xe06c75))
        .text_xs()
        .child(SharedString::from(format!("⚠ {name}")))
        .into_any_element()
}

/// A hand-written Rust component no launcher linked: a dashed box with its name.
fn component_placeholder(name: &str) -> Div {
    div()
        .p_2()
        .border_1()
        .border_dashed()
        .border_color(rgb(0xe2b866))
        .text_color(rgb(0xe2b866))
        .text_xs()
        .child(SharedString::from(format!("{name} · Rust component")))
}
