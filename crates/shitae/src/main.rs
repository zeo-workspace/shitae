//! Shitae: open a `.shitae` document to design it. Usage: `shitae [<view.shitae>
//! [<view.fixtures.ron>]]`; with no document, the start screen opens. Rust components draw as placeholders here; `shitae launch` (M5)
//! runs the same editor with a project's components linked.

use std::process::ExitCode;

const HELP: &str = "\
Usage: shitae [<view.shitae> [<view.fixtures.ron>]]

With no design, opens the start screen.

  -h, --help     this text
  -V, --version  the version
";

fn main() -> ExitCode {
    match std::env::args_os()
        .nth(1)
        .as_ref()
        .and_then(|arg| arg.to_str())
    {
        Some("-h" | "--help") => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            println!("shitae {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    shitae::run(
        std::env::args_os().skip(1),
        shitae::ComponentRegistry::default(),
    )
}
