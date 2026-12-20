//! The plain-GPUI kit (Apache-2.0): the theme a generated view draws with.
//!
//! One table names every token once. The designer's interpreter looks tokens up by name
//! (`token`), generated code reads them as fields (`colors.surface`); both read the same
//! values, which is half of what keeps the two rendering paths equal.

use gpui::{Hsla, rgb};

macro_rules! theme_tokens {
    ($($name:ident = $dark:literal),* $(,)?) => {
        /// Every color token, as fields. Built from `TOKENS`, so the two cannot disagree.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Colors {
            $(pub $name: Hsla,)*
        }

        /// Every token name and its dark-theme sRGB value, in the inspector's order.
        pub const TOKENS: &[(&str, u32)] = &[$((stringify!($name), $dark),)*];

        impl Colors {
            /// Shitae's own dark palette, close to Zed's One Dark so a Zeo card reads the
            /// same; Zed's real theme is GPL and arrives only through `shitae-kit-zed`.
            pub fn dark() -> Self {
                Colors {
                    $($name: rgb($dark).into(),)*
                }
            }
        }
    };
}

theme_tokens! {
    background = 0x1d2026,
    surface = 0x2f343e,
    surface_muted = 0x2a2e36,
    panel = 0x282c33,
    element_hover = 0x31363f,
    element_selected = 0x363c46,
    border = 0x464b57,
    text = 0xdce0e5,
    text_muted = 0xa9afbc,
    text_placeholder = 0x878a98,
    text_on_accent = 0x1d2026,
    accent = 0x74ade8,
    success = 0xa1c181,
    warning = 0xdec184,
}

/// The sRGB value of a token, by name; `None` for a name the theme does not define.
pub fn token(name: &str) -> Option<u32> {
    TOKENS
        .iter()
        .find(|(token, _)| *token == name)
        .map(|(_, value)| *value)
}

/// The family of monospaced text; GPUI falls back to the interface font where it is missing.
pub const MONO_FONT: &str = "IBM Plex Mono";

/// The colors data-driven parts count through (`Color::Palette`).
pub const PALETTE: &[u32] = &[
    0x74ade8, 0xbe5046, 0xbf956a, 0xb477cf, 0x6eb4bf, 0xd07277, 0xdec184, 0xa1c181,
];

/// A palette color by position; past the end it starts over.
pub fn palette(index: i64) -> Hsla {
    let count = i64::try_from(PALETTE.len()).unwrap_or(i64::MAX);
    let value = usize::try_from(index.rem_euclid(count))
        .ok()
        .and_then(|position| PALETTE.get(position));
    rgb(value.copied().unwrap_or(PALETTE[0])).into()
}

/// Out-of-range index in generated code yields `None`, never a panic.
pub fn get<T>(list: &[T], index: i64) -> Option<&T> {
    usize::try_from(index)
        .ok()
        .and_then(|index| list.get(index))
}
