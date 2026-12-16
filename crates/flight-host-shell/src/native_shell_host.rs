//! Native shell process host lifetime and capability getters.

use std::pin::Pin;
use std::process::{ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Arc, RwLock, mpsc};
use std::task::{Context, Poll};
use std::time::Duration;

use flight_entity::{FlightError, FlightErrorKind};
use flight_shell::{
    HostShellCapabilities, HostShellProcessCapability, ShellProcess, ShellProcessExitStatus,
    ShellProcessOptions, create_shell_process,
};
use flight_stream::{create_readable_stream, create_shared_future, create_writable_stream};
use futures::channel::oneshot;
use futures::io::{AllowStdIo, AsyncWrite};

use crate::types::*;

/// Creates a native shell host. Creation starts no process and cannot fail.
pub fn create_native_shell_host() -> NativeShellHost {
    let process = HostShellProcessCapability {
        spawn: Arc::new(spawn_native_shell_process),
    };
    return NativeShellHost {
        capabilities: HostShellCapabilities {
            process: Some(process.clone()),
            ..HostShellCapabilities::default()
        },
        process,
    };
}

/// Borrows the shell capability group, with only its native process slot filled.
pub fn get_native_shell_host_capabilities(host: &NativeShellHost) -> &HostShellCapabilities {
    return &host.capabilities;
}

/// Borrows the native child-process capability.
pub fn get_native_shell_host_process_capability(
    host: &NativeShellHost,
) -> &HostShellProcessCapability {
    return &host.process;
}

fn spawn_native_shell_process(
    command: &str,
    args: &[String],
    options: Option<&ShellProcessOptions>,
) -> Result<ShellProcess, FlightError> {
    let mut child = Command::new(command);
    child
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(options) = options {
        if let Some(cwd) = &options.cwd {
            child.current_dir(cwd);
        }
        if let Some(environment) = &options.environment {
            child.envs(environment);
        }
    }
    let mut child = child.spawn().map_err(|error| FlightError {
        kind: FlightErrorKind::Error,
        message: format!("Could not launch {command:?}: {error}"),
    })?;
    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (terminate_sender, terminate_receiver) = mpsc::channel();
    let (exit_sender, exit_receiver) = oneshot::channel();
    std::thread::spawn(move || {
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let _ = exit_sender.send(to_shell_process_exit_status(status));
                    return;
                }
                Ok(None) => {}
                Err(_) => {
                    let _ = exit_sender.send(ShellProcessExitStatus::default());
                    return;
                }
            }
            match terminate_receiver.recv_timeout(Duration::from_millis(10)) {
                Ok(()) => {
                    let _ = child.kill();
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }
    });
    let exit = create_shared_future(Box::pin(async move {
        let status = exit_receiver.await.unwrap_or_default();
        return Arc::new(RwLock::new(status));
    }));
    return Ok(create_shell_process(
        exit,
        create_readable_stream(Box::new(AllowStdIo::new(stderr))),
        create_writable_stream(Box::new(ChildStdinWriter::new(stdin))),
        create_readable_stream(Box::new(AllowStdIo::new(stdout))),
        Arc::new(move || {
            let _ = terminate_sender.send(());
        }),
    ));
}

fn to_shell_process_exit_status(status: ExitStatus) -> ShellProcessExitStatus {
    if let Some(code) = status.code() {
        return ShellProcessExitStatus {
            code: Some(code),
            signal: None,
        };
    }
    return ShellProcessExitStatus {
        code: None,
        signal: get_exit_signal_name(&status),
    };
}

#[cfg(unix)]
fn get_exit_signal_name(status: &ExitStatus) -> Option<String> {
    use std::os::unix::process::ExitStatusExt;

    let signal = status.signal()?;
    return Some(get_unix_signal_name(signal));
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn get_unix_signal_name(signal: i32) -> String {
    let name = match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        7 => "SIGBUS",
        8 => "SIGFPE",
        9 => "SIGKILL",
        10 => "SIGUSR1",
        11 => "SIGSEGV",
        12 => "SIGUSR2",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        16 => "SIGSTKFLT",
        17 => "SIGCHLD",
        18 => "SIGCONT",
        19 => "SIGSTOP",
        20 => "SIGTSTP",
        21 => "SIGTTIN",
        22 => "SIGTTOU",
        23 => "SIGURG",
        24 => "SIGXCPU",
        25 => "SIGXFSZ",
        26 => "SIGVTALRM",
        27 => "SIGPROF",
        28 => "SIGWINCH",
        29 => "SIGIO",
        30 => "SIGPWR",
        31 => "SIGSYS",
        _ => return format!("SIG{signal}"),
    };
    return name.to_string();
}

#[cfg(any(target_os = "ios", target_os = "macos"))]
fn get_unix_signal_name(signal: i32) -> String {
    let name = match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        7 => "SIGEMT",
        8 => "SIGFPE",
        9 => "SIGKILL",
        10 => "SIGBUS",
        11 => "SIGSEGV",
        12 => "SIGSYS",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        16 => "SIGURG",
        17 => "SIGSTOP",
        18 => "SIGTSTP",
        19 => "SIGCONT",
        20 => "SIGCHLD",
        21 => "SIGTTIN",
        22 => "SIGTTOU",
        23 => "SIGIO",
        24 => "SIGXCPU",
        25 => "SIGXFSZ",
        26 => "SIGVTALRM",
        27 => "SIGPROF",
        28 => "SIGWINCH",
        29 => "SIGINFO",
        30 => "SIGUSR1",
        31 => "SIGUSR2",
        _ => return format!("SIG{signal}"),
    };
    return name.to_string();
}

#[cfg(all(
    unix,
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "macos"
    ))
))]
fn get_unix_signal_name(signal: i32) -> String {
    let name = match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        8 => "SIGFPE",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        _ => return format!("SIG{signal}"),
    };
    return name.to_string();
}

#[cfg(not(unix))]
fn get_exit_signal_name(_status: &ExitStatus) -> Option<String> {
    return None;
}

// Native consumers can retain SIG_DFL even though Rust binaries normally ignore SIGPIPE.
// Change only this thread's mask and leave any signal already pending for the caller.
#[cfg(unix)]
fn write_without_sigpipe(write: impl FnOnce() -> std::io::Result<usize>) -> std::io::Result<usize> {
    struct RestoreMask(libc::sigset_t);

    impl Drop for RestoreMask {
        fn drop(&mut self) {
            // SAFETY: The guard holds the calling thread's original mask.
            unsafe { libc::pthread_sigmask(libc::SIG_SETMASK, &self.0, std::ptr::null_mut()) };
        }
    }

    // SAFETY: All signal sets are local, initialized before use and valid through each call.
    unsafe {
        let mut pipes = std::mem::zeroed();
        let mut previous = std::mem::zeroed();
        let mut pending = std::mem::zeroed();
        libc::sigemptyset(&mut pipes);
        libc::sigaddset(&mut pipes, libc::SIGPIPE);
        let error = libc::pthread_sigmask(libc::SIG_BLOCK, &pipes, &mut previous);
        if error != 0 {
            return Err(std::io::Error::from_raw_os_error(error));
        }
        let _restore = RestoreMask(previous);
        if libc::sigpending(&mut pending) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let already_pending = libc::sigismember(&pending, libc::SIGPIPE) == 1;
        let result = write();
        // Ignored signals may never be queued. Only wait for a newly pending SIGPIPE.
        if !already_pending
            && matches!(&result, Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe)
            && libc::sigpending(&mut pending) == 0
            && libc::sigismember(&pending, libc::SIGPIPE) == 1
        {
            let mut signal = 0;
            while libc::sigwait(&pipes, &mut signal) == libc::EINTR {}
        }
        return result;
    }
}

struct ChildStdinWriter {
    inner: Option<ChildStdin>,
}

impl ChildStdinWriter {
    fn new(inner: ChildStdin) -> Self {
        return Self { inner: Some(inner) };
    }
}

impl AsyncWrite for ChildStdinWriter {
    fn poll_write(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        use std::io::Write;

        let Some(inner) = &mut self.inner else {
            return Poll::Ready(Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "child stdin is closed",
            )));
        };
        #[cfg(unix)]
        let result = write_without_sigpipe(|| inner.write(bytes));
        #[cfg(not(unix))]
        let result = inner.write(bytes);
        return Poll::Ready(result);
    }

    fn poll_flush(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        use std::io::Write;

        let Some(inner) = &mut self.inner else {
            return Poll::Ready(Ok(()));
        };
        return Poll::Ready(inner.flush());
    }

    fn poll_close(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        use std::io::Write;

        let result = match &mut self.inner {
            Some(inner) => inner.flush(),
            None => Ok(()),
        };
        self.inner = None;
        return Poll::Ready(result);
    }
}
