//! The command line of `shitae-shot`.

use std::ffi::OsString;
use std::path::PathBuf;

pub const HELP: &str = "\
Usage: shitae-shot <view.shitae> [<view.fixtures.ron>] --out <dir> [options]
       shitae-shot <view.shitae> [<view.fixtures.ron>] --compare <dir> [options]

Draws every example of a design to a PNG, with no window and no display.

  --out <dir>       write <view>.<example>.png files; with --compare, only the changed ones
  --compare <dir>   compare with the pictures in <dir> instead
  --example <name>  only this example; may be repeated
  --width <px>      the space the view gets (default: its own fixed width, or 440)
  --scale <1|2>     pixels per design pixel (default 2)

One JSON line per picture on stdout. Exit: 0 drawn, or all equal; 1 something changed or could
not be drawn as designed; 2 wrong arguments or unreadable files.
Pictures depend on the machine's fonts and graphics driver: compare on the machine that made them.
";

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub document: PathBuf,
    pub fixtures: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub compare: Option<PathBuf>,
    pub examples: Vec<String>,
    pub width: Option<f32>,
    pub scale: f32,
}

/// `None` when help was asked for.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Option<Args>, String> {
    let mut args = args;
    let mut files = Vec::new();
    let mut parsed = Args {
        scale: 2.,
        ..Args::default()
    };
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg:?} needs a value"));
        let mut text = || {
            value()?
                .into_string()
                .map_err(|_| format!("the value of {arg:?} is not UTF-8"))
        };
        match arg.to_str() {
            Some("-h" | "--help") => return Ok(None),
            Some("--out") => parsed.out = Some(text()?.into()),
            Some("--compare") => parsed.compare = Some(text()?.into()),
            Some("--example") => parsed.examples.push(text()?),
            Some("--width") => {
                let width = text()?;
                // The upper limit keeps a 2x picture within a graphics card's texture size.
                parsed.width = Some(
                    width
                        .parse()
                        .ok()
                        .filter(|width| (1. ..=3000.).contains(width))
                        .ok_or_else(|| format!("--width {width}: not between 1 and 3000"))?,
                );
            }
            Some("--scale") => {
                parsed.scale = match text()?.as_str() {
                    "1" => 1.,
                    "2" => 2.,
                    other => return Err(format!("--scale {other}: only 1 or 2")),
                };
            }
            Some(flag) if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            _ => files.push(PathBuf::from(arg)),
        }
    }
    let mut files = files.into_iter();
    parsed.document = files.next().ok_or("no design was named")?;
    parsed.fixtures = files.next();
    if let Some(extra) = files.next() {
        return Err(format!("one design at a time: {}", extra.display()));
    }
    if parsed.out.is_none() && parsed.compare.is_none() {
        return Err("say where: --out <dir> or --compare <dir>".to_owned());
    }
    Ok(Some(parsed))
}

#[cfg(test)]
mod tests {
    use super::{Args, parse};

    fn read(line: &str) -> Result<Option<Args>, String> {
        parse(line.split_whitespace().map(Into::into))
    }

    #[test]
    fn a_full_line_is_read() {
        let line =
            "a.shitae b.ron --out o --compare c --example x --example y --width 320 --scale 1";
        assert_eq!(
            read(line),
            Ok(Some(Args {
                document: "a.shitae".into(),
                fixtures: Some("b.ron".into()),
                out: Some("o".into()),
                compare: Some("c".into()),
                examples: vec!["x".into(), "y".into()],
                width: Some(320.),
                scale: 1.,
            }))
        );
        assert_eq!(read("--help"), Ok(None));
    }

    #[test]
    fn wrong_lines_say_why() {
        for (line, why) in [
            ("--out o", "no design"),
            ("a.shitae", "say where"),
            ("a.shitae --out", "needs a value"),
            ("a.shitae --out o --width 0", "between 1 and 3000"),
            ("a.shitae --out o --width NaN", "between 1 and 3000"),
            ("a.shitae --out o --scale 3", "only 1 or 2"),
            ("a.shitae --out o --wdith 3", "unknown option --wdith"),
            ("a.shitae b.ron c.shitae --out o", "one design"),
        ] {
            let error = read(line).err().unwrap_or_default();
            assert!(error.contains(why), "{line}: {error}");
        }
    }
}
