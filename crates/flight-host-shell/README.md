# flight-host-shell

Native child-process support for Flight's shell capability seam. A host lends one process
capability backed by `std::process`: commands receive an argument vector without shell
parsing, optional environment entries overlay the ambient environment, and an optional working
directory is applied before launch. Every child owns piped stdin, stdout, and stderr byte streams,
a shared exit status, and an idempotent termination request.

This is a native host crate. Web hosts keep the optional process capability absent.

A launch refusal returns `Err(FlightError)` from `spawn_shell_process` immediately.
The message names the command and includes the operating system error. A child that
started and exited with a nonzero status still returns a process. In C, pass an
optional final `char **out_error` to `flight_spawn_native_shell_process`. A refusal
returns NULL and fills the output with a string to release with `flight_free_string`.
Success clears the output. Native Haxe exposes the same output on
`flight.HostShell.spawnNativeShellProcess`.

On Unix, writes to closed child stdin return a stream error even when the caller uses the
default SIGPIPE disposition. The host leaves the process-wide signal handler unchanged.
