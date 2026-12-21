//! flight-compiler: rust-only
//! Exercises native device payloads and downcasts.

use std::sync::Arc;

use flight_host::WgpuDevice;
use flight_render_wgpu::{get_wgpu_device_downlevel_flags, get_wgpu_device_limits};

use crate::support::{create_test_native_device, test_provider};

#[test]
fn reports_granted_limits_and_distinguishes_missing_flags_from_disabled_flags() {
    let mut native = create_test_native_device();
    let granted = native.device.limits();
    let device = WgpuDevice {
        provider: test_provider(),
        handle: Arc::new(native.clone()),
    };
    let limits = get_wgpu_device_limits(&device).unwrap();
    assert_eq!(limits.max_buffer_size, granted.max_buffer_size);
    assert_eq!(
        limits.max_texture_dimension_2d,
        granted.max_texture_dimension_2d
    );
    assert_eq!(
        limits.min_storage_buffer_offset_alignment,
        granted.min_storage_buffer_offset_alignment
    );
    assert!(get_wgpu_device_downlevel_flags(&device).is_none());

    native.downlevel = Some(wgpu::DownlevelCapabilities {
        flags: wgpu::DownlevelFlags::BASE_VERTEX | wgpu::DownlevelFlags::INDEPENDENT_BLEND,
        shader_model: wgpu::ShaderModel::Sm4,
        ..Default::default()
    });
    let partial = WgpuDevice {
        handle: Arc::new(native),
        ..device
    };
    let flags = get_wgpu_device_downlevel_flags(&partial).unwrap();
    assert_eq!(flags.shader_model, 4);
    assert!(flags.base_vertex && flags.independent_blend);
    assert!(!flags.webgpu_compliant && !flags.compute_shaders && !flags.indirect_execution);
}

#[test]
fn a_foreign_device_payload_is_not_an_adapter_with_default_capabilities() {
    let foreign = WgpuDevice {
        provider: test_provider(),
        handle: Arc::new(()),
    };
    assert!(get_wgpu_device_limits(&foreign).is_none());
    assert!(get_wgpu_device_downlevel_flags(&foreign).is_none());
}
