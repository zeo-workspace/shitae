//! The color tokens a document names with `Theme("…")`. The built-in ones come from
//! `shitae-kit-gpui`'s table, the same one generated code reads; a launcher can bring its
//! project's theme instead.

use gpui::{Hsla, SharedString, rgb};
use shitae_doc::style::{Color, StyleOp};
use shitae_doc::{Document, Node};

/// What an unknown token draws as, so a typo is visible instead of silently black.
const MISSING_TOKEN: u32 = 0xff00ff;

#[derive(Clone)]
pub struct ShitaeTheme {
    tokens: Vec<(SharedString, Hsla)>,
    palette: Vec<Hsla>,
    mono_font: SharedString,
}

impl ShitaeTheme {
    pub fn dark() -> Self {
        ShitaeTheme::new(
            shitae_kit_gpui::TOKENS
                .iter()
                .map(|(name, value)| (SharedString::from(*name), rgb(*value).into())),
        )
    }

    /// A project's own tokens, in the order the color picker should offer them.
    pub fn new(tokens: impl IntoIterator<Item = (SharedString, Hsla)>) -> Self {
        ShitaeTheme {
            tokens: tokens.into_iter().collect(),
            palette: shitae_kit_gpui::PALETTE
                .iter()
                .map(|value| rgb(*value).into())
                .collect(),
            mono_font: SharedString::new_static(shitae_kit_gpui::MONO_FONT),
        }
    }

    /// The family `StyleOp::Mono` draws with, instead of Shitae's own.
    pub fn with_mono_font(mut self, family: SharedString) -> Self {
        self.mono_font = family;
        self
    }

    pub fn mono_font(&self) -> SharedString {
        self.mono_font.clone()
    }

    /// The colors `Color::Palette` counts through, instead of Shitae's own.
    pub fn with_palette(mut self, palette: Vec<Hsla>) -> Self {
        self.palette = palette;
        self
    }

    fn palette(&self, index: i64) -> Option<Hsla> {
        let count = i64::try_from(self.palette.len()).ok()?;
        let position = index.checked_rem_euclid(count)?;
        self.palette.get(usize::try_from(position).ok()?).copied()
    }

    /// Every token name, in the theme's order (the inspector's color picker cycles them).
    pub fn token_names(&self) -> Vec<&str> {
        self.tokens.iter().map(|(name, _)| name.as_ref()).collect()
    }

    pub fn token(&self, name: &str) -> Option<Hsla> {
        self.tokens
            .iter()
            .find(|(token, _)| token.as_ref() == name)
            .map(|(_, value)| *value)
    }

    /// `value` is what a `Palette` expression gave.
    pub fn resolve(&self, color: &Color, value: Option<i64>) -> Hsla {
        match color {
            Color::Theme(name) => self
                .token(name)
                .unwrap_or_else(|| rgb(MISSING_TOKEN).into()),
            Color::Palette(_) => value
                .and_then(|index| self.palette(index))
                .unwrap_or_else(|| rgb(MISSING_TOKEN).into()),
            Color::Rgb(value) => rgb(*value).into(),
            Color::Transparent => gpui::transparent_black(),
        }
    }

    /// Token names `document` uses that this theme does not define.
    pub fn unknown_tokens(&self, document: &Document) -> Vec<String> {
        let mut unknown: Vec<String> = document
            .nodes()
            .into_iter()
            .flat_map(node_colors)
            .filter_map(|color| match color {
                Color::Theme(name) if self.token(name).is_none() => Some(name.clone()),
                _ => None,
            })
            .collect();
        unknown.sort();
        unknown.dedup();
        unknown
    }
}

fn node_colors(node: &Node) -> Vec<&Color> {
    node.style_ops()
        .filter_map(|op| match op {
            StyleOp::Bg(color) | StyleOp::TextColor(color) | StyleOp::BorderColor(color) => {
                Some(color)
            }
            _ => None,
        })
        .collect()
}
