//! Style ops applied to a GPUI element at runtime. Each arm is the call `shitae-gen` (M3)
//! will print for the same op, with the scale values from `shitae_doc::style`.

use gpui::{DefiniteLength, FontWeight, Styled, px, relative, rems};
use shitae_doc::StyleOp;
use shitae_doc::style::{
    Align, BorderWidth, Justify, Radius, SHARE_WHOLE, Shadow, Size, Space, TextSize,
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

fn apply_op<E: Styled>(element: E, op: &StyleOp, theme: &ShitaeTheme, value: Option<i64>) -> E {
    match op {
        StyleOp::Gap(space) => element.gap(length(*space)),
        StyleOp::P(space) => element.p(length(*space)),
        StyleOp::Px(space) => element.px(length(*space)),
        StyleOp::Py(space) => element.py(length(*space)),
        StyleOp::Pt(space) => element.pt(length(*space)),
        StyleOp::Pb(space) => element.pb(length(*space)),
        StyleOp::Pl(space) => element.pl(length(*space)),
        StyleOp::Pr(space) => element.pr(length(*space)),
        StyleOp::W(Size::Full) => element.w_full(),
        StyleOp::W(Size::Auto) => element.w_auto(),
        StyleOp::W(Size::Px(value)) => element.w(px(*value)),
        StyleOp::W(Size::Share(_)) => match value {
            Some(value) => element.w(share(value)),
            None => element,
        },
        StyleOp::H(Size::Share(_)) => match value {
            Some(value) => element.h(share(value)),
            None => element,
        },
        StyleOp::H(Size::Full) => element.h_full(),
        StyleOp::H(Size::Auto) => element.h_auto(),
        StyleOp::H(Size::Px(value)) => element.h(px(*value)),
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
        StyleOp::FlexNone => element.flex_none(),
        StyleOp::Weight(weight) => element.font_weight(FontWeight(weight.value())),
    }
}
