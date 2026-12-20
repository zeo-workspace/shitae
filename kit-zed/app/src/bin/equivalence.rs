//! `equivalence <view.shitae> <fixtures.ron> <fixture name>`: one state of the Context Usage card
//! drawn three times, side by side: Zeo's hand-written code, Shitae's canvas, the generated code.
//! `scripts/kit-zed-equivalence.sh` compares the three pixel for pixel.

use std::path::PathBuf;
use std::process::ExitCode;

use assets::Assets;
use gpui::{
    App, AppContext, Bounds, Context, Div, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, px, rgb, size,
};
use shitae::{ComponentRegistry, ShitaeTheme, Value, log_event};
use shitae_doc::{Document, FixtureSet};
use shitae_kit_zed::generated::{
    context_usage, context_usage_fixtures, thread_row, thread_row_fixtures,
};
use shitae_kit_zed::{components, original_context_usage, set_up};
use shitae_render::{DesignHooks, render_document_with};

/// The script crops at these: cells 440 wide, 460 apart, the first 20 from the left.
const CELL_WIDTH: f32 = 440.;
const CELL_STRIDE: f32 = 460.;
const CELL_LEFT: f32 = 20.;
const WINDOW: (f32, f32) = (1400., 320.);

struct Cells {
    document: Document,
    props: Value,
    theme: ShitaeTheme,
    hooks: DesignHooks,
    logged: bool,
}

/// Positions are counted, not accumulated, so every cell sits on whole pixels.
fn cell(position: u8, content: impl IntoElement) -> Div {
    div()
        .absolute()
        .top(px(20.))
        .left(px(CELL_LEFT + CELL_STRIDE * f32::from(position)))
        .w(px(CELL_WIDTH))
        .flex()
        .flex_col()
        .child(content)
}

impl Render for Cells {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let canvas =
            render_document_with(&self.document, self.props.clone(), &self.theme, &self.hooks);
        // Left: the hand-written card where there is one, or a second drawing of the generated
        // view. Right: the generated view.
        let drawn = match self.document.name.as_str() {
            "thread_row" => thread_row_fixtures::props_from_value(&self.props).map(|props| {
                (
                    thread_row::thread_row(&props, cx).into_any_element(),
                    thread_row::thread_row(&props, cx).into_any_element(),
                )
            }),
            _ => context_usage_fixtures::props_from_value(&self.props).map(|props| {
                (
                    original_context_usage::context_usage(&props, cx).into_any_element(),
                    context_usage::context_usage(&props, cx).into_any_element(),
                )
            }),
        };
        if !self.logged {
            self.logged = true;
            log_event(
                "drawn",
                &[
                    ("problems", canvas.problems.join("; ")),
                    ("props", drawn.is_some().to_string()),
                ],
            );
        }
        let (left, right) = drawn.unzip();
        div()
            .size_full()
            .relative()
            .bg(rgb(0x101214))
            .children(left.map(|view| cell(0, view)))
            .child(cell(1, canvas.element))
            .children(right.map(|view| cell(2, view)))
    }
}

fn load() -> Result<(Document, Value), String> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(document), Some(fixtures), Some(name)) = (args.next(), args.next(), args.next())
    else {
        return Err("usage: equivalence <view.shitae> <fixtures.ron> <fixture name>".to_owned());
    };
    let read = |path: &PathBuf| {
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let document = Document::from_ron(&read(&document)?).map_err(|error| error.to_string())?;
    let fixtures = FixtureSet::from_ron(&read(&fixtures)?).map_err(|error| error.to_string())?;
    let name = name.display().to_string();
    let fixture = fixtures
        .fixtures
        .iter()
        .find(|fixture| fixture.name == name)
        .ok_or_else(|| format!("no fixture named {name:?}"))?;
    let props = fixture.bound_props(&document.props);
    Ok((document, props))
}

fn fail(event: &str, error: String) {
    log_event(event, &[("error", error)]);
}

fn main() -> ExitCode {
    let (document, props) = match load() {
        Ok(loaded) => loaded,
        Err(error) => {
            fail("load_failed", error);
            return ExitCode::from(2);
        }
    };
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            let theme = match set_up(cx) {
                Ok(theme) => theme,
                Err(error) => {
                    fail("set_up_failed", error);
                    cx.quit();
                    return;
                }
            };
            let mut registry = ComponentRegistry::default();
            components::register(&mut registry);
            let hooks = DesignHooks {
                components: registry,
                ..DesignHooks::default()
            };
            let bounds = Bounds::new(point(px(0.), px(0.)), size(px(WINDOW.0), px(WINDOW.1)));
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_, cx| {
                    cx.new(|_| Cells {
                        document,
                        props,
                        theme,
                        hooks,
                        logged: false,
                    })
                },
            );
            cx.spawn(async move |cx| {
                if let Err(error) = opening.await {
                    fail("open_window_failed", format!("{error:#}"));
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
    ExitCode::SUCCESS
}
