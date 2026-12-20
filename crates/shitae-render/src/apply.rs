//! Style ops applied to a GPUI element at runtime. Each arm is the call `shitae-gen` (M3)
//! will print for the same op, with the scale values from `shitae_doc::style`.

use gpui::{DefiniteLength, FontWeight, Length, Overflow, Styled, px, relative, rems};
use shitae_doc::StyleOp;
use shitae_doc::style::{
    Align, BorderWidth, Justify, Radius, SHARE_WHOLE, Shadow, Size, Space, TextAlign, TextSize,
};

use crate::theme::ShitaeTheme;

/// `read` evaluates an op's expression in the node's scope; `None` means it failed (and was
/// reported): the size is then left out, and the color drawn as a missing token.
pub fn apply_ops<E: Styled>(
    mut element: E,
    ops: &[StyleOp],
    theme: &ShitaeTheme,
    read: &mut dyn FnMut(&str) -> Option<i64>,
) -> E {
    for op in ops {
        let value = op.expression().and_then(&mut *read);
        element = apply_op(element, op, theme, value);
    }
    element
}

fn length(space: Space) -> DefiniteLength {
    match space {
        Space::S1px => px(1.).into(),
        _ => rems(space.rems()).into(),
    }
}

/// A `Size::Share` value as GPUI's fraction of the parent.
#[allow(clippy::cast_precision_loss)]
fn share(value: i64) -> DefiniteLength {
    relative(value as f32 / SHARE_WHOLE as f32)
}

/// A size as GPUI's length; `None` when its expression failed.
fn dimension(size: &Size, value: Option<i64>) -> Option<Length> {
    match size {
        Size::Full => Some(relative(1.).into()),
        Size::Auto => Some(Length::Auto),
        Size::Px(value) => Some(px(*value).into()),
        Size::Share(_) => value.map(|value| share(value).into()),
    }
}

fn sized<E>(element: E, length: Option<Length>, set: impl FnOnce(E, Length) -> E) -> E {
    match length {
        Some(length) => set(element, length),
        None => element,
    }
}

fn apply_op<E: Styled>(mut element: E, op: &StyleOp, theme: &ShitaeTheme, value: Option<i64>) -> E {
    match op {
        StyleOp::Gap(space) => element.gap(length(*space)),
        StyleOp::P(space) => element.p(length(*space)),
        StyleOp::Px(space) => element.px(length(*space)),
        StyleOp::Py(space) => element.py(length(*space)),
        StyleOp::Pt(space) => element.pt(length(*space)),
        StyleOp::Pb(space) => element.pb(length(*space)),
        StyleOp::Pl(space) => element.pl(length(*space)),
        StyleOp::Pr(space) => element.pr(length(*space)),
        StyleOp::M(space) => element.m(length(*space)),
        StyleOp::Mx(space) => element.mx(length(*space)),
        StyleOp::My(space) => element.my(length(*space)),
        StyleOp::Mt(space) => element.mt(length(*space)),
        StyleOp::Mb(space) => element.mb(length(*space)),
        StyleOp::Ml(space) => element.ml(length(*space)),
        StyleOp::Mr(space) => element.mr(length(*space)),
        StyleOp::W(size) => sized(element, dimension(size, value), |e, to| e.w(to)),
        StyleOp::H(size) => sized(element, dimension(size, value), |e, to| e.h(to)),
        StyleOp::MinW(size) => sized(element, dimension(size, value), |e, to| e.min_w(to)),
        StyleOp::MinH(size) => sized(element, dimension(size, value), |e, to| e.min_h(to)),
        StyleOp::MaxW(size) => sized(element, dimension(size, value), |e, to| e.max_w(to)),
        StyleOp::MaxH(size) => sized(element, dimension(size, value), |e, to| e.max_h(to)),
        StyleOp::Grow => element.flex_grow(1.0),
        StyleOp::Align(Align::Start) => element.items_start(),
        StyleOp::Align(Align::Center) => element.items_center(),
        StyleOp::Align(Align::End) => element.items_end(),
        StyleOp::Justify(Justify::Start) => element.justify_start(),
        StyleOp::Justify(Justify::Center) => element.justify_center(),
        StyleOp::Justify(Justify::End) => element.justify_end(),
        StyleOp::Justify(Justify::Between) => element.justify_between(),
        StyleOp::Bg(color) => element.bg(theme.resolve(color, value)),
        StyleOp::TextColor(color) => element.text_color(theme.resolve(color, value)),
        StyleOp::BorderColor(color) => element.border_color(theme.resolve(color, value)),
        StyleOp::Border(BorderWidth::W1) => element.border_1(),
        StyleOp::Border(BorderWidth::W2) => element.border_2(),
        StyleOp::Rounded(Radius::None) => element.rounded_none(),
        StyleOp::Rounded(Radius::Xs) => element.rounded_xs(),
        StyleOp::Rounded(Radius::Sm) => element.rounded_sm(),
        StyleOp::Rounded(Radius::Md) => element.rounded_md(),
        StyleOp::Rounded(Radius::Lg) => element.rounded_lg(),
        StyleOp::Rounded(Radius::Xl) => element.rounded_xl(),
        StyleOp::Rounded(Radius::Full) => element.rounded_full(),
        StyleOp::TextSize(TextSize::Xs) => element.text_xs(),
        StyleOp::TextSize(TextSize::Sm) => element.text_sm(),
        StyleOp::TextSize(TextSize::Base) => element.text_base(),
        StyleOp::TextSize(TextSize::Lg) => element.text_lg(),
        StyleOp::TextSize(TextSize::Xl) => element.text_xl(),
        StyleOp::Shadow(Shadow::Sm) => element.shadow_sm(),
        StyleOp::Shadow(Shadow::Md) => element.shadow_md(),
        StyleOp::Shadow(Shadow::Lg) => element.shadow_lg(),
        StyleOp::OverflowHidden => element.overflow_hidden(),
        // `overflow_x_scroll()` sets the same field, but only on an element that has its id
        // already; the renderer gives the id last.
        StyleOp::ScrollX => {
            element.style().overflow.x = Some(Overflow::Scroll);
            element
        }
        StyleOp::ScrollY => {
            element.style().overflow.y = Some(Overflow::Scroll);
            element
        }
        StyleOp::FlexNone => element.flex_none(),
        StyleOp::Fill => element.flex_1(),
        StyleOp::Wrap => element.flex_wrap(),
        StyleOp::Truncate => element.truncate(),
        StyleOp::AlignText(TextAlign::Left) => element.text_left(),
        StyleOp::AlignText(TextAlign::Center) => element.text_center(),
        StyleOp::AlignText(TextAlign::Right) => element.text_right(),
        StyleOp::Italic => element.italic(),
        StyleOp::Mono => element.font_family(theme.mono_font()),
        StyleOp::Opacity(percent) => element.opacity(f32::from(*percent) / 100.),
        StyleOp::Pointer => element.cursor_pointer(),
        StyleOp::BorderT(BorderWidth::W1) => element.border_t_1(),
        StyleOp::BorderT(BorderWidth::W2) => element.border_t_2(),
        StyleOp::BorderR(BorderWidth::W1) => element.border_r_1(),
        StyleOp::BorderR(BorderWidth::W2) => element.border_r_2(),
        StyleOp::BorderB(BorderWidth::W1) => element.border_b_1(),
        StyleOp::BorderB(BorderWidth::W2) => element.border_b_2(),
        StyleOp::BorderL(BorderWidth::W1) => element.border_l_1(),
        StyleOp::BorderL(BorderWidth::W2) => element.border_l_2(),
        StyleOp::Absolute => element.absolute(),
        StyleOp::Top(space) => element.top(length(*space)),
        StyleOp::Right(space) => element.right(length(*space)),
        StyleOp::Bottom(space) => element.bottom(length(*space)),
        StyleOp::Left(space) => element.left(length(*space)),
        StyleOp::Weight(weight) => element.font_weight(FontWeight(weight.value())),
    }
}
