//! flight-compiler: target-native

//! A skipped screen frame measured on a real adapter. When the surface cannot hand out a frame the
//! screen target draws into scratch storage instead; that storage must accept every use the
//! configured surface frame would have, so a copy out of the bound frame validates whether or not
//! the frame was skipped. The noop device the render-wgpu tests use validates nothing, so the proof
//! lives here beside the headless host's adapter rig.

use std::sync::Arc;

use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 8;

// Copies the bound view's texture into a buffer inside a validation scope; `None` when it validated.
fn copy_out_of_bound_frame(native: &WgpuNativeDevice, view: &wgpu::TextureView) -> Option<String> {
    let scope = native
        .device
        .push_error_scope(wgpu::ErrorFilter::Validation);
    let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256 * u64::from(SIZE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        view.texture().as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    native.queue.submit([encoder.finish()]);
    return pollster::block_on(scope.pop()).map(|error| error.to_string());
}

fn create_screen(host: &HeadlessHost) -> WgpuScreenRenderTarget {
    let surface = create_headless_host_surface(host, SIZE, SIZE);
    return create_wgpu_screen_render_target(
        get_headless_host_wgpu_capability(host).unwrap(),
        get_headless_host_wgpu_device(host).unwrap(),
        &surface,
        Some(&WgpuScreenRenderTargetOptions {
            alpha_mode: None,
            color_space: None,
            format: Some(wgpu::TextureFormat::Rgba8Unorm),
        }),
    );
}

fn force_skipped_frame(screen: &WgpuScreenRenderTarget) {
    screen
        .context
        .handle
        .downcast_ref::<Arc<dyn WgpuCanvasContext>>()
        .expect("a canvas context")
        .unconfigure();
}

mod bind_wgpu_screen_render_target {
    use super::*;

    // An unconfigured surface has no frame, so the bind falls back to scratch storage. A copy out of
    // that fallback validates as a copy out of the surface frame does, and the following frame
    // reconfigures and binds the real surface frame again.
    #[test]
    fn lets_a_skipped_frame_be_copied_like_the_surface_frame() {
        let test = "lets_a_skipped_frame_be_copied_like_the_surface_frame";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        let mut screen = create_screen(&host);

        let surface_view = bind_wgpu_screen_render_target(&mut state, &mut screen);
        assert_eq!(copy_out_of_bound_frame(&native, &surface_view), None);
        end_wgpu_screen_render_target_frame(&mut screen);

        force_skipped_frame(&screen);
        let skipped_view = bind_wgpu_screen_render_target(&mut state, &mut screen);
        assert_ne!(
            skipped_view.texture(),
            surface_view.texture(),
            "the bind fell back to scratch storage"
        );
        let error = copy_out_of_bound_frame(&native, &skipped_view);
        assert_eq!(error, None, "the skipped frame refused a copy");
        end_wgpu_screen_render_target_frame(&mut screen);

        let next_view = bind_wgpu_screen_render_target(&mut state, &mut screen);
        assert_ne!(
            next_view.texture(),
            skipped_view.texture(),
            "the next frame binds the reconfigured surface frame again"
        );
        assert_eq!(copy_out_of_bound_frame(&native, &next_view), None);
        end_wgpu_screen_render_target_frame(&mut screen);
    }
}
