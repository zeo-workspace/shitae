//! `shitae-shot` with Zed's design system: the same arguments, Zed's theme, fonts and controls.
//! `SHITAE_ZED_THEME` as in the editor.

use std::process::ExitCode;

use assets::Assets;
use shitae::ComponentRegistry;
use shitae_kit_zed::{components, set_up};

fn main() -> ExitCode {
    let mut registry = ComponentRegistry::default();
    components::register(&mut registry);
    shitae_shot::run_with(std::env::args_os().skip(1), Assets, registry, set_up)
}
