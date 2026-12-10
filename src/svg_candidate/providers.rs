//! Optional pinned tools through the existing nonblocking bounded executor.
//! This is a trusted process boundary, not an OS filesystem/network sandbox.
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use anyhow::{Context, Result, ensure};
use uuid::Uuid;
use crate::candidate_artifact::{open_directory, require_private_root, write_new};
use crate::domain::NativePath;
use crate::png_production::read_source;
use crate::subprocess::{SubprocessCommand, SubprocessLimits, SubprocessRunner};
use super::model::{DRIVER, FilePin, Limits, POLICY, Tools, digest};

pub fn path(value: &NativePath) -> Result<PathBuf> {
    let path = value.to_path_buf();
    ensure!(NativePath::from_path(&path) == *value, "native path encoding is not canonical");
    ensure!(path.is_absolute(), "SVG paths must be absolute");
    Ok(path)
}
pub fn pin(pin: &FilePin, maximum: usize, executable: bool) -> Result<Vec<u8>> {
    ensure!(pin.blake3.len() == 64 && pin.blake3.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)),
        "tool pin needs a declared lowercase BLAKE3-256 digest");
    let (bytes, snapshot) = read_source(&path(&pin.path)?, maximum)
        .context("required SVG provider file unavailable or unsafe")?;
    ensure!(!executable || snapshot.mode & 0o111 != 0, "provider lacks executable permission");
    ensure!(digest(&bytes) == pin.blake3, "declared provider digest differs from observed complete bytes");
    Ok(bytes)
}
pub fn verify(tools: &Tools, limits: Limits) -> Result<Vec<u8>> {
    pin(&tools.node.file, limits.provider_binary_bytes, true)
        .context("configured Node runtime is missing, unsafe, or changed; prepare the declared canonical executable")?;
    pin(&tools.resvg.file, limits.provider_binary_bytes, true)
        .context("independent resvg 0.45.1 renderer is missing, unsafe, or changed; no SVG candidate can be verified")?;
    pin(&tools.svgo_bundle, limits.bundle_bytes, false)
        .context("configured complete SVGO 4.0.0 browser bundle is missing, unsafe, or changed")
}
pub fn guard(started: Instant, limits: Limits, cancelled: &impl Fn() -> bool) -> Result<()> {
    ensure!(!cancelled(), "SVG production cancelled");
    ensure!(started.elapsed() < Duration::from_millis(limits.elapsed_ms), "SVG elapsed budget exceeded");
    Ok(())
}
fn runner(started: Instant, limits: Limits, stdout_bytes: usize) -> Result<SubprocessRunner> {
    let remaining = Duration::from_millis(limits.elapsed_ms).checked_sub(started.elapsed())
        .context("SVG elapsed budget exceeded")?;
    Ok(SubprocessRunner::new(SubprocessLimits {
        timeout: remaining, poll_interval: Duration::from_millis(10),
        max_stdout_bytes: stdout_bytes, max_stderr_bytes: 64 * 1024,
        max_concurrent_children: 1,
    })?)
}
fn invoke(
    tools: &Tools, command: SubprocessCommand, input: &[u8], stdout_bytes: usize,
    started: Instant, limits: Limits, cancelled: &impl Fn() -> bool,
) -> Result<Vec<u8>> {
    guard(started, limits, cancelled)?;
    verify(tools, limits)?;
    let result = runner(started, limits, stdout_bytes)?
        .run_with_bounded_pipes_and_cancel(&command, input, cancelled);
    verify(tools, limits).context("SVG tool changed during invocation")?;
    guard(started, limits, cancelled)?;
    let output = result.context("bounded SVG provider invocation failed")?;
    ensure!(output.stderr.is_empty(), "SVG provider emitted unexpected stderr");
    ensure!(!output.stdout.is_empty(), "SVG provider returned empty output");
    Ok(output.stdout)
}
pub fn verify_work(tools: &Tools, work: &Path, limits: Limits) -> Result<()> {
    let dir = open_directory(work)?;
    require_private_root(&dir)?;
    for (name, expected, maximum) in [
        ("driver.mjs", digest(DRIVER), 64 * 1024),
        ("policy.json", digest(POLICY), 64 * 1024),
        ("svgo.mjs", tools.svgo_bundle.blake3.clone(), limits.bundle_bytes),
    ] {
        let (bytes, _) = read_source(&work.join(name), maximum)?;
        ensure!(digest(&bytes) == expected, "private SVG driver/configuration/bundle changed");
    }
    Ok(())
}
fn node_command(tools: &Tools, work: &Path, limits: Limits) -> Result<SubprocessCommand> {
    verify_work(tools, work, limits)?;
    Ok(SubprocessCommand::new(path(&tools.node.file.path)?.into_os_string())
        .arg("--max-old-space-size=128").arg("--no-addons").arg("./driver.mjs")
        .clear_environment().current_directory(work))
}
pub fn versions(
    tools: &Tools, work: &Path, started: Instant, limits: Limits, cancelled: &impl Fn() -> bool,
) -> Result<()> {
    let components: Vec<_> = tools.node.version_output.strip_prefix('v')
        .context("Node version declaration must be vMAJOR.MINOR.PATCH")?
        .split('.').map(str::parse::<u32>).collect::<std::result::Result<_, _>>()?;
    ensure!(components.len() == 3 && components[0] >= 16, "SVGO 4 requires declared Node >=16");
    ensure!(tools.resvg.version_output == "0.45.1", "renderer must declare resvg 0.45.1");
    for (file, version) in [
        (&tools.node.file, tools.node.version_output.as_str()),
        (&tools.resvg.file, tools.resvg.version_output.as_str()),
    ] {
        let command = SubprocessCommand::new(path(&file.path)?.into_os_string())
            .arg("--version").clear_environment().current_directory(work);
        verify_work(tools, work, limits)?;
        let observed = invoke(tools, command, &[], 1024, started, limits, cancelled)?;
        verify_work(tools, work, limits)?;
        ensure!(observed == format!("{version}\n").as_bytes(), "SVG provider version output differs from declaration");
    }
    let observed = invoke(tools, node_command(tools, work, limits)?.arg("--identity"),
        &[], 1024, started, limits, cancelled)?;
    verify_work(tools, work, limits)?;
    ensure!(observed == b"4.0.0\n", "browser bundle must export SVGO VERSION 4.0.0");
    Ok(())
}
pub fn optimize(
    tools: &Tools, source: &[u8], work: &Path, started: Instant, limits: Limits,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<u8>> {
    let result = invoke(tools, node_command(tools, work, limits)?, source, limits.candidate_bytes,
        started, limits, cancelled);
    verify_work(tools, work, limits)?;
    result
}
pub fn render(
    tools: &Tools, svg: &[u8], width: u32, work: &Path, started: Instant, limits: Limits,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<u8>> {
    let command = SubprocessCommand::new(path(&tools.resvg.file.path)?.into_os_string())
        .args(["--skip-system-fonts", "--dpi", "96", "--languages", "en",
            "--shape-rendering", "geometricPrecision", "--width"])
        .arg(width.to_string()).args(["--resources-dir", ".", "-", "-c"])
        .clear_environment().current_directory(work);
    verify_work(tools, work, limits)?;
    let result = invoke(tools, command, svg, limits.render_png_bytes, started, limits, cancelled);
    verify_work(tools, work, limits)?;
    result
}
pub struct Work {
    pub path: PathBuf,
    root: File,
}
impl Work {
    pub fn create(root: &Path, id: Uuid, bundle: &[u8]) -> Result<Self> {
        #[cfg(unix)]
        {
            use rustix::fs::{Mode, mkdirat};
            let file = open_directory(root)?;
            require_private_root(&file)?;
            let name = format!(".svg-provider-work-{id}");
            mkdirat(&file, name.as_str(), Mode::RUSR | Mode::WUSR | Mode::XUSR)
                .context("refusing existing SVG provider work namespace")?;
            file.sync_all()?;
            let path = root.join(name);
            let work = Self { path, root: file };
            let dir = open_directory(&work.path)?;
            require_private_root(&dir)?;
            write_new(&dir, "driver.mjs", DRIVER)?;
            write_new(&dir, "policy.json", POLICY)?;
            write_new(&dir, "svgo.mjs", bundle)?;
            dir.sync_all()?;
            Ok(work)
        }
        #[cfg(not(unix))]
        { let _ = (root, id, bundle); anyhow::bail!("SVG providers require private Unix work directories") }
    }
    pub fn cleanup(self) -> Result<()> {
        fs::remove_dir_all(&self.path).context("could not remove owned SVG provider work directory")?;
        self.root.sync_all()?;
        Ok(())
    }
}
impl Drop for Work {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.path); }
}
