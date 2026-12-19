//! Usage: `shitae-launch [--write-only] [--dx-verbose] <project-crate-dir> <view.shitae>
//! [<view.fixtures.ron>]`
//!
//! Logs one JSON object per line on stderr, at the boundaries: what was written, the refusal
//! if any, and dx's exit.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use shitae_launch::launch::{find_dx, prepare, serve};

fn launch_event(event: &str, fields: &[(&str, String)]) {
    let ts_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0);
    let mut line = format!("{{\"ts_ms\":{ts_ms},\"event\":{event:?}");
    for (key, value) in fields {
        // Rust's Debug escaping of a str is valid JSON for the text these fields carry
        // (paths, names, messages); control characters print as \u{..}, which JSON rejects,
        // so they are replaced first.
        let clean: String = value
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        line.push_str(&format!(",{key:?}:{clean:?}"));
    }
    line.push('}');
    eprintln!("{line}");
}

fn absolute(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take_flag = |flag: &str| match args.iter().position(|arg| arg == flag) {
        Some(index) => {
            args.remove(index);
            true
        }
        None => false,
    };
    let write_only = take_flag("--write-only");
    let dx_verbose = take_flag("--dx-verbose");
    let (Some(project), Some(document)) = (args.first(), args.get(1)) else {
        launch_event(
            "launch_usage",
            &[(
                "usage",
                "shitae-launch [--write-only] [--dx-verbose] <project-crate-dir> <view.shitae> [<view.fixtures.ron>]"
                    .to_owned(),
            )],
        );
        return ExitCode::from(2);
    };
    let fixtures = args.get(2).map(|path| absolute(Path::new(path)));
    // The Shitae crate the launcher links: this repository's, found from this binary's source.
    let shitae_dir = absolute(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../shitae"));
    let launch = match prepare(
        &absolute(Path::new(project)),
        &shitae_dir,
        &absolute(Path::new(document)),
        fixtures.as_deref(),
    ) {
        Ok(launch) => launch,
        Err(error) => {
            launch_event("launch_refused", &[("error", error.to_string())]);
            return ExitCode::from(1);
        }
    };
    let names: Vec<&str> = launch.components.iter().map(|c| c.name.as_str()).collect();
    launch_event(
        "launcher_written",
        &[
            ("dir", launch.launcher_dir.display().to_string()),
            ("components", names.join(",")),
        ],
    );
    if write_only {
        return ExitCode::SUCCESS;
    }
    let dx = find_dx();
    // The last line this process writes: from here on it is dx (see `serve`).
    launch_event("dx_exec", &[("dx", dx.display().to_string())]);
    let error = serve(&launch, &dx, dx_verbose);
    launch_event("launch_failed", &[("error", error.to_string())]);
    ExitCode::from(1)
}
