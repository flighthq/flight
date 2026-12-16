use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;

use flight_host_shell::*;
use flight_shell::{
    ShellProcess, ShellProcessOptions, spawn_shell_process, terminate_shell_process,
};
use flight_stream::{close_writable_stream, read_readable_stream, write_writable_stream};
use futures::executor::block_on;

const CHILD_TEST_NAME: &str =
    "flight_host_shell_native_shell_host_test::native_shell_child_process";
const CHILD_MODE_ENV: &str = "FLIGHT_HOST_SHELL_CHILD_MODE";
const CHILD_CWD_ENV: &str = "FLIGHT_HOST_SHELL_CHILD_CWD";

#[test]
fn native_shell_child_process() {
    let Ok(mode) = std::env::var(CHILD_MODE_ENV) else {
        return;
    };
    match mode.as_str() {
        #[cfg(unix)]
        "broken_pipe" => {
            let host = create_native_shell_host();
            let options = ShellProcessOptions {
                environment: Some(
                    [(CHILD_MODE_ENV.to_string(), "nonzero".to_string())]
                        .into_iter()
                        .collect(),
                ),
                ..Default::default()
            };
            let mut child = spawn_test_child(&host, &options);
            assert_eq!(block_on(child.exit.clone()).read().unwrap().code, Some(23));
            // SAFETY: Only this isolated test process adopts a C caller's default disposition.
            unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
            assert!(block_on(write_writable_stream(&mut child.stdin, b"closed")).is_err());
            // SAFETY: Verify the library didn't change the process-wide disposition.
            assert_eq!(
                unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) },
                libc::SIG_DFL
            );
        }
        "echo" => {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input).unwrap();
            print!("stdout:{input}");
            eprint!("stderr:{input}");
            assert_eq!(
                std::env::current_dir().unwrap().to_string_lossy(),
                std::env::var(CHILD_CWD_ENV).unwrap()
            );
            std::io::stdout().flush().unwrap();
            std::io::stderr().flush().unwrap();
        }
        "nonzero" => std::process::exit(23),
        "sleep" => std::thread::sleep(Duration::from_secs(60)),
        other => panic!("unknown child mode {other}"),
    }
}

mod create_native_shell_host {
    use super::*;

    #[test]
    fn lends_the_process_capability_in_the_group() {
        let host = create_native_shell_host();
        let group = get_native_shell_host_capabilities(&host);
        let process = group.process.as_ref().unwrap();
        assert!(Arc::ptr_eq(
            &process.spawn,
            &get_native_shell_host_process_capability(&host).spawn
        ));
        assert!(group.beep.is_none());
        assert!(group.external.is_none());
        assert!(group.path_open.is_none());
        assert!(group.path_reveal.is_none());
        assert!(group.shortcut_link.is_none());
        assert!(group.trash.is_none());
    }
}

mod spawn_shell_process_native {
    use super::*;

    #[test]
    fn pipes_stdin_stdout_and_stderr_with_environment_and_cwd() {
        let host = create_native_shell_host();
        let cwd = std::env::temp_dir().canonicalize().unwrap();
        let cwd_text = cwd.to_string_lossy().to_string();
        let options = ShellProcessOptions {
            cwd: Some(cwd_text.clone()),
            environment: Some(
                [
                    (CHILD_MODE_ENV.to_string(), "echo".to_string()),
                    (CHILD_CWD_ENV.to_string(), cwd_text),
                ]
                .into_iter()
                .collect(),
            ),
        };
        let mut process = spawn_test_child(&host, &options);
        write_all(&mut process, b"hello process\n");
        block_on(close_writable_stream(&mut process.stdin)).unwrap();
        let stdout = read_all(&mut process.stdout);
        let stderr = read_all(&mut process.stderr);
        let status = block_on(process.exit.clone());
        let status = status.read().unwrap();
        assert_eq!(status.code, Some(0), "stdout={stdout:?} stderr={stderr:?}");
        assert_eq!(status.signal, None);
        assert!(stdout.contains("stdout:hello process\n"));
        assert!(stderr.contains("stderr:hello process\n"));
    }

    #[test]
    #[cfg(unix)]
    fn closed_child_input_returns_an_error_with_default_sigpipe() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", CHILD_TEST_NAME])
            .env(CHILD_MODE_ENV, "broken_pipe")
            .status()
            .unwrap();
        assert!(status.success(), "{status}");
    }

    #[test]
    fn reports_a_nonzero_exit_code() {
        let host = create_native_shell_host();
        let options = ShellProcessOptions {
            environment: Some(
                [(CHILD_MODE_ENV.to_string(), "nonzero".to_string())]
                    .into_iter()
                    .collect(),
            ),
            ..ShellProcessOptions::default()
        };
        let process = spawn_test_child(&host, &options);
        let status = block_on(process.exit.clone());
        let status = status.read().unwrap();
        assert_eq!(status.code, Some(23));
        assert_eq!(status.signal, None);
    }

    #[test]
    fn terminate_settles_the_exit_status() {
        let host = create_native_shell_host();
        let options = ShellProcessOptions {
            environment: Some(
                [(CHILD_MODE_ENV.to_string(), "sleep".to_string())]
                    .into_iter()
                    .collect(),
            ),
            ..ShellProcessOptions::default()
        };
        let process = spawn_test_child(&host, &options);
        terminate_shell_process(&process);
        terminate_shell_process(&process);
        let status = block_on(process.exit.clone());
        let status = status.read().unwrap();
        assert!(status.code.is_some() || status.signal.is_some());
    }

    #[test]
    fn a_missing_executable_is_refused_at_spawn_with_the_os_reason() {
        let host = create_native_shell_host();
        let command = std::env::temp_dir()
            .join("flight-host-shell-definitely-missing-executable")
            .to_string_lossy()
            .to_string();
        let error = spawn_shell_process(
            get_native_shell_host_process_capability(&host),
            &command,
            &[],
            None,
        )
        .err()
        .expect("a missing executable cannot have a process handle");
        assert!(
            error
                .message
                .contains("flight-host-shell-definitely-missing-executable")
        );
        assert!(error.message.contains("os error"));
    }
}

fn spawn_test_child(host: &NativeShellHost, options: &ShellProcessOptions) -> ShellProcess {
    let command = std::env::current_exe()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let args = vec![
        "--exact".to_string(),
        CHILD_TEST_NAME.to_string(),
        "--nocapture".to_string(),
    ];
    return spawn_shell_process(
        get_native_shell_host_process_capability(host),
        &command,
        &args,
        Some(options),
    )
    .expect("launch the test executable");
}

fn write_all(process: &mut ShellProcess, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        let written = block_on(write_writable_stream(&mut process.stdin, bytes)).unwrap();
        bytes = &bytes[written..];
    }
}

fn read_all(stream: &mut flight_stream::ReadableStream) -> String {
    let mut bytes = Vec::new();
    let mut buffer = [0; 1024];
    loop {
        let count = block_on(read_readable_stream(&mut buffer, stream)).unwrap();
        if count == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
    return String::from_utf8(bytes).unwrap();
}
