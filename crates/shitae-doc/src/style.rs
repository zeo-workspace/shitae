//! Style ops: each variant is exactly one GPUI `Styled` call. The renderer applies them at
//! runtime and the code generator (M3) prints them, so both read the scale values and the
//! method suffixes from here — the one table that keeps the canvas and the code in step.
//!
//! The scales are GPUI 0.3.0's own, from `gpui-macros-0.3.0/src/styles.rs`
//! (`box_style_suffixes`, `corner_suffixes`) and `gpui-0.3.0/src/styled.rs` (text sizes).

use serde::{Deserialize, Serialize};

/// One styling call on an element, e.g. `Gap(S1)` is `.gap_1()`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum StyleOp {
    Gap(Space),
    P(Space),
    Px(Space),
    Py(Space),
    Pt(Space),
    Pb(Space),
    Pl(Space),
    Pr(Space),
    M(Space),
    Mx(Space),
    My(Space),
    Mt(Space),
    Mb(Space),
    Ml(Space),
    Mr(Space),
    W(Size),
    H(Size),
    MinW(Size),
    MinH(Size),
    MaxW(Size),
    MaxH(Size),
    Grow,
    Align(Align),
    Justify(Justify),
    Bg(Color),
    TextColor(Color),
    BorderColor(Color),
    Border(BorderWidth),
    Rounded(Radius),
    TextSize(TextSize),
    Weight(Weight),
    Shadow(Shadow),
    OverflowHidden,
    /// Content wider than the element scrolls sideways. Needs a limit on the width.
    ScrollX,
    /// Content taller than the element scrolls. Needs a limit on the height.
    ScrollY,
    /// Neither grows nor shrinks, e.g. a swatch beside a long name.
    FlexNone,
    /// Takes the space its siblings leave, whatever its own content needs.
    Fill,
    /// Children that do not fit continue on the next line.
    Wrap,
    /// One line, cut with "…" where it does not fit. In a row the node also needs `MinW(Px(0))`.
    Truncate,
    AlignText(TextAlign),
    Italic,
    /// The project's monospaced font.
    Mono,
    /// In hundredths: 100 is opaque.
    Opacity(u8),
    /// The hand, over something that can be clicked.
    Pointer,
    BorderT(BorderWidth),
    BorderR(BorderWidth),
    BorderB(BorderWidth),
    BorderL(BorderWidth),
    /// Out of the flow, placed against its parent with `Top`, `Right`, `Bottom` and `Left`.
    Absolute,
    Top(Space),
    Right(Space),
    Bottom(Space),
    Left(Space),
}

impl StyleOp {
    /// The expression this op reads its value from, if it is not fixed. Always an int.
    pub fn expression(&self) -> Option<&str> {
        match self {
            StyleOp::W(Size::Share(source))
            | StyleOp::H(Size::Share(source))
            | StyleOp::MinW(Size::Share(source))
            | StyleOp::MinH(Size::Share(source))
            | StyleOp::MaxW(Size::Share(source))
            | StyleOp::MaxH(Size::Share(source)) => Some(source),
            StyleOp::Bg(Color::Palette(source))
            | StyleOp::TextColor(Color::Palette(source))
            | StyleOp::BorderColor(Color::Palette(source)) => Some(source),
            _ => None,
        }
    }

    /// Whether the op makes its element scroll: GPUI then needs an id to keep the position.
    pub fn scrolls(&self) -> bool {
        matches!(self, StyleOp::ScrollX | StyleOp::ScrollY)
    }
}

/// GPUI's spacing scale: the suffix of `gap_1p5`, `px_2`… and its length in rems.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    S0,
    /// One pixel at any font size (`gap_px`), not a step of the rem scale.
    S1px,
    S0p5,
    S1,
    S1p5,
    S2,
    S2p5,
    S3,
    S3p5,
    S4,
    S5,
    S6,
    S8,
}

impl Space {
    /// The whole scale, smallest first (the inspector's steppers walk it).
    pub const ALL: [Space; 13] = [
        Space::S0,
        Space::S1px,
        Space::S0p5,
        Space::S1,
        Space::S1p5,
        Space::S2,
        Space::S2p5,
        Space::S3,
        Space::S3p5,
        Space::S4,
        Space::S5,
        Space::S6,
        Space::S8,
    ];

    /// The method suffix GPUI uses (`gap_<suffix>`).
    pub fn suffix(self) -> &'static str {
        match self {
            Space::S0 => "0",
            Space::S1px => "px",
            Space::S0p5 => "0p5",
            Space::S1 => "1",
            Space::S1p5 => "1p5",
            Space::S2 => "2",
            Space::S2p5 => "2p5",
            Space::S3 => "3",
            Space::S3p5 => "3p5",
            Space::S4 => "4",
            Space::S5 => "5",
            Space::S6 => "6",
            Space::S8 => "8",
        }
    }

    /// The length in rems (1 rem = 16 px at GPUI's default rem size); `S0` is 0 px. `S1px` is
    /// one pixel whatever the rem size, so a renderer must not scale it.
    pub fn rems(self) -> f32 {
        match self {
            Space::S0 => 0.0,
            Space::S1px => 0.0625,
            Space::S0p5 => 0.125,
            Space::S1 => 0.25,
            Space::S1p5 => 0.375,
            Space::S2 => 0.5,
            Space::S2p5 => 0.625,
            Space::S3 => 0.75,
            Space::S3p5 => 0.875,
            Space::S4 => 1.0,
            Space::S5 => 1.25,
            Space::S6 => 1.5,
            Space::S8 => 2.0,
        }
    }
}

/// A width or height.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Size {
    Full,
    Auto,
    Px(f32),
    /// A share of the parent, read from data: an int expression in ten-thousandths
    /// (`SHARE_WHOLE` is all of it), since expressions have no fractions.
    Share(String),
}

/// What a `Size::Share` expression yields for the whole parent.
pub const SHARE_WHOLE: i64 = 10_000;

/// GPUI's shadow scale (`shadow_sm`...).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shadow {
    Sm,
    Md,
    Lg,
}

impl Shadow {
    pub fn suffix(self) -> &'static str {
        match self {
            Shadow::Sm => "sm",
            Shadow::Md => "md",
            Shadow::Lg => "lg",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
}

/// A color: a named token of the active theme (the default — it follows every theme),
/// a fixed sRGB value, or none.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Color {
    Theme(String),
    /// The theme's palette by position, read from data: an int expression. Past the end it
    /// starts over, so any number has a color.
    Palette(String),
    Rgb(u32),
    Transparent,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderWidth {
    W1,
    W2,
}

impl BorderWidth {
    pub fn px(self) -> f32 {
        match self {
            BorderWidth::W1 => 1.0,
            BorderWidth::W2 => 2.0,
        }
    }
}

/// GPUI's corner scale (`rounded_md`…).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radius {
    None,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Full,
}

impl Radius {
    pub const ALL: [Radius; 7] = [
        Radius::None,
        Radius::Xs,
        Radius::Sm,
        Radius::Md,
        Radius::Lg,
        Radius::Xl,
        Radius::Full,
    ];

    pub fn suffix(self) -> &'static str {
        match self {
            Radius::None => "none",
            Radius::Xs => "xs",
            Radius::Sm => "sm",
            Radius::Md => "md",
            Radius::Lg => "lg",
            Radius::Xl => "xl",
            Radius::Full => "full",
        }
    }

    /// The radius in pixels at the default rem size (`Full` is GPUI's 9999 px).
    pub fn px(self) -> f32 {
        match self {
            Radius::None => 0.0,
            Radius::Xs => 2.0,
            Radius::Sm => 4.0,
            Radius::Md => 6.0,
            Radius::Lg => 8.0,
            Radius::Xl => 12.0,
            Radius::Full => 9999.0,
        }
    }
}

/// GPUI's text sizes (`text_sm`…).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    Xs,
    Sm,
    Base,
    Lg,
    Xl,
}

impl TextSize {
    pub const ALL: [TextSize; 5] = [
        TextSize::Xs,
        TextSize::Sm,
        TextSize::Base,
        TextSize::Lg,
        TextSize::Xl,
    ];

    pub fn suffix(self) -> &'static str {
        match self {
            TextSize::Xs => "xs",
            TextSize::Sm => "sm",
            TextSize::Base => "base",
            TextSize::Lg => "lg",
            TextSize::Xl => "xl",
        }
    }

    pub fn rems(self) -> f32 {
        match self {
            TextSize::Xs => 0.75,
            TextSize::Sm => 0.875,
            TextSize::Base => 1.0,
            TextSize::Lg => 1.125,
            TextSize::Xl => 1.25,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Normal,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    pub const ALL: [Weight; 4] = [
        Weight::Normal,
        Weight::Medium,
        Weight::Semibold,
        Weight::Bold,
    ];

    /// The CSS-style numeric weight GPUI's `FontWeight` wraps.
    pub fn value(self) -> f32 {
        match self {
            Weight::Normal => 400.0,
            Weight::Medium => 500.0,
            Weight::Semibold => 600.0,
            Weight::Bold => 700.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_scale_matches_gpui_suffix_rule() {
        // GPUI's suffix is the rem count × 4, with "p5" for a half step.
        for space in Space::ALL {
            if space == Space::S1px {
                continue;
            }
            let quarter_steps = space.rems() * 4.0;
            let expected = if quarter_steps.fract() == 0.0 {
                format!("{}", quarter_steps as u32)
            } else {
                format!("{}p5", quarter_steps.trunc() as u32)
            };
            assert_eq!(space.suffix(), expected, "{space:?}");
        }
    }
}
