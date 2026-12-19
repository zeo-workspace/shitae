//! The window: title bar (mode tabs, undo/redo/save, the unsaved marker), the banners, and
//! the body of the current mode.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, rgb,
};

use crate::bindings::{bindings_panel, props_panel};
use crate::design::{canvas, layers_panel};
use crate::editor::{Editor, Mode, Open, Redo, Save, Undo};
use crate::gallery::states_view;
use crate::node_panel::node_panel;
use crate::recovery::recovery_banner;
use crate::widgets::{GRAPHITE, INK, LINE, MUTED, PANEL, PENCIL, WARN, button};

use crate::widgets::EditorHandler as Handler;

fn mode_tab(
    label: &'static str,
    mode: Mode,
    editor: &Editor,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let handler: Handler = Box::new(move |editor, _, cx| {
        editor.mode = mode;
        cx.notify();
    });
    button(
        format!("mode-{label}"),
        label,
        editor.mode == mode,
        Some(handler),
        cx,
    )
    .into_any_element()
}

fn title_bar(editor: &Editor, cx: &mut Context<Editor>) -> impl IntoElement {
    let name = editor
        .document
        .as_ref()
        .map_or("no document".to_owned(), |doc| doc.name.clone());
    let file = editor
        .document_path
        .file_name()
        .map_or(String::new(), |f| f.to_string_lossy().into_owned());
    let undo: Option<Handler> = editor.history.can_undo().then(|| {
        Box::new(
            |editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>| {
                editor.undo(&Undo, window, cx)
            },
        ) as Handler
    });
    let redo: Option<Handler> = editor.history.can_redo().then(|| {
        Box::new(
            |editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>| {
                editor.redo(&Redo, window, cx)
            },
        ) as Handler
    });
    let save: Option<Handler> = editor.dirty.then(|| {
        Box::new(
            |editor: &mut Editor, window: &mut Window, cx: &mut Context<Editor>| {
                editor.save(&Save, window, cx)
            },
        ) as Handler
    });
    let tabs = vec![
        mode_tab("Design", Mode::Design, editor, cx),
        mode_tab("States", Mode::States, editor, cx),
        mode_tab("Bindings", Mode::Bindings, editor, cx),
    ];
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(rgb(LINE))
        .bg(rgb(PANEL))
        .text_sm()
        .child(
            div()
                .id("start-screen")
                .text_color(rgb(PENCIL))
                .cursor_pointer()
                .child("下絵 Shitae")
                .on_click(cx.listener(|editor, _, window, cx| {
                    editor.open_another(&Open, window, cx);
                })),
        )
        .child(SharedString::from(format!("{file} · {name}")))
        .child(div().flex().flex_row().gap_1().children(tabs))
        // After the tabs, not before: appearing on the first edit, it must not move them.
        .child(
            div()
                .text_color(rgb(WARN))
                .child(if editor.dirty { "● unsaved" } else { "" }),
        )
        .child(div().flex_1())
        // In the bar, not a banner: a banner appearing on save would shift the whole layout.
        .child(
            div()
                .text_xs()
                .text_color(rgb(MUTED))
                .child(SharedString::from(
                    editor.notice.clone().unwrap_or_default(),
                )),
        )
        .child(button("undo", "Undo", false, undo, cx))
        .child(button("redo", "Redo", false, redo, cx))
        .child(button("save", "Save", false, save, cx))
}

fn banners(editor: &Editor) -> Vec<AnyElement> {
    let mut lines: Vec<(u32, String)> = Vec::new();
    if editor.conflict {
        lines.push((WARN, "The file changed on disk; your unsaved edits are kept and the next save overwrites it.".to_owned()));
    }
    if let Some(error) = &editor.load_error {
        lines.push((
            WARN,
            format!("Last load failed, showing the last good document: {error}"),
        ));
    }
    lines.extend(
        editor
            .warnings
            .iter()
            .map(|warning| (WARN, warning.clone())),
    );
    lines
        .into_iter()
        .map(|(color, text)| {
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(rgb(color))
                .border_b_1()
                .border_color(rgb(LINE))
                .child(SharedString::from(text))
                .into_any_element()
        })
        .collect()
}

impl Render for Editor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.mode {
            Mode::Design => div()
                .flex_1()
                .flex()
                .flex_row()
                .min_h_0()
                .child(layers_panel(self, cx))
                .child(canvas(self, false, cx))
                .child(node_panel(self, cx)),
            Mode::States => div().flex_1().flex().min_h_0().child(states_view(self)),
            Mode::Bindings => div()
                .flex_1()
                .flex()
                .flex_row()
                .min_h_0()
                .child(props_panel(self, cx))
                .child(canvas(self, true, cx))
                .child(bindings_panel(self, cx)),
        };
        div()
            .track_focus(&self.focus)
            .key_context("ShitaeEditor")
            .on_action(cx.listener(Editor::undo))
            .on_action(cx.listener(Editor::redo))
            .on_action(cx.listener(Editor::save))
            .on_action(cx.listener(Editor::open_another))
            .on_key_down(cx.listener(Editor::key_down))
            // A drag released anywhere ends; the canvas mark must not outlive it.
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|editor, _, _, cx| editor.clear_drop_hover(cx)),
            )
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(GRAPHITE))
            .text_color(rgb(INK))
            .child(title_bar(self, cx))
            .children(recovery_banner(self, cx))
            .children(banners(self))
            .child(body)
    }
}
