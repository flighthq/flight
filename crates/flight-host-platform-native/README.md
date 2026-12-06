# flight-host-platform-native

Native platform identity for Flight. A native platform host lends one `HostPlatformCapability`.
It fills `PlatformInfo` from the compile-time target: the OS name and kind, the architecture in the
platform vocabulary (`x64`, `arm64`, ...), the pointer width, byte order, and the `native` runtime.
It adds what the running OS reports: on Linux, the kernel release, the kernel build, and the
`os-release` distribution id and version.

A target that Flight has no platform name for reads as `unknown`, and so does any field the OS does
not report. Each `get_info` call reads a fresh snapshot.
