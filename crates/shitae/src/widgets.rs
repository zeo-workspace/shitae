//! The editor's own chrome: colors from the approved mockups and the few controls the
//! inspector is built from. Every control dispatches an `EditCommand`, or nothing.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use shitae_doc::EditCommand;

use crate::editor::Editor;

pub const GRAPHITE: u32 = 0x1d2026;
pub const CANVAS: u32 = 0x1a1d22;
pub const PANEL: u32 = 0x24282f;
pub const LINE: u32 = 0x363c46;
pub const INK: u32 = 0xd5d8dd;
pub const MUTED: u32 = 0x8b929d;
pub const FAINT: u32 = 0x5d646f;
pub const PENCIL: u32 = 0x6b9bf2;
pub const PENCIL_SOFT: u32 = 0x27324a;
pub const BOUND: u32 = 0xb39df5;
pub const WARN: u32 = 0xe2b866;

/// A click handler on the editor, as the controls take it.
pub type EditorHandler = Box<dyn Fn(&mut Editor, &mut Window, &mut Context<Editor>)>;

/// A clickable label. Disabled when `on_click` is `None`.
pub fn button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: Option<EditorHandler>,
    cx: &mut Context<Editor>,
) -> impl IntoElement {
    let id: SharedString = id.into();
    let base = div()
        .id(id)
        .px(px(8.))
        .py(px(2.))
        .rounded(px(4.))
        .text_xs()
        .border_1()
        .border_color(rgb(LINE))
        .child(label.into());
    match on_click {
        Some(handler) => base
            .when_active(active)
            .text_color(rgb(if active { INK } else { MUTED }))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x2a2f37)))
            .on_click(cx.listener(move |editor, _: &ClickEvent, window, cx| {
                handler(editor, window, cx);
            })),
        None => base.text_color(rgb(FAINT)),
    }
}

trait ActiveStyle {
    fn when_active(self, active: bool) -> Self;
}

impl<E: Styled> ActiveStyle for E {
    fn when_active(self, active: bool) -> Self {
        if active {
            self.bg(rgb(PENCIL_SOFT)).border_color(rgb(PENCIL))
        } else {
            self
        }
    }
}

/// A button that runs one edit command.
pub fn command_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
    command: Option<EditCommand>,
    cx: &mut Context<Editor>,
) -> impl IntoElement {
    let handler = command.map(|command| {
        Box::new(
            move |editor: &mut Editor, _: &mut Window, cx: &mut Context<Editor>| {
                editor.run(command.clone(), cx);
            },
        ) as EditorHandler
    });
    button(id, label, active, handler, cx)
}

/// One inspector row: a muted label on the left, controls on the right.
pub fn field(label: impl Into<SharedString>, controls: Vec<gpui::AnyElement>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .py(px(2.))
        .child(
            div()
                .w(px(78.))
                .flex_shrink_0()
                .text_xs()
                .text_color(rgb(MUTED))
                .child(label.into()),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(4.))
                .children(controls),
        )
}

/// A value shown between a previous and a next button: `‹ gap_1 ›`.
pub fn stepper(
    id: &str,
    value: String,
    previous: Option<EditCommand>,
    next: Option<EditCommand>,
    clear: Option<EditCommand>,
    cx: &mut Context<Editor>,
) -> Vec<gpui::AnyElement> {
    let mut controls = vec![
        command_button(format!("{id}-prev"), "‹", false, previous, cx).into_any_element(),
        div()
            .min_w(px(64.))
            .px(px(6.))
            .py(px(2.))
            .rounded(px(4.))
            .bg(rgb(GRAPHITE))
            .border_1()
            .border_color(rgb(LINE))
            .text_xs()
            .child(value)
            .into_any_element(),
        command_button(format!("{id}-next"), "›", false, next, cx).into_any_element(),
    ];
    if clear.is_some() {
        controls
            .push(command_button(format!("{id}-clear"), "×", false, clear, cx).into_any_element());
    }
    controls
}

/// A section of the inspector or of the layers panel.
pub fn section(title: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(12.))
        .py(px(10.))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(
            div()
                .text_xs()
                .text_color(rgb(INK))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title.into()),
        )
}
