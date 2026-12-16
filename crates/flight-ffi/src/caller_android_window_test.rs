use super::*;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

#[test]
fn android_descriptor_preserves_pointer_width_and_rejects_foreign_fields() {
    // No window or GPU is created. The value is round-tripped and never dereferenced.
    let descriptor = FfiCallerWgpuRawDescriptor {
        kind: FFI_NATIVE_WINDOW_ANDROID,
        display: 0,
        window: usize::MAX - 15,
        screen: 0,
        visual_id: 0,
    };
    let target = ffi_caller_wgpu_android_target(descriptor).unwrap();
    let wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(_)),
        raw_window_handle: RawWindowHandle::AndroidNdk(window),
        ..
    } = target
    else {
        panic!("expected Android display and native window");
    };
    assert_eq!(window.a_native_window.as_ptr().addr(), descriptor.window);
    for invalid in [
        FfiCallerWgpuRawDescriptor {
            window: 0,
            ..descriptor
        },
        FfiCallerWgpuRawDescriptor {
            display: 1,
            ..descriptor
        },
        FfiCallerWgpuRawDescriptor {
            screen: -1,
            ..descriptor
        },
        FfiCallerWgpuRawDescriptor {
            visual_id: 1,
            ..descriptor
        },
        FfiCallerWgpuRawDescriptor {
            kind: FFI_NATIVE_WINDOW_XLIB,
            ..descriptor
        },
    ] {
        assert!(ffi_caller_wgpu_android_target(invalid).is_err());
    }
}
