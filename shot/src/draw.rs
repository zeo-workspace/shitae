//! One example of a design, drawn off screen and cut to its own size.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AppContext, Bounds, Context, HeadlessAppContext, Hsla, IntoElement, ParentElement, Pixels,
    Render, Size, Styled, Window, div, px, rgb, size,
};
use image::RgbaImage;
use shitae_doc::style::{Size as NodeSize, StyleOp};
use shitae_doc::{Document, Value};
use shitae_render::{DesignHooks, ShitaeTheme, render_document_with};

/// Around the view, so its shadow is in the picture.
const MARGIN: f32 = 16.;
/// The States gallery's cell, for a view that does not fix its own width.
const WIDTH: f32 = 440.;
/// 8000 pixels at 2x, under the 8192 that any graphics card takes.
const TALLEST: f32 = 4000.;
/// Behind the view when the theme has no `background` token.
const BEHIND: u32 = 0x1d2026;

pub struct Picture {
    pub image: RgbaImage,
    pub problems: Vec<String>,
}

struct Example {
    document: Rc<Document>,
    props: Value,
    theme: ShitaeTheme,
    hooks: DesignHooks,
    width: f32,
    /// Where the view was laid out, for the second, exact window.
    drawn: Rc<Cell<Option<Bounds<Pixels>>>>,
    problems: Rc<Cell<Vec<String>>>,
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let view =
            render_document_with(&self.document, self.props.clone(), &self.theme, &self.hooks);
        self.problems.set(view.problems);
        let drawn = self.drawn.clone();
        let behind: Hsla = self
            .theme
            .token("background")
            .unwrap_or_else(|| rgb(BEHIND).into());
        div().size_full().bg(behind).child(
            div()
                .absolute()
                .top(px(MARGIN))
                .left(px(MARGIN))
                .w(px(self.width))
                .on_children_prepainted(move |bounds, _, _| drawn.set(bounds.first().copied()))
                .child(view.element),
        )
    }
}

#[cfg(not(feature = "bgra-pictures"))]
fn rgba(image: RgbaImage) -> Option<RgbaImage> {
    Some(image)
}

#[cfg(feature = "bgra-pictures")]
fn rgba(image: gpui::BgraImage) -> Option<RgbaImage> {
    let size = image.size();
    let (width, height) = (
        u32::try_from(size.width.0).ok()?,
        u32::try_from(size.height.0).ok()?,
    );
    let mut bytes = image.into_bytes();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    RgbaImage::from_raw(width, height, bytes)
}

fn width_of(document: &Document) -> f32 {
    document
        .root
        .style
        .iter()
        .find_map(|op| match op {
            StyleOp::W(NodeSize::Px(width)) => Some(*width),
            _ => None,
        })
        .unwrap_or(WIDTH)
}

/// `width` is the space the view gets; by default its own fixed width.
pub fn draw(
    cx: &mut HeadlessAppContext,
    document: &Rc<Document>,
    props: &Value,
    theme: &ShitaeTheme,
    hooks: &DesignHooks,
    (width, scale): (Option<f32>, f32),
) -> Result<Picture, String> {
    let width = width.unwrap_or_else(|| width_of(document));
    let drawn = Rc::new(Cell::new(None));
    let problems = Rc::new(Cell::new(Vec::new()));
    let mut frame = |window_size: Size<Pixels>, picture: bool| {
        let example = Example {
            document: document.clone(),
            props: props.clone(),
            theme: theme.clone(),
            hooks: hooks.clone(),
            width,
            drawn: drawn.clone(),
            problems: problems.clone(),
        };
        let window = cx
            .open_window(window_size, |_, cx| cx.new(|_| example))
            .map_err(|error| format!("opening an off-screen window: {error:#}"))?;
        cx.simulate_window_scale_factor_change(window.into(), scale);
        cx.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
            let image = picture.then(|| window.render_to_image()).transpose();
            window.remove_window();
            image
        })
        .and_then(|image| image)
        .map_err(|error| format!("drawing off screen: {error:#}"))
    };
    // The height is known only after a layout: one tall window measures, a second one fits.
    frame(size(px(width + 2. * MARGIN), px(TALLEST)), false)?;
    let bounds = drawn.get().ok_or("the view drew nothing")?;
    let fitting = |end: Pixels, least: f32| (f32::from(end).ceil() + MARGIN).max(least);
    let across = fitting(bounds.right(), width + 2. * MARGIN).min(TALLEST);
    let down = fitting(bounds.bottom(), 2. * MARGIN);
    let mut found = problems.take();
    if down > TALLEST {
        found.push(format!("taller than {TALLEST} px: the picture is cut"));
    }
    let image = frame(size(px(across), px(down.min(TALLEST))), true)?
        .and_then(rgba)
        .ok_or("no picture came back")?;
    Ok(Picture {
        image,
        problems: found,
    })
}
