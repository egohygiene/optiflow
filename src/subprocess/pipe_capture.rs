//! Opt-in nonblocking capture for the initially supported Unix targets.
//!
//! Keep the direct child waitable until its process group has been signalled
//! or independently observed as zombie-only on Darwin. `Child::try_wait` would
//! reap it and make a later group signal unsafe under PID reuse. No background
//! worker retains provider input bytes or provider pipe handles.

#[cfg(any(target_os = "macos", test))]
use std::collections::BTreeSet;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
#[cfg(any(target_os = "macos", test))]
use std::time::Duration;
use std::time::Instant;

use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, waitid};

#[cfg(target_os = "macos")]
use super::SubprocessRunner;
use super::{OutputStream, SubprocessCommand, SubprocessError, SubprocessLimits, SubprocessOutput};

const IO_CHUNK: usize = 8192;
// Keep continuously readable/writable pipes from starving cancellation checks.
const IO_TURN: usize = 64 * 1024;

struct OwnedChild {
    child: Child,
    pid: Pid,
    wait_owned: bool,
    exit_observed: bool,
    group_cleanup_complete: bool,
    #[cfg(target_os = "macos")]
    deadline: Instant,
    #[cfg(target_os = "macos")]
    denied_group_deadline: Option<Instant>,
}

impl OwnedChild {
    fn new(child: Child, deadline: Instant) -> Self {
        #[cfg(not(target_os = "macos"))]
        let _ = deadline;
        Self {
            pid: Pid::from_child(&child),
            child,
            wait_owned: true,
            exit_observed: false,
            group_cleanup_complete: false,
            #[cfg(target_os = "macos")]
            deadline,
            #[cfg(target_os = "macos")]
            denied_group_deadline: None,
        }
    }

    fn signal_group(&mut self) -> io::Result<()> {
        if self.group_cleanup_complete || !self.wait_owned {
            return Ok(());
        }
        // This PID belongs to an unreaped child created with process_group(0).
        // Never allow the special kill(-1) meaning, even on an unexpected host.
        if self.pid.is_init() {
            return Err(io::Error::other("refusing process-group signal for PID 1"));
        }
        match kill_process_group(self.pid, Signal::KILL) {
            Ok(()) | Err(rustix::io::Errno::SRCH) => {
                self.group_cleanup_complete = true;
                Ok(())
            }
            Err(error) => {
                #[cfg(target_os = "macos")]
                if error == rustix::io::Errno::PERM {
                    // Darwin can stop exposing an exiting process to group
                    // signals before WEXITED becomes visible. Only this actual
                    // denial may wait for that transition, without reaping.
                    // Polling and the strict zombie witness share one allowance,
                    // retained across finish/Drop retries and never extended.
                    let deadline = darwin_group_cleanup_deadline(
                        self.deadline,
                        self.denied_group_deadline,
                        Instant::now(),
                    )?;
                    self.denied_group_deadline = Some(deadline);
                    self.await_darwin_owned_exit_with(|child| {
                        await_darwin_owned_exit(
                            deadline,
                            || child.observe_owned_exit_without_reaping(),
                            Instant::now,
                            thread::sleep,
                        )
                    })?;
                    self.verify_darwin_zombie_group(deadline)?;
                    self.group_cleanup_complete = true;
                    return Ok(());
                }
                Err(error.into())
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn await_darwin_owned_exit_with<F>(&mut self, poll: F) -> io::Result<()>
    where
        F: FnOnce(&mut Self) -> io::Result<()>,
    {
        let polling = poll(self);
        // Even an expired deadline or failed poll must refresh wait ownership
        // before finish/Drop may attempt further cleanup. A still-live child
        // preserves the original polling error; observed loss takes priority.
        let ownership = self.observe_owned_exit_without_reaping();
        ownership?;
        polling
    }

    #[cfg(target_os = "macos")]
    fn observe_owned_exit_without_reaping(&mut self) -> io::Result<bool> {
        if !self.wait_owned {
            return Err(io::Error::other("subprocess wait ownership was lost"));
        }
        match waitid(
            WaitId::Pid(self.pid),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Ok(Some(_)) => {
                self.exit_observed = true;
                Ok(true)
            }
            Ok(None) => Ok(false),
            Err(error) => {
                if error == rustix::io::Errno::CHILD {
                    self.wait_owned = false;
                }
                Err(error.into())
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn confirm_owned_exit_without_reaping(&mut self) -> io::Result<()> {
        if self.observe_owned_exit_without_reaping()? {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "denied group signal has a leader not observed exited",
            ))
        }
    }

    #[cfg(target_os = "macos")]
    fn verify_darwin_zombie_group(&mut self, deadline: Instant) -> io::Result<()> {
        self.verify_darwin_zombie_group_with(deadline, inspect_darwin_zombie_group)
    }

    #[cfg(target_os = "macos")]
    fn verify_darwin_zombie_group_with<F>(
        &mut self,
        deadline: Instant,
        observe: F,
    ) -> io::Result<()>
    where
        F: FnOnce(u32, Instant) -> io::Result<()>,
    {
        let deadline = deadline.min(self.deadline);
        self.confirm_owned_exit_without_reaping()?;
        let observation = observe(self.child.id(), deadline);
        // This recheck is unconditional, including on timeout or failed/partial
        // observation. Observed ownership loss must prevent finish from retrying
        // a group signal against an identity that may already have been reaped.
        let ownership = self.confirm_owned_exit_without_reaping();
        ownership?;
        observation?;
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Darwin group observation exceeded the cleanup deadline",
            ));
        }
        Ok(())
    }

    fn poll_exited(&mut self) -> io::Result<bool> {
        if self.exit_observed {
            return Ok(true);
        }
        match waitid(
            WaitId::Pid(self.pid),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Ok(Some(_)) => {
                self.exit_observed = true;
                // Clean up same-group descendants even when the leader exited
                // successfully. Its exit status remains available for wait().
                self.signal_group()?;
                Ok(true)
            }
            Ok(None) | Err(rustix::io::Errno::INTR) => Ok(false),
            Err(error) => {
                // A competing reaper or nonstandard SIGCHLD policy invalidates
                // our identity ownership. Do not signal a potentially reused ID.
                if error == rustix::io::Errno::CHILD {
                    self.wait_owned = false;
                }
                Err(error.into())
            }
        }
    }

    fn finish(&mut self) -> io::Result<ExitStatus> {
        if !self.wait_owned {
            return Err(io::Error::other("subprocess wait ownership was lost"));
        }
        let signal_result = self.signal_group();
        if !self.wait_owned {
            // The Darwin recheck can detect a competing reaper. Never wait or
            // signal a PID whose ownership is now known to have been lost.
            return match signal_result {
                Err(error) => Err(error),
                Ok(()) => Err(io::Error::other("subprocess wait ownership was lost")),
            };
        }
        if !self.exit_observed {
            // Direct-child fallback if the group signal failed. No reaping has
            // occurred yet. This does not promise descendant containment.
            let _ = self.child.kill();
        }
        let status = self.child.wait();
        if status.is_ok()
            || status.as_ref().err().is_some_and(|error| {
                error.raw_os_error() == Some(rustix::io::Errno::CHILD.raw_os_error())
            })
        {
            self.wait_owned = false;
        }
        // Reap first, but retain any cleanup failure instead of reporting a
        // successful capture whose process-group cleanup was unsuccessful.
        signal_result?;
        status
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if self.wait_owned {
            let _ = self.finish();
        }
    }
}

#[cfg(any(target_os = "macos", test))]
const GROUP_INSPECTION_STDOUT_LIMIT: usize = 1024 * 1024;
#[cfg(any(target_os = "macos", test))]
const GROUP_INSPECTION_STDERR_LIMIT: usize = 16 * 1024;
#[cfg(any(target_os = "macos", test))]
const GROUP_CLEANUP_CAP: Duration = Duration::from_secs(2);

#[cfg(any(target_os = "macos", test))]
fn darwin_group_cleanup_deadline(
    original_deadline: Instant,
    previous_deadline: Option<Instant>,
    now: Instant,
) -> io::Result<Instant> {
    let deadline = previous_deadline
        .unwrap_or_else(|| original_deadline.min(now + GROUP_CLEANUP_CAP))
        .min(original_deadline);
    if now >= deadline {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "no deadline remains for Darwin denied-group cleanup",
        ));
    }
    Ok(deadline)
}

#[cfg(any(target_os = "macos", test))]
fn await_darwin_owned_exit<F, N, P>(
    deadline: Instant,
    mut observe: F,
    mut now: N,
    mut pause: P,
) -> io::Result<()>
where
    F: FnMut() -> io::Result<bool>,
    N: FnMut() -> Instant,
    P: FnMut(Duration),
{
    let timed_out = || {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "Darwin denied-group leader exit exceeded the cleanup deadline",
        )
    };
    loop {
        if now() >= deadline {
            return Err(timed_out());
        }
        let exited = match observe() {
            Ok(exited) => exited,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => false,
            Err(error) => return Err(error),
        };
        // A late exit observation cannot authorize starting a ps witness.
        if now() >= deadline {
            return Err(timed_out());
        }
        if exited {
            return Ok(());
        }
        let remaining = deadline.saturating_duration_since(now());
        if remaining.is_zero() {
            return Err(timed_out());
        }
        pause(remaining.min(Duration::from_millis(2)));
    }
}

#[cfg(any(target_os = "macos", test))]
fn darwin_group_inspection_limits(deadline: Instant, now: Instant) -> io::Result<SubprocessLimits> {
    let remaining = deadline
        .checked_duration_since(now)
        .filter(|remaining| !remaining.is_zero())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "no cleanup deadline remains for Darwin group observation",
            )
        })?;
    let timeout = remaining.min(GROUP_CLEANUP_CAP);
    Ok(SubprocessLimits {
        timeout,
        poll_interval: timeout.min(Duration::from_millis(2)),
        max_stdout_bytes: GROUP_INSPECTION_STDOUT_LIMIT,
        max_stderr_bytes: GROUP_INSPECTION_STDERR_LIMIT,
        max_concurrent_children: 1,
    })
}

#[cfg(target_os = "macos")]
fn inspect_darwin_zombie_group(owned_pid: u32, deadline: Instant) -> io::Result<()> {
    let limits = darwin_group_inspection_limits(deadline, Instant::now())?;
    let runner =
        SubprocessRunner::new(limits).map_err(|error| io::Error::other(error.to_string()))?;
    // Use only the existing legacy backend: recursively using nonblocking
    // capture would require the same denied-group cleanup for ps itself.
    // This fixed observation carries no provider argv/input or inherited env.
    // It is a bounded observation, not an atomic or escaped-descendant proof.
    let observation = runner.run(
        &SubprocessCommand::new("/bin/ps")
            .args(["-axo", "pid=,pgid=,stat="])
            .clear_environment()
            .env("LC_ALL", "C")
            .current_directory("/"),
    );
    if Instant::now() >= deadline {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "Darwin group observation exceeded the cleanup deadline",
        ));
    }
    verify_darwin_group_observation(observation, owned_pid)
}

#[cfg(any(target_os = "macos", test))]
fn verify_darwin_group_observation(
    observation: Result<SubprocessOutput, SubprocessError>,
    owned_pid: u32,
) -> io::Result<()> {
    let output = observation.map_err(|error| {
        io::Error::other(format!("Darwin group-state observation failed: {error}"))
    })?;
    if output.exit_code != Some(0)
        || !output.stderr.is_empty()
        || output.stdout.len() > GROUP_INSPECTION_STDOUT_LIMIT
    {
        return Err(io::Error::other(
            "Darwin group-state observation was incomplete or reported diagnostics",
        ));
    }
    verify_darwin_zombie_snapshot(&output.stdout, owned_pid)
}

#[cfg(any(target_os = "macos", test))]
fn valid_darwin_zombie_state(state: &str) -> bool {
    let Some((first, modifiers)) = state.as_bytes().split_first() else {
        return false;
    };
    if *first != b'Z' || (modifiers.contains(&b'<') && modifiers.contains(&b'N')) {
        return false;
    }
    // BSD ps emits these state modifiers in this order. Unknown, duplicate or
    // reordered modifiers are not a trusted zombie-state observation.
    let mut previous = None;
    for modifier in modifiers {
        let Some(position) = b"<NXEVLs+".iter().position(|known| known == modifier) else {
            return false;
        };
        if previous.is_some_and(|previous| position <= previous) {
            return false;
        }
        previous = Some(position);
    }
    true
}

#[cfg(any(target_os = "macos", test))]
fn verify_darwin_zombie_snapshot(snapshot: &[u8], owned_pid: u32) -> io::Result<()> {
    let malformed = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Darwin process-state observation is malformed",
        )
    };
    if owned_pid <= 1
        || snapshot.len() > GROUP_INSPECTION_STDOUT_LIMIT
        || !snapshot.ends_with(b"\n")
    {
        return Err(malformed());
    }
    let text = std::str::from_utf8(snapshot).map_err(|_| malformed())?;
    let mut leader_present = false;
    let mut members = BTreeSet::new();
    for line in text.lines() {
        let mut fields = line.split_ascii_whitespace();
        let (Some(pid), Some(group), Some(state), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(malformed());
        };
        let parse_pid = |value: &str| -> io::Result<u32> {
            if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(malformed());
            }
            let value = value.parse::<u32>().map_err(|_| malformed())?;
            if value > i32::MAX as u32 {
                return Err(malformed());
            }
            Ok(value)
        };
        let pid = parse_pid(pid)?;
        let group = parse_pid(group)?;
        if !state.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(malformed());
        }
        if pid == owned_pid && group != owned_pid {
            return Err(malformed());
        }
        if group != owned_pid {
            continue;
        }
        if pid <= 1 || !members.insert(pid) {
            return Err(malformed());
        }
        if !valid_darwin_zombie_state(state) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "denied group signal still has a live or unknown member",
            ));
        }
        leader_present |= pid == owned_pid;
    }
    if !leader_present {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "owned zombie process-group leader is absent from observation",
        ));
    }
    Ok(())
}

pub(super) fn run<F>(
    command: &SubprocessCommand,
    input: &[u8],
    limits: SubprocessLimits,
    started: Instant,
    deadline: Instant,
    cancelled: &F,
) -> Result<SubprocessOutput, SubprocessError>
where
    F: Fn() -> bool,
{
    let program = command.display_program();
    check_progress(&program, limits, deadline, cancelled)?;
    let mut process = Command::new(command.program());
    process
        .args(command.arguments())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if command.clear_environment {
        process.env_clear();
    }
    process.envs(command.environment.iter().map(|(key, value)| (key, value)));
    if let Some(directory) = &command.current_directory {
        process.current_dir(directory);
    }
    let child = process.spawn().map_err(|error| SubprocessError::Spawn {
        program: program.clone(),
        message: error.to_string(),
    })?;
    let mut child = OwnedChild::new(child, deadline);
    let result = pump(&mut child, input, &program, limits, deadline, cancelled);
    // pump owns the IO handles, so they are closed before kill/reap on failure.
    // Kernel scheduling/spawn/reaping are not a hard real-time guarantee.
    let status = child.finish().map_err(|error| SubprocessError::Wait {
        program: program.clone(),
        message: match &result {
            Ok(_) => format!("subprocess cleanup failed: {error}"),
            Err(cause) => format!("{cause}; subprocess cleanup failed: {error}"),
        },
    })?;
    let (stdout, stderr) = result?;
    check_progress(&program, limits, deadline, cancelled)?;
    if !status.success() {
        return Err(SubprocessError::Exit {
            program,
            code: status.code(),
            stderr: String::from_utf8_lossy(&stderr).trim().to_owned(),
        });
    }
    Ok(SubprocessOutput {
        stdout,
        stderr,
        exit_code: status.code(),
        elapsed: started.elapsed(),
    })
}

fn nonblocking(fd: &impl AsFd) -> io::Result<()> {
    let flags = fcntl_getfl(fd)?;
    fcntl_setfl(fd, flags | OFlags::NONBLOCK)?;
    Ok(())
}

fn check_progress<F>(
    program: &str,
    limits: SubprocessLimits,
    deadline: Instant,
    cancelled: &F,
) -> Result<(), SubprocessError>
where
    F: Fn() -> bool,
{
    if cancelled() {
        return Err(SubprocessError::Cancelled {
            program: program.to_owned(),
        });
    }
    if Instant::now() >= deadline {
        return Err(SubprocessError::Timeout {
            program: program.to_owned(),
            timeout: limits.timeout,
        });
    }
    Ok(())
}

fn pump<F>(
    child: &mut OwnedChild,
    input: &[u8],
    program: &str,
    limits: SubprocessLimits,
    deadline: Instant,
    cancelled: &F,
) -> Result<(Vec<u8>, Vec<u8>), SubprocessError>
where
    F: Fn() -> bool,
{
    let missing = || SubprocessError::Internal {
        message: format!("{program} capture pipe was not created"),
    };
    let mut stdin = Some(child.child.stdin.take().ok_or_else(missing)?);
    let mut stdout = Some(child.child.stdout.take().ok_or_else(missing)?);
    let mut stderr = Some(child.child.stderr.take().ok_or_else(missing)?);
    for result in [
        nonblocking(stdin.as_ref().ok_or_else(missing)?),
        nonblocking(stdout.as_ref().ok_or_else(missing)?),
        nonblocking(stderr.as_ref().ok_or_else(missing)?),
    ] {
        result.map_err(|error| SubprocessError::Spawn {
            program: program.to_owned(),
            message: format!("cannot configure nonblocking capture: {error}"),
        })?;
    }
    let mut position = 0;
    let mut captured_stdout = Vec::new();
    let mut captured_stderr = Vec::new();
    if input.is_empty() {
        stdin = None;
    }

    loop {
        check_progress(program, limits, deadline, cancelled)?;
        let mut progressed = drain(
            &mut stdout,
            &mut captured_stdout,
            limits.max_stdout_bytes,
            OutputStream::Stdout,
            program,
        )?;
        check_progress(program, limits, deadline, cancelled)?;
        progressed |= drain(
            &mut stderr,
            &mut captured_stderr,
            limits.max_stderr_bytes,
            OutputStream::Stderr,
            program,
        )?;
        check_progress(program, limits, deadline, cancelled)?;
        let exited = child.poll_exited().map_err(|error| SubprocessError::Wait {
            program: program.to_owned(),
            message: error.to_string(),
        })?;
        if exited {
            stdin = None;
            if stdout.is_none() && stderr.is_none() {
                if position != input.len() {
                    return Err(SubprocessError::InputWrite {
                        program: program.to_owned(),
                        message: "child exited before all input bytes were written".to_owned(),
                    });
                }
                return Ok((captured_stdout, captured_stderr));
            }
        } else if let Some(writer) = stdin.as_mut() {
            let end = input.len().min(position.saturating_add(IO_TURN));
            match writer.write(&input[position..end]) {
                Ok(0) => {
                    return Err(SubprocessError::InputWrite {
                        program: program.to_owned(),
                        message: "stdin write made no progress".to_owned(),
                    });
                }
                Ok(count) => {
                    position += count;
                    progressed = true;
                    if position == input.len() {
                        stdin = None;
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => {
                    return Err(SubprocessError::InputWrite {
                        program: program.to_owned(),
                        message: error.to_string(),
                    });
                }
            }
        }
        check_progress(program, limits, deadline, cancelled)?;
        if !progressed {
            thread::sleep(
                limits
                    .poll_interval
                    .min(deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
}

fn drain<R: Read>(
    reader: &mut Option<R>,
    captured: &mut Vec<u8>,
    limit: usize,
    stream: OutputStream,
    program: &str,
) -> Result<bool, SubprocessError> {
    let Some(pipe) = reader.as_mut() else {
        return Ok(false);
    };
    let mut buffer = [0u8; IO_CHUNK];
    let mut total = 0;
    loop {
        // Read at most one byte past the cap; never retain that excess byte.
        let count_limit = IO_CHUNK.min(limit.saturating_sub(captured.len()).saturating_add(1));
        match pipe.read(&mut buffer[..count_limit]) {
            Ok(0) => {
                *reader = None;
                return Ok(true);
            }
            Ok(count) => {
                let observed = captured.len().saturating_add(count);
                if observed > limit {
                    return Err(SubprocessError::Truncated {
                        program: program.to_owned(),
                        stream,
                        limit_bytes: limit,
                        observed_bytes: observed,
                    });
                }
                if observed > captured.capacity() {
                    // Geometric growth avoids repeatedly copying a large
                    // capture, while the requested capacity never exceeds its
                    // byte cap. Allocator overhead is not an RSS guarantee.
                    let target = captured
                        .capacity()
                        .saturating_mul(2)
                        .max(observed)
                        .min(limit);
                    captured
                        .try_reserve_exact(target - captured.len())
                        .map_err(|error| SubprocessError::OutputRead {
                            program: program.to_owned(),
                            stream,
                            message: format!("capture allocation failed: {error}"),
                        })?;
                }
                captured.extend_from_slice(&buffer[..count]);
                total += count;
                if total >= IO_TURN {
                    return Ok(true);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(total != 0),
            // Return to the outer loop so repeated interrupts cannot starve
            // cancellation/deadline checks.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(total != 0),
            Err(error) => {
                return Err(SubprocessError::OutputRead {
                    program: program.to_owned(),
                    stream,
                    message: error.to_string(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subprocess::SubprocessRunner;
    use std::time::Duration;

    fn runner(stdout: usize, stderr: usize) -> SubprocessRunner {
        SubprocessRunner::new(SubprocessLimits {
            timeout: Duration::from_secs(2),
            poll_interval: Duration::from_millis(2),
            max_stdout_bytes: stdout,
            max_stderr_bytes: stderr,
            max_concurrent_children: 1,
        })
        .unwrap()
    }

    fn shell(script: &str) -> SubprocessCommand {
        SubprocessCommand::new("sh").args(["-c", script])
    }

    #[test]
    fn bidirectional_input_larger_than_pipe_capacity_has_no_deadlock() {
        let input = vec![b'x'; 1024 * 1024];
        let output = runner(input.len(), 0)
            .run_with_bounded_pipes_and_cancel(&shell("cat"), &input, || false)
            .unwrap();
        assert_eq!(output.stdout, input);
        assert!(output.stderr.is_empty());
    }

    #[test]
    fn stdout_overflow_terminates_without_waiting_for_child_exit() {
        let error = runner(17, 0)
            .run_with_bounded_pipes_and_cancel(
                &shell("while :; do printf abcdefgh; done"),
                &[],
                || false,
            )
            .unwrap_err();
        assert!(
            matches!(
                &error,
                SubprocessError::Truncated {
                    stream: OutputStream::Stdout,
                    limit_bytes: 17,
                    observed_bytes: 18,
                    ..
                }
            ),
            "unexpected stdout-overflow result: {error:?}"
        );
    }

    #[test]
    fn stderr_overflow_terminates_while_stdin_is_blocked() {
        let input = vec![0; 1024 * 1024];
        let error = runner(0, 17)
            .run_with_bounded_pipes_and_cancel(
                &shell("while :; do printf abcdefgh >&2; done"),
                &input,
                || false,
            )
            .unwrap_err();
        assert!(matches!(
            error,
            SubprocessError::Truncated {
                stream: OutputStream::Stderr,
                limit_bytes: 17,
                observed_bytes: 18,
                ..
            }
        ));
    }

    #[test]
    fn exact_and_zero_output_limits_are_distinct_from_excess() {
        assert_eq!(
            runner(3, 0)
                .run_with_bounded_pipes_and_cancel(&shell("printf abc"), &[], || false,)
                .unwrap()
                .stdout,
            b"abc"
        );
        assert!(
            runner(0, 0)
                .run_with_bounded_pipes_and_cancel(&shell("exit 0"), &[], || false,)
                .is_ok()
        );
        assert!(matches!(
            runner(0, 0).run_with_bounded_pipes_and_cancel(&shell("printf x"), &[], || false,),
            Err(SubprocessError::Truncated {
                limit_bytes: 0,
                observed_bytes: 1,
                ..
            })
        ));
    }

    #[test]
    fn cancellation_and_deadline_stop_nonreading_children() {
        let started = Instant::now();
        assert!(matches!(
            runner(0, 0).run_with_bounded_pipes_and_cancel(
                &shell("while :; do :; done"),
                &[0; 32],
                || started.elapsed() >= Duration::from_millis(25),
            ),
            Err(SubprocessError::Cancelled { .. })
        ));
        let mut limits = runner(0, 0).limits();
        limits.timeout = Duration::from_millis(25);
        assert!(matches!(
            SubprocessRunner::new(limits)
                .unwrap()
                .run_with_bounded_pipes_and_cancel(&shell("while :; do :; done"), &[0; 32], || {
                    false
                },),
            Err(SubprocessError::Timeout { .. })
        ));
    }

    #[test]
    fn exited_leader_cleans_same_group_pipe_holders_before_reaping() {
        let output = runner(4, 0)
            .run_with_bounded_pipes_and_cancel(
                &shell("sleep 10 & printf done; exit 0"),
                &[],
                || false,
            )
            .unwrap();
        assert_eq!(output.stdout, b"done");
    }

    #[test]
    fn nonzero_exit_retains_bounded_diagnostics() {
        let error = runner(0, 32)
            .run_with_bounded_pipes_and_cancel(&shell("printf denied >&2; exit 7"), &[], || false)
            .unwrap_err();
        assert!(
            matches!(error, SubprocessError::Exit { code: Some(7), ref stderr, .. } if stderr == "denied")
        );
    }

    #[test]
    fn pre_cancelled_request_does_not_spawn_missing_executable() {
        let error = runner(0, 0)
            .run_with_bounded_pipes_and_cancel(
                &SubprocessCommand::new("/synthetic/not-installed/provider"),
                &[],
                || true,
            )
            .unwrap_err();
        assert!(matches!(error, SubprocessError::Cancelled { .. }));
    }

    #[test]
    fn darwin_denied_group_cleanup_uses_one_nonrenewable_deadline() {
        let now = Instant::now();
        let original = now + Duration::from_secs(30);
        let first = darwin_group_cleanup_deadline(original, None, now).unwrap();
        assert_eq!(first, now + Duration::from_secs(2));
        let later = now + Duration::from_millis(75);
        assert_eq!(
            darwin_group_cleanup_deadline(original, Some(first), later).unwrap(),
            first
        );
        assert_eq!(
            darwin_group_inspection_limits(first, later)
                .unwrap()
                .timeout,
            Duration::from_millis(1925)
        );
        assert!(darwin_group_cleanup_deadline(original, Some(first), first).is_err());
        let short = now + Duration::from_millis(25);
        assert_eq!(
            darwin_group_cleanup_deadline(short, None, now).unwrap(),
            short
        );
        assert!(darwin_group_cleanup_deadline(now, None, now).is_err());
    }

    #[test]
    fn darwin_owned_exit_poll_retries_only_pending_or_interrupted_observations() {
        use std::cell::Cell;

        let started = Instant::now();
        let clock = Cell::new(started);
        let polls = Cell::new(0);
        let result = await_darwin_owned_exit(
            started + Duration::from_secs(1),
            || {
                let poll = polls.get() + 1;
                polls.set(poll);
                match poll {
                    1 => Err(io::Error::from(rustix::io::Errno::INTR)),
                    2 => Ok(false),
                    _ => Ok(true),
                }
            },
            || clock.get(),
            |duration| clock.set(clock.get() + duration),
        );
        result.unwrap();
        assert_eq!(polls.get(), 3);
        assert_eq!(clock.get(), started + Duration::from_millis(4));
    }

    #[test]
    fn darwin_owned_exit_poll_bounds_persistent_live_or_interrupted_state() {
        use std::cell::{Cell, RefCell};

        for interrupted in [false, true] {
            let started = Instant::now();
            let deadline = started + Duration::from_millis(5);
            let clock = Cell::new(started);
            let polls = Cell::new(0);
            let pauses = RefCell::new(Vec::new());
            let error = await_darwin_owned_exit(
                deadline,
                || {
                    polls.set(polls.get() + 1);
                    if interrupted {
                        Err(io::Error::from(rustix::io::Errno::INTR))
                    } else {
                        Ok(false)
                    }
                },
                || clock.get(),
                |duration| {
                    pauses.borrow_mut().push(duration);
                    clock.set(clock.get() + duration);
                },
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::TimedOut);
            assert_eq!(polls.get(), 3);
            assert_eq!(clock.get(), deadline);
            assert_eq!(
                pauses.into_inner(),
                [
                    Duration::from_millis(2),
                    Duration::from_millis(2),
                    Duration::from_millis(1),
                ]
            );
        }
    }

    #[test]
    fn darwin_owned_exit_poll_refuses_ownership_or_permission_errors_immediately() {
        use std::cell::Cell;

        for code in [
            rustix::io::Errno::CHILD.raw_os_error(),
            rustix::io::Errno::PERM.raw_os_error(),
            rustix::io::Errno::IO.raw_os_error(),
        ] {
            let started = Instant::now();
            let polls = Cell::new(0);
            let paused = Cell::new(false);
            let error = await_darwin_owned_exit(
                started + Duration::from_secs(1),
                || {
                    polls.set(polls.get() + 1);
                    Err(io::Error::from_raw_os_error(code))
                },
                || started,
                |_| paused.set(true),
            )
            .unwrap_err();
            assert_eq!(error.raw_os_error(), Some(code));
            assert_eq!(polls.get(), 1);
            assert!(!paused.get());
        }
    }

    #[test]
    fn darwin_owned_exit_poll_refuses_expired_budget_and_late_exit() {
        use std::cell::Cell;

        let started = Instant::now();
        let deadline = started + Duration::from_millis(5);
        let polls = Cell::new(0);
        let paused = Cell::new(false);
        let error = await_darwin_owned_exit(
            deadline,
            || {
                polls.set(polls.get() + 1);
                Ok(true)
            },
            || deadline,
            |_| paused.set(true),
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(polls.get(), 0);
        assert!(!paused.get());

        let clock = Cell::new(started);
        let error = await_darwin_owned_exit(
            deadline,
            || {
                polls.set(polls.get() + 1);
                clock.set(deadline);
                Ok(true)
            },
            || clock.get(),
            |_| paused.set(true),
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(polls.get(), 1);
        assert!(!paused.get());
    }

    #[test]
    fn darwin_group_inspection_budget_never_extends_the_original_deadline() {
        let now = Instant::now();
        for deadline in [now, now - Duration::from_millis(1)] {
            assert!(darwin_group_inspection_limits(deadline, now).is_err());
        }
        let short = darwin_group_inspection_limits(now + Duration::from_millis(75), now).unwrap();
        assert_eq!(short.timeout, Duration::from_millis(75));
        assert_eq!(short.max_stdout_bytes, 1024 * 1024);
        assert_eq!(short.max_stderr_bytes, 16 * 1024);
        assert_eq!(short.max_concurrent_children, 1);
        let long = darwin_group_inspection_limits(now + Duration::from_secs(30), now).unwrap();
        assert_eq!(long.timeout, Duration::from_secs(2));
    }

    #[test]
    fn darwin_group_snapshot_requires_an_owned_zombie_only_group() {
        for snapshot in [
            b"42 42 Z\n".as_slice(),
            b"0 0 S\n42 42 Z<\n43 42 Z+\n77 77 R\n".as_slice(),
            b"42 42 ZNXVLs+\n43 42 Z<\n".as_slice(),
        ] {
            verify_darwin_zombie_snapshot(snapshot, 42).unwrap();
        }
    }

    #[test]
    fn darwin_group_snapshot_refuses_live_missing_unknown_or_malformed_members() {
        let snapshots: &[&[u8]] = &[
            b"",
            b"\n",
            b"43 42 Z\n",
            b"42 77 Z\n",
            b"42 42 Z",
            b"42 77 S\n42 42 Z\n",
            b"42 42 Z\n42 77 S\n",
            b"42 42 R\n",
            b"42 42 Z\n43 42 S<\n",
            b"42 42 ?\n",
            b"42 42 ZZ\n",
            b"42 42 Z?\n",
            b"42 42 Z<<\n",
            b"42 42 ZN<\n",
            b"42 42 Z\0\n",
            b"42 42 Z\n42 42 Z\n",
            b"pid pgid stat\n",
            b"-42 42 Z\n",
            b"42 +42 Z\n",
            b"4294967296 42 Z\n",
            b"42 42\n",
            b"42 42 Z extra\n",
            b"42 42 \xff\n",
        ];
        for snapshot in snapshots {
            assert!(
                verify_darwin_zombie_snapshot(snapshot, 42).is_err(),
                "incomplete state was accepted: {snapshot:?}"
            );
        }
        assert!(verify_darwin_zombie_snapshot(b"1 1 Z\n", 1).is_err());
        let mut excessive = b"42 42 Z\n".to_vec();
        excessive.resize(1024 * 1024 + 1, b' ');
        assert!(verify_darwin_zombie_snapshot(&excessive, 42).is_err());
    }

    #[test]
    fn darwin_group_observation_refuses_failed_partial_or_diagnostic_output() {
        let valid = SubprocessOutput {
            stdout: b"42 42 Z<\n".to_vec(),
            stderr: Vec::new(),
            exit_code: Some(0),
            elapsed: Duration::ZERO,
        };
        verify_darwin_group_observation(Ok(valid.clone()), 42).unwrap();
        for failure in [
            SubprocessError::Timeout {
                program: "/bin/ps".to_owned(),
                timeout: Duration::from_millis(1),
            },
            SubprocessError::Truncated {
                program: "/bin/ps".to_owned(),
                stream: OutputStream::Stdout,
                limit_bytes: 1024 * 1024,
                observed_bytes: 1024 * 1024 + 1,
            },
            SubprocessError::Exit {
                program: "/bin/ps".to_owned(),
                code: Some(1),
                stderr: "observation denied".to_owned(),
            },
            SubprocessError::Spawn {
                program: "/bin/ps".to_owned(),
                message: "unavailable".to_owned(),
            },
        ] {
            assert!(verify_darwin_group_observation(Err(failure), 42).is_err());
        }
        for exit_code in [None, Some(1)] {
            let mut output = valid.clone();
            output.exit_code = exit_code;
            assert!(verify_darwin_group_observation(Ok(output), 42).is_err());
        }
        let mut warning = valid.clone();
        warning.stderr = b"partial observation\n".to_vec();
        assert!(verify_darwin_group_observation(Ok(warning), 42).is_err());
        let mut excessive = valid;
        excessive.stdout = vec![b' '; 1024 * 1024 + 1];
        assert!(verify_darwin_group_observation(Ok(excessive), 42).is_err());
    }

    #[cfg(target_os = "macos")]
    fn darwin_owned_shell(script: &str, deadline: Instant) -> OwnedChild {
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0);
        OwnedChild::new(command.spawn().unwrap(), deadline)
    }

    #[cfg(target_os = "macos")]
    fn darwin_observe_owned_exit(child: &mut OwnedChild, deadline: Instant) {
        loop {
            match child.confirm_owned_exit_without_reaping() {
                Ok(()) => return,
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    assert!(Instant::now() < deadline, "owned child did not exit");
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) => panic!("owned exit observation failed: {error}"),
            }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_expired_exit_poll_still_detects_a_reap_during_its_final_pause() {
        use std::cell::Cell;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        let pid = child.pid;
        let clock = Cell::new(Instant::now());
        let poll_deadline = clock.get() + Duration::from_millis(1);
        let reaped = Cell::new(false);
        // Keep the owner outside the unwind boundary. The simulated last
        // pending observation pauses while a real owned wait status is reaped,
        // then reaches its deadline before the poll can observe ownership loss.
        let attempt = catch_unwind(AssertUnwindSafe(|| {
            child.await_darwin_owned_exit_with(|_| {
                await_darwin_owned_exit(
                    poll_deadline,
                    || Ok(false),
                    || clock.get(),
                    |_| {
                        let status = waitid(WaitId::Pid(pid), WaitIdOptions::EXITED);
                        reaped.set(matches!(status, Ok(Some(_))));
                        clock.set(poll_deadline);
                    },
                )
            })
        }));
        let ownership_after_poll = child.wait_owned;
        // This child was already exited before the control. In particular,
        // never let assertion unwinding signal the controlled reaped identity.
        child.wait_owned = false;
        let result = attempt.expect("failed polling unexpectedly panicked");
        assert!(
            reaped.get(),
            "the controlled final pause did not reap its leader"
        );
        assert!(matches!(
            result,
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::CHILD.raw_os_error())
        ));
        assert!(!ownership_after_poll);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_failed_exit_poll_preserves_its_error_while_the_child_is_still_owned() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("while :; do :; done", deadline);
        let error = child
            .await_darwin_owned_exit_with(|_| {
                Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "synthetic owned-exit polling timeout",
                ))
            })
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(error.to_string(), "synthetic owned-exit polling timeout");
        assert!(child.wait_owned);
        assert!(!child.exit_observed);
        assert!(!child.group_cleanup_complete);
        // Raw NOWAIT None is an owned live child, not cleanup success. Its
        // original polling failure survives until ordinary kill-before-reap.
        assert!(!child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_denied_group_exit_wait_observes_a_real_transition_without_reaping() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("while :; do :; done", deadline);
        assert!(!child.observe_owned_exit_without_reaping().unwrap());
        // An owned direct-child signal creates a real live-to-exited transition;
        // the helper must observe its completion without consuming the status.
        child.child.kill().unwrap();
        await_darwin_owned_exit(
            deadline,
            || child.observe_owned_exit_without_reaping(),
            Instant::now,
            thread::sleep,
        )
        .unwrap();
        assert!(child.exit_observed);
        assert!(child.wait_owned);
        assert!(!child.group_cleanup_complete);
        child.verify_darwin_zombie_group(deadline).unwrap();
        assert!(!child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_denied_group_exit_wait_refuses_a_persistently_live_owned_leader() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("while :; do :; done", deadline);
        let error = await_darwin_owned_exit(
            Instant::now() + Duration::from_millis(25),
            || child.observe_owned_exit_without_reaping(),
            Instant::now,
            thread::sleep,
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(child.wait_owned);
        assert!(!child.exit_observed);
        assert!(!child.group_cleanup_complete);
        // Waiting did not authorize success. Ordinary owned-group signaling
        // still terminates the live child before any reap.
        assert!(!child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_denied_group_exit_wait_refuses_an_actually_lost_wait_identity() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        child.child.wait().unwrap();
        // Keep ownership outside the unwind boundary after this controlled
        // reap, and disarm it before assertions even if a regression is found.
        let attempt = catch_unwind(AssertUnwindSafe(|| {
            await_darwin_owned_exit(
                deadline,
                || child.observe_owned_exit_without_reaping(),
                Instant::now,
                thread::sleep,
            )
        }));
        let ownership_after_poll = child.wait_owned;
        child.wait_owned = false;
        let result = attempt.expect("exit polling unexpectedly panicked");
        assert!(matches!(
            result,
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::CHILD.raw_os_error())
        ));
        assert!(!ownership_after_poll);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_native_zombie_group_is_verified_before_its_leader_is_reaped() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        inspect_darwin_zombie_group(child.child.id(), deadline).unwrap();
        assert_eq!(
            kill_process_group(child.pid, Signal::KILL),
            Err(rustix::io::Errno::PERM)
        );
        child.signal_group().unwrap();
        assert!(child.group_cleanup_complete);
        assert!(child.wait_owned);
        assert!(
            waitid(
                WaitId::Pid(child.pid),
                WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
            )
            .unwrap()
            .is_some()
        );
        assert!(child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_permission_fallback_refuses_a_live_owned_leader() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("while :; do :; done", deadline);
        assert!(child.verify_darwin_zombie_group(deadline).is_err());
        assert!(!child.exit_observed);
        assert!(!child.group_cleanup_complete);
        assert!(child.wait_owned);
        // This real owned live group still uses the ordinary signal path.
        assert!(!child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_owned_exit_recheck_refuses_a_lost_wait_identity() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        child.child.wait().unwrap();
        // Model a competing reaper with a real owned child. This performs only
        // the NOWAIT lookup after reap, never a process-group signal.
        let result = child.confirm_owned_exit_without_reaping();
        let ownership_after_lookup = child.wait_owned;
        // Guard the test's unwind path even if a future regression forgets to
        // clear ownership; Drop must never signal this already-reaped PID.
        child.wait_owned = false;
        assert!(matches!(
            result,
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::CHILD.raw_os_error())
        ));
        assert!(!ownership_after_lookup);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_failed_observation_still_rechecks_ownership_before_returning() {
        use std::cell::Cell;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        let pid = child.pid;
        let reaped = Cell::new(false);
        // Keep OwnedChild outside the unwind boundary: even a future assertion
        // or panic after the controlled reap must not make Drop signal that PID.
        let attempt = catch_unwind(AssertUnwindSafe(|| {
            child.verify_darwin_zombie_group_with(deadline, |_, _| {
                let status =
                    waitid(WaitId::Pid(pid), WaitIdOptions::EXITED).map_err(io::Error::from)?;
                reaped.set(status.is_some());
                Err(io::Error::other(
                    "synthetic process-state observation failure",
                ))
            })
        }));
        let ownership_after_observation = child.wait_owned;
        child.wait_owned = false;
        let result = attempt.expect("verification unexpectedly panicked");
        assert!(
            reaped.get(),
            "the controlled observer did not reap its owned leader"
        );
        assert!(matches!(
            result,
            Err(ref error)
                if error.raw_os_error() == Some(rustix::io::Errno::CHILD.raw_os_error())
        ));
        assert!(!ownership_after_observation);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_failed_observation_is_not_accepted_when_ownership_remains_valid() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        let error = child
            .verify_darwin_zombie_group_with(deadline, |_, _| {
                Err(io::Error::other(
                    "synthetic process-state observation failure",
                ))
            })
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(
            error.to_string(),
            "synthetic process-state observation failure"
        );
        assert!(child.wait_owned);
        assert!(!child.group_cleanup_complete);
        // The failed observation did not release identity. Ordinary cleanup
        // now obtains its own complete witness before reaping this leader.
        assert!(child.finish().unwrap().success());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_zombie_witness_refuses_a_live_same_group_descendant() {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut child = darwin_owned_shell("/bin/sleep 10 & exit 0", deadline);
        darwin_observe_owned_exit(&mut child, deadline);
        let error = child.verify_darwin_zombie_group(deadline).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(error.to_string().contains("live or unknown member"));
        assert!(child.wait_owned);
        assert!(!child.group_cleanup_complete);
        // A real live descendant is still signalled by the ordinary group path;
        // the owned leader remains unreaped until that request has completed.
        assert!(child.finish().unwrap().success());
        assert!(!child.wait_owned);
    }
}
