//! Shitae's editor with Zed's design system: its theme colors, fonts, icons and `ui` controls.
//! Arguments as `shitae`'s: `<view.shitae> [<view.fixtures.ron>]`. `SHITAE_ZED_THEME` names
//! another bundled theme than One Dark.

use std::process::ExitCode;

use assets::Assets;
use shitae::ComponentRegistry;
use shitae_kit_zed::{components, set_up};

fn main() -> ExitCode {
    let mut registry = ComponentRegistry::default();
    components::register(&mut registry);
    shitae::run_with(std::env::args_os().skip(1), Assets, registry, set_up)
}
