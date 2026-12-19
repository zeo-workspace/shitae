//! Shitae: open a `.shitae` document to design it. Usage: `shitae <view.shitae>
//! [<view.fixtures.ron>]`. Rust components draw as placeholders here; `shitae launch` (M5)
//! runs the same editor with a project's components linked.

use std::process::ExitCode;

fn main() -> ExitCode {
    shitae::run(
        std::env::args_os().skip(1),
        shitae::ComponentRegistry::default(),
    )
}
