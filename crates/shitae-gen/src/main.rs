//! `shitae-gen <view.shitae> --out <view.rs> [--fixtures-out <file.rs> --view-module <path>]
//! [--components <crate dir> | --kit zed] [--check]`
//!
//! Writes the view module (and, when asked, the fixture adapter). `--components` names the
//! crate whose `#[shitae_component::component]` functions the document's component nodes call;
//! `--kit zed` writes a view for a Zed or Zeo tree, on Zed's own controls. With `--check` it writes
//! nothing and exits 1 when a file differs from what the document generates: a hand edit
//! or a stale file, caught in a test or pre-commit.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use shitae_doc::Document;
use shitae_doc::edit::write_atomically;

struct Args {
    document: PathBuf,
    out: PathBuf,
    fixtures_out: Option<PathBuf>,
    view_module: String,
    components: Option<PathBuf>,
    zed: bool,
    check: bool,
}

const USAGE: &str = "usage: shitae-gen <view.shitae> --out <view.rs> \
[--fixtures-out <file.rs> --view-module <path>] [--components <crate dir> | --kit zed] [--check]";

fn args() -> Result<Args, String> {
    let mut document = None;
    let mut out = None;
    let mut fixtures_out = None;
    let mut view_module = "super".to_owned();
    let mut components = None;
    let mut zed = false;
    let mut check = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg:?} needs a value"));
        match arg.to_str() {
            Some("--out") => out = Some(PathBuf::from(value()?)),
            Some("--fixtures-out") => fixtures_out = Some(PathBuf::from(value()?)),
            Some("--view-module") => {
                view_module = value()?
                    .into_string()
                    .map_err(|_| "--view-module is not UTF-8")?;
            }
            Some("--components") => components = Some(PathBuf::from(value()?)),
            Some("--kit") if value()? == "zed" => zed = true,
            Some("--kit") => return Err("--kit: the only kit is zed".to_owned()),
            Some("--check") => check = true,
            _ if document.is_none() => document = Some(PathBuf::from(arg)),
            _ => return Err(USAGE.to_owned()),
        }
    }
    if zed && components.is_some() {
        return Err(USAGE.to_owned());
    }
    Ok(Args {
        document: document.ok_or(USAGE)?,
        out: out.ok_or(USAGE)?,
        fixtures_out,
        view_module,
        components,
        zed,
        check,
    })
}

/// One JSON event per line on stderr, like the app's log.
fn log(event: &str, fields: &[(&str, String)]) {
    let mut line = format!("{{\"event\":{event:?}");
    for (key, value) in fields {
        line.push_str(&format!(",{key:?}:{value:?}"));
    }
    eprintln!("{line}}}");
}

fn emit(path: &Path, text: &str, check: bool) -> Result<bool, String> {
    if check {
        let current = std::fs::read_to_string(path).unwrap_or_default();
        return Ok(current == text);
    }
    write_atomically(path, text).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(true)
}

fn run(args: &Args) -> Result<bool, String> {
    let text = std::fs::read_to_string(&args.document)
        .map_err(|error| format!("{}: {error}", args.document.display()))?;
    let document = Document::from_ron(&text).map_err(|error| error.to_string())?;
    let source = args.document.display().to_string();
    let components = match &args.components {
        Some(dir) => {
            Some(shitae_gen::ComponentCrate::scan(dir).map_err(|error| error.to_string())?)
        }
        None => None,
    };
    let view = if args.zed {
        shitae_gen::generate_zed(&document, &source)
    } else {
        shitae_gen::generate_with(&document, &source, components.as_ref())
    }
    .map_err(|error| error.to_string())?;
    let mut fresh = emit(&args.out, &view, args.check)?;
    if let Some(path) = &args.fixtures_out {
        let adapter = shitae_gen::generate_fixture_adapter(&document, &source, &args.view_module)
            .map_err(|error| error.to_string())?;
        fresh &= emit(path, &adapter, args.check)?;
    }
    Ok(fresh)
}

fn main() -> ExitCode {
    let args = match args() {
        Ok(args) => args,
        Err(message) => {
            log("gen_failed", &[("error", message)]);
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(true) => {
            let event = if args.check { "gen_fresh" } else { "gen" };
            log(event, &[("out", args.out.display().to_string())]);
            ExitCode::SUCCESS
        }
        Ok(false) => {
            log("gen_stale", &[("out", args.out.display().to_string())]);
            ExitCode::from(1)
        }
        Err(message) => {
            log("gen_failed", &[("error", message)]);
            ExitCode::from(2)
        }
    }
}
