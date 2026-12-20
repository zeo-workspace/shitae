//! Style ops as the GPUI calls a person would write. Same table as
//! `shitae-render/src/apply.rs`; the equivalence test holds the two together.

use shitae_doc::StyleOp;
use shitae_doc::style::{
    Align, BorderWidth, Color, Justify, SHARE_WHOLE, Size, Space, TextAlign, Weight,
};

use crate::rust_expr::{compile, int};
use crate::view::ViewWriter;
use crate::{GenError, Target, check_identifier};

fn border(side: &str, width: &BorderWidth) -> String {
    let width = match width {
        BorderWidth::W1 => 1,
        BorderWidth::W2 => 2,
    };
    format!(".border_{side}_{width}()")
}

impl ViewWriter {
    pub(crate) fn op(&mut self, op: &StyleOp) -> Result<String, GenError> {
        let space = |method: &str, space: &Space| format!(".{method}_{}()", space.suffix());
        Ok(match op {
            StyleOp::Gap(value) => space("gap", value),
            StyleOp::P(value) => space("p", value),
            StyleOp::Px(value) => space("px", value),
            StyleOp::Py(value) => space("py", value),
            StyleOp::Pt(value) => space("pt", value),
            StyleOp::Pb(value) => space("pb", value),
            StyleOp::Pl(value) => space("pl", value),
            StyleOp::Pr(value) => space("pr", value),
            StyleOp::M(value) => space("m", value),
            StyleOp::Mx(value) => space("mx", value),
            StyleOp::My(value) => space("my", value),
            StyleOp::Mt(value) => space("mt", value),
            StyleOp::Mb(value) => space("mb", value),
            StyleOp::Ml(value) => space("ml", value),
            StyleOp::Mr(value) => space("mr", value),
            StyleOp::W(size) => self.size("w", size)?,
            StyleOp::H(size) => self.size("h", size)?,
            StyleOp::MinW(size) => self.size("min_w", size)?,
            StyleOp::MinH(size) => self.size("min_h", size)?,
            StyleOp::MaxW(size) => self.size("max_w", size)?,
            StyleOp::MaxH(size) => self.size("max_h", size)?,
            StyleOp::Grow => ".flex_grow_1()".to_owned(),
            StyleOp::Align(Align::Start) => ".items_start()".to_owned(),
            StyleOp::Align(Align::Center) => ".items_center()".to_owned(),
            StyleOp::Align(Align::End) => ".items_end()".to_owned(),
            StyleOp::Justify(Justify::Start) => ".justify_start()".to_owned(),
            StyleOp::Justify(Justify::Center) => ".justify_center()".to_owned(),
            StyleOp::Justify(Justify::End) => ".justify_end()".to_owned(),
            StyleOp::Justify(Justify::Between) => ".justify_between()".to_owned(),
            StyleOp::Bg(color) => format!(".bg({})", self.color(color)?),
            StyleOp::TextColor(color) => format!(".text_color({})", self.color(color)?),
            StyleOp::BorderColor(color) => format!(".border_color({})", self.color(color)?),
            StyleOp::Border(BorderWidth::W1) => ".border_1()".to_owned(),
            StyleOp::Border(BorderWidth::W2) => ".border_2()".to_owned(),
            StyleOp::Rounded(radius) => format!(".rounded_{}()", radius.suffix()),
            StyleOp::TextSize(size) => format!(".text_{}()", size.suffix()),
            StyleOp::Shadow(shadow) => format!(".shadow_{}()", shadow.suffix()),
            StyleOp::OverflowHidden => ".overflow_hidden()".to_owned(),
            StyleOp::ScrollX | StyleOp::ScrollY => {
                self.uses.insert("StatefulInteractiveElement");
                match op {
                    StyleOp::ScrollX => ".overflow_x_scroll()",
                    _ => ".overflow_y_scroll()",
                }
                .to_owned()
            }
            StyleOp::FlexNone => ".flex_none()".to_owned(),
            StyleOp::Fill => ".flex_1()".to_owned(),
            StyleOp::Wrap => ".flex_wrap()".to_owned(),
            StyleOp::Truncate => ".truncate()".to_owned(),
            StyleOp::AlignText(TextAlign::Left) => ".text_left()".to_owned(),
            StyleOp::AlignText(TextAlign::Center) => ".text_center()".to_owned(),
            StyleOp::AlignText(TextAlign::Right) => ".text_right()".to_owned(),
            StyleOp::Italic => ".italic()".to_owned(),
            StyleOp::Mono if self.target == Target::Zed => ".font_buffer(cx)".to_owned(),
            StyleOp::Mono => {
                self.uses.insert("MONO_FONT");
                ".font_family(MONO_FONT)".to_owned()
            }
            StyleOp::Opacity(percent) => format!(".opacity({:?})", f32::from(*percent) / 100.),
            StyleOp::Pointer => ".cursor_pointer()".to_owned(),
            StyleOp::BorderT(width) => border("t", width),
            StyleOp::BorderR(width) => border("r", width),
            StyleOp::BorderB(width) => border("b", width),
            StyleOp::BorderL(width) => border("l", width),
            StyleOp::Absolute => ".absolute()".to_owned(),
            StyleOp::Top(value) => space("top", value),
            StyleOp::Right(value) => space("right", value),
            StyleOp::Bottom(value) => space("bottom", value),
            StyleOp::Left(value) => space("left", value),
            StyleOp::Weight(weight) => {
                self.uses.insert("FontWeight");
                format!(
                    ".font_weight(FontWeight::{})",
                    match weight {
                        Weight::Normal => "NORMAL",
                        Weight::Medium => "MEDIUM",
                        Weight::Semibold => "SEMIBOLD",
                        Weight::Bold => "BOLD",
                    }
                )
            }
        })
    }

    /// An int expression the style reads; a failed index counts as 0.
    fn style_int(&mut self, source: &str) -> Result<String, GenError> {
        let compiled = compile(source, &self.scope)?;
        self.uses_for(&compiled.code);
        Ok(int(&compiled))
    }

    fn size(&mut self, axis: &str, size: &Size) -> Result<String, GenError> {
        Ok(match size {
            Size::Full => format!(".{axis}_full()"),
            Size::Auto => format!(".{axis}_auto()"),
            Size::Px(0.0) => format!(".{axis}_0()"),
            Size::Px(value) => {
                self.uses.insert("px");
                format!(".{axis}(px({value:?}))")
            }
            Size::Share(source) => {
                self.uses.insert("relative");
                let value = self.style_int(source)?;
                format!(".{axis}(relative({value} as f32 / {SHARE_WHOLE}.0))")
            }
        })
    }

    fn color(&mut self, color: &Color) -> Result<String, GenError> {
        Ok(match color {
            Color::Theme(name) => {
                check_identifier(name)?;
                format!("colors.{name}")
            }
            Color::Palette(source) => {
                self.uses.insert("palette");
                let value = self.style_int(source)?;
                match self.target {
                    Target::Gpui => format!("palette({value})"),
                    Target::Zed => format!("palette({value}, cx)"),
                }
            }
            Color::Rgb(value) => {
                self.uses.insert("rgb");
                format!("rgb(0x{value:06x})")
            }
            Color::Transparent => {
                self.uses.insert("transparent_black");
                "transparent_black()".to_owned()
            }
        })
    }
}
