# Flight for Go

This module was generated for the header and platform used by the C layout probe.
Use Go 1.23 or later, cgo, a C compiler and the corresponding Flight library.
Import the module for typed calls or its raw subpackage for C-level access.

The raw package uses ordinary cgo linking with `-lflight_ffi`. On Linux, for example,
set `CGO_LDFLAGS="-L$libdir -Wl,-rpath,$libdir"` with the absolute library directory.
The system linker normally selects the shared library when both forms exist.
There is no explicit loader or background event thread.

By default only the unguarded API is available. Pass C guard names as Go build tags,
for example `go build -tags FLIGHT_HOST_HEADLESS ./...`. Select all the tags required
by your library, including dependencies such as FLIGHT_NATIVE_LOOP for SDL or winit.
The comma-separated list in guards.txt enables the full generated surface.
Regenerate into an empty directory when changing the underlying library or architecture.

## Thread and object lifetimes

Call `runtime.LockOSThread()` in main before creating an event loop, window or graphics
context. Keep window operations, event pumping, rendering, presentation and teardown on
that same OS thread, using the process main thread where required by the native host.
Unlock only after closing the resources. Flight never locks a goroutine for you.
Callbacks run on the invoking thread. Arrange your own synchronization and marshal
thread-affine work back to the owner. Do not panic through a C callback.

Use `defer h.Close()` on owned results. Copies share the release, borrowed handles
depend on their owner, and a zero handle represents NULL. Check `h.IsNil()` and
the C sentinel for each operation. Passing a consumed handle transfers its ownership.
Serialize use and release. Do not mix Close with manual release through raw.
Owned UTF-8 results are copied and released immediately. Strings passed in are
NUL-terminated. Use raw for NULL input strings or to distinguish NULL from empty text.

Slice storage is lent for the call. Keep parallel slices the same length. A returned
borrowed slice aliases native memory and must be copied before invalidating its owner.
For a pointer without a length in the C contract, supply the required storage yourself.
Only use native pointers for untyped contexts or data that C retains.

Retained listeners take a Go function and an optional release notification. Their
context contains a runtime/cgo.Handle number in C memory. Flight's release callback
deletes that handle. Borrowed callbacks end with the call and completions end when
invoked. A nil completion diagnostic means success. Close owned completion results.

An accessor pair ending in `Optional` uses a Go pointer. A nil value clears the
field and a nil result indicates absence. This distinguishes a present empty slice
from an absent slice. `NativeArray` preserves an address and element count for
contiguous opaque records whose size the C API does not publish.
