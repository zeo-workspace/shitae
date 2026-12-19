//! A launch, step by step: find the project's workspace, write the launcher into it, make
//! sure the workspace lists it, then run `dx serve --hot-patch` on it with an allowlisted
//! environment.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::scan::{FoundComponent, scan_crate};
use crate::write::{LAUNCHER_PACKAGE, launcher_main, launcher_manifest, package_name};

/// The launcher's directory name inside the project's workspace.
pub const LAUNCHER_DIR: &str = "shitae-launcher";

/// dx saves the whole environment it was started with in `target/dx/.captured-args/`, in
/// plain text (M0 found API keys there). It gets these variables and nothing else.
const DX_ENVIRONMENT: &[&str] = &[
    "PATH",
    "HOME",
    "LANG",
    "TMPDIR",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
];

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error(transparent)]
    Scan(#[from] crate::scan::ScanError),
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("{0}: no [package] name")]
    NoPackageName(PathBuf),
    #[error("no cargo workspace around {0}: {1}")]
    NoWorkspace(PathBuf, String),
    #[error(
        "{manifest} does not list the launcher, so dx could not hot-patch the project's code \
         (it only watches files inside the workspace). Add \"{LAUNCHER_DIR}\" to `members` in \
         [workspace], and `/{LAUNCHER_DIR}/` to the project's .gitignore; shitae-launch never \
         edits the project's own files"
    )]
    NotAMember { manifest: PathBuf },
    #[error("no components marked #[shitae_component::component] under {0}")]
    NoComponents(PathBuf),
    #[error("cannot run {0}: {1}")]
    Dx(PathBuf, std::io::Error),
}

pub struct Launch {
    pub workspace_root: PathBuf,
    pub launcher_dir: PathBuf,
    pub components: Vec<FoundComponent>,
}

fn locate_workspace(dir: &Path) -> Result<PathBuf, String> {
    let output = Command::new("cargo")
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .current_dir(dir)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim(),
    ))
}

fn write_file(path: &Path, text: &str) -> Result<(), LaunchError> {
    // Unchanged files are not rewritten, so cargo and dx see no change between launches.
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    std::fs::write(path, text).map_err(|error| LaunchError::Io(path.to_owned(), error))
}

/// Scans the project crate, writes the launcher, and checks the workspace lists it.
pub fn prepare(
    project_dir: &Path,
    shitae_dir: &Path,
    document: &Path,
    fixtures: Option<&Path>,
) -> Result<Launch, LaunchError> {
    let manifest_path = project_dir.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|error| LaunchError::Io(manifest_path.clone(), error))?;
    let package = package_name(&manifest).ok_or(LaunchError::NoPackageName(manifest_path))?;
    let components = scan_crate(&project_dir.join("src"))?;
    if components.is_empty() {
        return Err(LaunchError::NoComponents(project_dir.join("src")));
    }
    let workspace_manifest = locate_workspace(project_dir)
        .map_err(|error| LaunchError::NoWorkspace(project_dir.to_owned(), error))?;
    let workspace_root = workspace_manifest
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let launcher_dir = workspace_root.join(LAUNCHER_DIR);
    let source_dir = launcher_dir.join("src");
    std::fs::create_dir_all(&source_dir)
        .map_err(|error| LaunchError::Io(source_dir.clone(), error))?;
    write_file(
        &launcher_dir.join("Cargo.toml"),
        &launcher_manifest(&package, project_dir, shitae_dir),
    )?;
    write_file(
        &source_dir.join("main.rs"),
        &launcher_main(&package, &components, document, fixtures),
    )?;
    match locate_workspace(&launcher_dir) {
        Ok(found) if found == workspace_manifest => {}
        _ => {
            return Err(LaunchError::NotAMember {
                manifest: workspace_manifest,
            });
        }
    }
    Ok(Launch {
        workspace_root,
        launcher_dir,
        components,
    })
}

/// `$DX`, else `~/.cargo/bin/dx` (where `cargo install` puts it), else `dx` on the PATH.
pub fn find_dx() -> PathBuf {
    if let Some(dx) = std::env::var_os("DX") {
        return PathBuf::from(dx);
    }
    if let Some(home) = std::env::var_os("HOME") {
        let installed = PathBuf::from(home).join(".cargo/bin/dx");
        if installed.is_file() {
            return installed;
        }
    }
    PathBuf::from("dx")
}

/// Replaces this process with dx serving the launcher; returns only if dx could not start.
/// `verbose` passes dx's own `--verbose`, which logs every file event and patch step.
///
/// `exec`, not a child process: a dx left running after its parent is stopped keeps
/// watching the project and writes patches into the same `target/dx/`, against the address
/// layout of an app that no longer exists — measured on 2026-12-19 as a SIGSEGV in the live
/// app on 3 of 5 launches (docs/proofs/m5-launch/README.md). Replaced, a stop reaches dx.
pub fn serve(launch: &Launch, dx: &Path, verbose: bool) -> LaunchError {
    let mut command = Command::new(dx);
    command
        .env_clear()
        .envs(
            DX_ENVIRONMENT
                .iter()
                .filter_map(|name| std::env::var_os(name).map(|value| (*name, value))),
        )
        .current_dir(&launch.workspace_root)
        .args([
            "serve",
            "--hot-patch",
            "--platform",
            "linux",
            "--package",
            LAUNCHER_PACKAGE,
            "--interactive",
            "false",
            "--open",
            "true",
            "--always-on-top",
            "false",
            "--addr",
            "127.0.0.1",
        ]);
    if verbose {
        command.arg("--verbose");
    }
    LaunchError::Dx(
        dx.to_owned(),
        std::os::unix::process::CommandExt::exec(&mut command),
    )
}
