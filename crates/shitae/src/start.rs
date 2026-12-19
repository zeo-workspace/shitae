//! The first window, when no design was named: start a new one, open one, or go back to a
//! recent one. What the application menu opens.

use std::path::PathBuf;

use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Div, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Render, SharedString, Stateful, StatefulInteractiveElement, Styled, Window,
    div, px, rgb,
};
use shitae_render::{ComponentRegistry, ShitaeTheme};

use crate::log::log_event;
use crate::recent::{read_recent, state_dir};
use crate::template::Template;
use crate::widgets::{GRAPHITE, INK, LINE, MUTED, PANEL, PENCIL, PENCIL_SOFT, WARN};
use crate::{fixtures_beside, open_editor};

pub struct StartScreen {
    recent: Vec<PathBuf>,
    /// Why the last attempt did not open anything.
    problem: Option<String>,
    components: ComponentRegistry,
    theme: ShitaeTheme,
    window: AnyWindowHandle,
}

impl StartScreen {
    pub fn new(
        problem: Option<String>,
        components: ComponentRegistry,
        theme: ShitaeTheme,
        window: &Window,
    ) -> Self {
        let recent = state_dir()
            .map(|dir| read_recent(&dir))
            .transpose()
            .inspect_err(|error| log_event("recent_failed", &[("error", error.to_string())]))
            .ok()
            .flatten()
            .unwrap_or_default();
        StartScreen {
            recent,
            problem,
            components,
            theme,
            window: window.window_handle(),
        }
    }

    fn open(&mut self, document: PathBuf, cx: &mut Context<Self>) {
        match fixtures_beside(&document) {
            Ok(fixtures) => open_editor(
                (document, fixtures),
                self.components.clone(),
                self.theme.clone(),
                Some(self.window),
                cx,
            ),
            Err(problem) => self.fail(problem, cx),
        }
    }

    fn fail(&mut self, problem: String, cx: &mut Context<Self>) {
        log_event("start_screen_failed", &[("error", problem.clone())]);
        self.problem = Some(problem);
        cx.notify();
    }

    fn choose_new(&mut self, template: Template, cx: &mut Context<Self>) {
        let directory = std::env::home_dir().unwrap_or_default();
        let chosen = cx.prompt_for_new_path(&directory, Some(template.file_name()));
        cx.spawn(async move |this, cx| {
            let answer = chosen.await;
            let shown = this.update(cx, |start, cx| match answer {
                Ok(Ok(Some(path))) => match template.write(&path) {
                    Ok(document) => start.open(document, cx),
                    Err(problem) => start.fail(problem, cx),
                },
                Ok(Err(error)) => {
                    start.fail(format!("The file dialog did not open: {error:#}"), cx)
                }
                // Cancelled.
                Ok(Ok(None)) | Err(_) => {}
            });
            if shown.is_err() {
                log_event("start_screen_closed", &[]);
            }
        })
        .detach();
    }

    fn choose_existing(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn(async move |this, cx| {
            let answer = chosen.await;
            let shown = this.update(cx, |start, cx| match answer {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        start.open(path, cx);
                    }
                }
                Ok(Err(error)) => {
                    start.fail(format!("The file dialog did not open: {error:#}"), cx)
                }
                Ok(Ok(None)) | Err(_) => {}
            });
            if shown.is_err() {
                log_event("start_screen_closed", &[]);
            }
        })
        .detach();
    }
}

fn heading(text: &'static str) -> Div {
    div().text_sm().text_color(rgb(MUTED)).child(text)
}

fn choice(id: impl Into<SharedString>, title: String, detail: String) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_3()
        .py_2()
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(PENCIL_SOFT)))
        .child(div().text_color(rgb(INK)).child(title))
        .child(
            div()
                .text_xs()
                .text_color(rgb(MUTED))
                .truncate()
                .child(detail),
        )
}

fn recent_list(start: &StartScreen, cx: &mut Context<StartScreen>) -> AnyElement {
    if start.recent.is_empty() {
        return div()
            .px_3()
            .text_sm()
            .text_color(rgb(MUTED))
            .child("The designs you open will be listed here.")
            .into_any_element();
    }
    let rows = start.recent.iter().enumerate().map(|(index, path)| {
        let name = path
            .file_stem()
            .map_or(String::new(), |stem| stem.to_string_lossy().into_owned());
        let folder = path
            .parent()
            .map_or(String::new(), |parent| parent.display().to_string());
        let path = path.clone();
        choice(format!("recent-{index}"), name, folder)
            .on_click(cx.listener(move |start, _, _, cx| start.open(path.clone(), cx)))
    });
    div()
        .flex()
        .flex_col()
        .children(rows.collect::<Vec<_>>())
        .into_any_element()
}

impl Render for StartScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let templates = [
            (Template::Empty, "Empty screen", "A column with one text"),
            (
                Template::QuestionCard,
                "Question card",
                "Options, buttons and six examples",
            ),
            (
                Template::MessageList,
                "Message list",
                "Scrolling, limits and margins",
            ),
        ]
        .map(|(template, title, detail)| {
            choice(template.file_name(), title.to_owned(), detail.to_owned())
                .on_click(cx.listener(move |start, _, _, cx| start.choose_new(template, cx)))
        });
        let open = div()
            .id("open")
            .px_4()
            .py_2()
            .rounded(px(8.))
            .bg(rgb(PENCIL))
            .text_color(rgb(GRAPHITE))
            .cursor_pointer()
            .child("Open a design")
            .on_click(cx.listener(|start, _, _, cx| start.choose_existing(cx)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(GRAPHITE))
            .text_color(rgb(INK))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_6()
                    .py_5()
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .bg(rgb(PANEL))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_xl().text_color(rgb(PENCIL)).child("下絵 Shitae"))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(MUTED))
                                    .child("Draw a GPUI screen, get the Rust"),
                            ),
                    )
                    .child(open),
            )
            .children(self.problem.clone().map(|problem| {
                div()
                    .px_6()
                    .py_2()
                    .text_sm()
                    .text_color(rgb(WARN))
                    .child(problem)
            }))
            .child(
                div()
                    .id("start-lists")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_row()
                    .gap_6()
                    .p_6()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(heading("Start a new one from"))
                            .children(templates),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(heading("Recent"))
                            .child(recent_list(self, cx)),
                    ),
            )
    }
}

/// Opens the start window, with what went wrong before it, if anything did.
pub fn open_start(
    problem: Option<String>,
    components: ComponentRegistry,
    theme: ShitaeTheme,
    cx: &mut App,
) {
    crate::open_window((760., 520.), "Shitae", None, cx, move |window, _| {
        StartScreen::new(problem, components, theme, window)
    });
}
