# flight-host-platform-native

Native platform identity for Flight. A native platform host lends one `HostPlatformCapability`.
It fills `PlatformInfo` from the compile-time target: the OS name and kind, the architecture in the
platform vocabulary (`x64`, `arm64`, ...), the pointer width, byte order, and the `native` runtime.
It adds what the running OS reports: on Linux, the kernel release, the kernel build, and the
`os-release` distribution id and version.

A target that Flight has no platform name for reads as `unknown`, and so does any field the OS does
not report. Each `get_info` call reads a fresh snapshot.

SDL and winit also borrow a snapshot of the executable, its parent application folder and
per-user folders. The executable stem names the application folder within XDG data and state
roots, macOS Application Support, or Windows roaming and local app data. Logs and crash dumps
use separate `logs` and `crash-dumps` children of the application's state folder. Queries
create no directories. An unavailable path returns the empty string.
