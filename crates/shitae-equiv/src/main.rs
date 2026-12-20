//! `shitae-equiv [--components|--messages|--threads] <view.shitae> <fixtures.ron> <fixture name>`: draws the
//! fixture through the interpreter (left) and through the generated code (right), in two
//! cells of the same size at whole-pixel offsets, so `scripts/m3-equivalence.sh` can compare
//! the halves. `--components` draws the M5 example: the interpreter calls `option_row`
//! through a registry, as a launcher would; the generated code calls it directly.
//! `--messages` draws `examples/message_list.shitae`: margins, limits and scrolling;
//! `--threads` draws `examples/thread_list.shitae`: cut text, borders by side, placement.
//!
//! The generated modules are checked in and kept fresh by `shitae-gen`'s tests.

// Handler props stay unread until M4 binds them to clicks.
#[allow(dead_code)]
#[rustfmt::skip]
mod generated;

use std::path::PathBuf;
use std::process::ExitCode;

use gpui::{
    App, AppContext, Bounds, Context, Div, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, point, px, rgb, size,
};
use gpui_platform::application;
use shitae_doc::{Document, FixtureSet, PropType, Value};
use shitae_kit_gpui::Colors;
use shitae_render::{
    ComponentRegistry, DesignHooks, ShitaeTheme, render_document_with, take_argument,
};

/// Each cell's width and left edge; the script crops at `CELL_STRIDE`.
const CELL_WIDTH: f32 = 460.;
const CELL_STRIDE: f32 = 500.;
const WINDOW: (f32, f32) = (1000., 700.);

fn log(event: &str, fields: &[(&str, String)]) {
    let mut line = format!("{{\"event\":{event:?}");
    for (key, value) in fields {
        line.push_str(&format!(",{key:?}:{value:?}"));
    }
    eprintln!("{line}}}");
}

/// Whose generated module draws the right half.
#[derive(Clone, Copy, PartialEq)]
enum Example {
    QuestionCard,
    /// The M5 example, with `option_row` registered for the interpreter.
    Components,
    MessageList,
    ThreadList,
}

struct Pair {
    document: Document,
    props: Value,
    fixture: String,
    example: Example,
    hooks: DesignHooks,
    logged: bool,
}

/// The adapter `shitae-launch` writes for `option_row`, by hand: the launcher is a binary of
/// the example's own workspace, not a library this harness can link.
fn draw_option_row(mut arguments: Value) -> Result<gpui::AnyElement, String> {
    let label = take_argument::<gpui::SharedString>(&mut arguments, "label")?;
    let recommended = take_argument::<bool>(&mut arguments, "recommended")?;
    let selected = take_argument::<bool>(&mut arguments, "selected")?;
    Ok(
        question_card_components::option_row::option_row(label, recommended, selected)
            .into_any_element(),
    )
}

fn hooks(example: Example) -> DesignHooks {
    let mut registry = ComponentRegistry::default();
    if example == Example::Components {
        registry.register(
            "option_row",
            draw_option_row,
            &[
                ("label", PropType::Text),
                ("recommended", PropType::Bool),
                ("selected", PropType::Bool),
            ],
        );
    }
    DesignHooks {
        components: registry,
        ..DesignHooks::default()
    }
}

fn cell(left: f32, content: impl IntoElement) -> Div {
    div()
        .absolute()
        .top(px(20.))
        .left(px(left))
        .w(px(CELL_WIDTH))
        .child(content)
}

impl Render for Pair {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let interpreted = render_document_with(
            &self.document,
            self.props.clone(),
            &ShitaeTheme::dark(),
            &self.hooks,
        );
        let colors = Colors::dark();
        let compiled = match self.example {
            Example::QuestionCard => {
                generated::question_card_fixtures::props_from_value(&self.props)
                    .map(|props| generated::question_card::question_card(&props, &colors))
            }
            Example::Components => {
                generated::question_card_project_fixtures::props_from_value(&self.props)
                    .map(|props| generated::question_card_project::question_card(&props, &colors))
            }
            Example::MessageList => generated::message_list_fixtures::props_from_value(&self.props)
                .map(|props| generated::message_list::message_list(&props, &colors)),
            Example::ThreadList => generated::thread_list_fixtures::props_from_value(&self.props)
                .map(|props| generated::thread_list::thread_list(&props, &colors)),
        };
        if !self.logged {
            self.logged = true;
            log(
                "drawn",
                &[
                    ("fixture", self.fixture.clone()),
                    ("problems", interpreted.problems.len().to_string()),
                    ("adapter", compiled.is_some().to_string()),
                ],
            );
        }
        div()
            .size_full()
            .relative()
            .bg(rgb(0x101214))
            .child(cell(20., interpreted.element))
            .child(cell(CELL_STRIDE + 20., compiled.unwrap_or_else(div)))
    }
}

fn load() -> Result<(Document, Value, String, Example), String> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from).peekable();
    let mut flag = |name: &str| args.next_if(|arg| arg.as_os_str() == name).is_some();
    let example = if flag("--components") {
        Example::Components
    } else if flag("--messages") {
        Example::MessageList
    } else if flag("--threads") {
        Example::ThreadList
    } else {
        Example::QuestionCard
    };
    let usage = "usage: shitae-equiv [--components|--messages|--threads] <view.shitae> <fixtures.ron> <fixture name>";
    let (Some(document), Some(fixtures), Some(name)) = (args.next(), args.next(), args.next())
    else {
        return Err(usage.to_owned());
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
    Ok((document, props, name, example))
}

fn main() -> ExitCode {
    let (document, props, fixture, example) = match load() {
        Ok(loaded) => loaded,
        Err(message) => {
            log("start_failed", &[("error", message)]);
            return ExitCode::from(2);
        }
    };
    application().run(move |cx: &mut App| {
        // As off-screen pictures smooth text (scripts/shot-proof.sh compares the two).
        if std::env::var_os("SHITAE_EQUIV_GRAY").is_some() {
            cx.set_text_rendering_mode(gpui::TextRenderingMode::Grayscale);
        }
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(WINDOW.0), px(WINDOW.1)));
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| Pair {
                    document,
                    props,
                    fixture,
                    example,
                    hooks: hooks(example),
                    logged: false,
                })
            },
        );
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                log("open_window_failed", &[("error", format!("{error:#}"))]);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    ExitCode::SUCCESS
}
