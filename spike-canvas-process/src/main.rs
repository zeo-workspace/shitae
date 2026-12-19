//! `spike-canvas-process <view.shitae> <fixtures.ron> <out.ppm>` is the editor's side: it
//! starts itself with `--canvas`, asks for frames over stdin and reads pixels from stdout.

use std::error::Error;
use std::io::{BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AppContext, Context, HeadlessAppContext, IntoElement, ParentElement, Render, Styled, Window,
    div, px, rgb, size,
};
use shitae_doc::{Document, FixtureSet};
use shitae_render::{ShitaeTheme, render_document};

type Outcome<T> = Result<T, Box<dyn Error>>;
const FRAMES: usize = 200;

struct Canvas {
    document: Document,
    fixtures: FixtureSet,
    index: usize,
}

impl Render for Canvas {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let fixture = &self.fixtures.fixtures[self.index % self.fixtures.fixtures.len()];
        let props = fixture.bound_props(&self.document.props);
        let view = render_document(&self.document, props, &ShitaeTheme::dark());
        div()
            .size_full()
            .p(px(32.))
            .bg(rgb(0x1b1d22))
            .child(view.element)
    }
}

/// The child: one line in (`frame <n>` or `crash`), one frame of RGBA out.
fn canvas(document: &str, fixtures: &str) -> Outcome<()> {
    let document = Document::from_ron(&std::fs::read_to_string(document)?)?;
    let fixtures = FixtureSet::from_ron(&std::fs::read_to_string(fixtures)?)?;
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("Noto Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), || {
        gpui_platform::current_headless_renderer()
    });
    let window = cx.open_window(size(px(760.), px(800.)), |_, cx| {
        cx.new(|_| Canvas {
            document,
            fixtures,
            index: 0,
        })
    })?;
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lines() {
        let line = line?;
        let Some(index) = line.strip_prefix("frame ") else {
            std::process::abort();
        };
        let index = index.parse()?;
        let image = cx.update_window(window.into(), |view, window, cx| {
            if let Ok(view) = view.downcast::<Canvas>() {
                view.update(cx, |canvas, cx| {
                    canvas.index = index;
                    cx.notify();
                });
            }
            window.draw(cx).clear(cx);
            window.render_to_image()
        })??;
        out.write_all(&image.width().to_le_bytes())?;
        out.write_all(&image.height().to_le_bytes())?;
        out.write_all(image.as_raw())?;
        out.flush()?;
    }
    Ok(())
}

struct Link {
    child: Child,
    ask: ChildStdin,
    answer: BufReader<ChildStdout>,
}

impl Link {
    fn start(files: &[String]) -> Outcome<Link> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--canvas")
            .args(&files[..2])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let ask = child.stdin.take().ok_or("no stdin")?;
        let answer = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        Ok(Link { child, ask, answer })
    }

    fn frame(&mut self, index: usize) -> Outcome<(u32, u32, Vec<u8>)> {
        writeln!(self.ask, "frame {index}")?;
        let mut word = [0; 4];
        self.answer.read_exact(&mut word)?;
        let width = u32::from_le_bytes(word);
        self.answer.read_exact(&mut word)?;
        let height = u32::from_le_bytes(word);
        let mut pixels = vec![0; width as usize * height as usize * 4];
        self.answer.read_exact(&mut pixels)?;
        Ok((width, height, pixels))
    }
}

fn report(event: &str, took: Duration) {
    println!(
        "{{\"event\":{event:?},\"ms\":{:.1}}}",
        took.as_secs_f64() * 1000.
    );
}

fn editor(files: &[String]) -> Outcome<()> {
    let started = Instant::now();
    let mut link = Link::start(files)?;
    let (width, height, first) = link.frame(0)?;
    report("first_frame", started.elapsed());

    let mut ppm = format!("P6 {width} {height} 255\n").into_bytes();
    ppm.extend(
        first
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|pixel| &pixel[..3]),
    );
    std::fs::write(&files[2], ppm)?;

    let mut times = Vec::with_capacity(FRAMES);
    let mut changed = 0;
    for index in 1..=FRAMES {
        let asked = Instant::now();
        let (_, _, pixels) = link.frame(index)?;
        times.push(asked.elapsed());
        changed += usize::from(pixels != first);
    }
    times.sort();
    report("frame_median", times[FRAMES / 2]);
    report("frame_p95", times[FRAMES * 95 / 100]);
    println!(
        "{{\"event\":\"frames\",\"count\":{FRAMES},\"size\":\"{width}x{height}\",\"unlike_the_first\":{changed}}}"
    );

    writeln!(link.ask, "crash")?;
    let died = link.frame(0).is_err();
    let status = link.child.wait()?;
    println!(
        "{{\"event\":\"canvas_crashed\",\"noticed\":{died},\"status\":\"{status}\",\"editor_alive\":true}}"
    );
    let again = Instant::now();
    let mut link = Link::start(files)?;
    let (_, _, pixels) = link.frame(0)?;
    report("first_frame_after_crash", again.elapsed());
    println!(
        "{{\"event\":\"same_picture_after_crash\",\"equal\":{}}}",
        pixels == first
    );
    drop(link.ask);
    link.child.wait()?;
    Ok(())
}

fn main() -> Outcome<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--canvas") {
        return canvas(&args[1], &args[2]);
    }
    if args.len() != 3 {
        args.clear();
        return Err("usage: spike-canvas-process <view.shitae> <fixtures.ron> <out.ppm>".into());
    }
    editor(&args)
}
