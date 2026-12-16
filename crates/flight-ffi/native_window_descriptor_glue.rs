// The v1 native-window record both directions share: a caller lends Flight its window through
// flight_create_caller_wgpu_context, and Flight lends a caller its own SDL or winit window through
// flight_get_native_window_descriptor. The caller-WGPU section carries it when built; otherwise the
// native-loop section does, so exactly one generated section defines it.

const FFI_NATIVE_WINDOW_XLIB: u32 = 1;
const FFI_NATIVE_WINDOW_XCB: u32 = 2;
const FFI_NATIVE_WINDOW_WAYLAND: u32 = 3;
#[cfg(any(target_os = "android", feature = "native-loop"))]
const FFI_NATIVE_WINDOW_ANDROID: u32 = 4;

/// A fixed-layout v1 native-window record. struct_size accepts this v1 size or a larger future
/// record; Flight reads or writes only the v1 prefix. Pointers and numeric handles are copied, never
/// retained or released. Handed to Flight, the caller keeps every referenced object live on the
/// creating thread until suspension or destruction; lent by Flight, the values are
/// borrowed from a Flight window that keeps them live until surface loss or destruction.
#[repr(C)]
pub struct FlightNativeWindowDescriptor {
    /// Byte size of this record. V1 accepts this record's size or a larger future size.
    pub struct_size: u32,
    /// One exercised platform tag: 1 Xlib, 2 XCB, 3 Wayland, or 4 Android ANativeWindow.
    pub kind: u32,
    /// Display/connection pointer bits. Required for Wayland; optional for Xlib and XCB.
    pub display: usize,
    /// Window/surface scalar. Xlib Window, XCB xcb_window_t, or Wayland wl_surface pointer bits.
    pub window: usize,
    /// Reserved in V1 and required to be zero.
    pub auxiliary: usize,
    /// X11 screen number; zero for Wayland.
    pub screen: i32,
    /// Optional Xlib/XCB visual id; zero means unspecified.
    pub visual_id: u32,
}
