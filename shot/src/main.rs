//! A picture of every state of a design, in plain GPUI. See `shitae_shot`.

use std::process::ExitCode;

use shitae::{ComponentRegistry, ShitaeTheme};

fn main() -> ExitCode {
    shitae_shot::run_with(
        std::env::args_os().skip(1),
        (),
        ComponentRegistry::default(),
        |_| Ok(ShitaeTheme::dark()),
    )
}
