//! flight-compiler: target-native

//! A caller stencil test on a caller-owned target, drawn command by command through a Rust custom
//! draw and read back on a real adapter. Each command encodes as it is recorded, so the stencil
//! reference the caller sets must survive the draw's later encodes; the noop device the
//! render-wgpu tests use records the commands but draws nothing.

use flight_host_headless::*;
use flight_render::RenderTargetClear;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 4;
// vs_left covers the left half, vs_full the whole target; fs is green.
const STENCIL_WGSL: &str = r#"
fn corner(i: u32, left: f32, right: f32) -> vec4f {
    let x = select(left, right, i == 1u || i == 2u || i == 4u);
    let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);
    return vec4f(x, y, 0.5, 1.0);
}
@vertex fn vs_left(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return corner(i, -1.0, 0.0);
}
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return corner(i, -1.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(0.0, 1.0, 0.0, 1.0); }
"#;

fn read_back_first_row(native: &WgpuNativeDevice, texture: &wgpu::Texture) -> Vec<u8> {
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
        texture.as_image_copy(),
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
    buffer.slice(..).map_async(wgpu::MapMode::Read, |result| {
        result.expect("the read-back buffer maps");
    });
    native
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the device settles");
    let bytes = buffer
        .slice(..)
        .get_mapped_range()
        .expect("the mapped range")
        .to_vec();
    return bytes[..(4 * SIZE) as usize].to_vec();
}

mod begin_wgpu_custom_render_target_draw {
    use super::*;

    #[test]
    fn keeps_the_caller_stencil_reference_across_the_draw_s_encodes() {
        let Some(host) = create_test_headless_host(
            "keeps_the_caller_stencil_reference_across_the_draw_s_encodes",
        ) else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let color = create_wgpu_attachment_texture(&state, SIZE, SIZE, rgba, 1).unwrap();
        let stencil = create_wgpu_attachment_texture(&state, SIZE, SIZE, depth, 1).unwrap();
        let target = create_wgpu_custom_render_target(&state, &color, &stencil, None).unwrap();
        let module = create_wgpu_shader_module(&state, STENCIL_WGSL).unwrap();
        let keep = wgpu::StencilOperation::Keep;
        let both = WgpuCustomStencilFace::Both;
        // The left half writes reference 1 into the stencil and no color.
        let mut mark = create_wgpu_render_pipeline_descriptor(&module, "vs_left", "fs");
        let always = wgpu::CompareFunction::Always;
        let replace = wgpu::StencilOperation::Replace;
        assert!(set_wgpu_render_pipeline_stencil_face(
            &mut mark, both, always, keep, keep, replace
        ));
        assert!(set_wgpu_render_pipeline_color_write_mask(&mut mark, 0));
        // The full quad draws green only where the stencil equals the reference.
        let mut fill = create_wgpu_render_pipeline_descriptor(&module, "vs_full", "fs");
        let equal = wgpu::CompareFunction::Equal;
        assert!(set_wgpu_render_pipeline_stencil_face(
            &mut fill, both, equal, keep, keep, keep
        ));
        let clear = RenderTargetClear {
            color: Some([0.0, 0.0, 0.0, 1.0]),
            colors: None,
            depth: Some(1.0),
            stencil: Some(0),
        };
        let mut draw =
            begin_wgpu_custom_render_target_draw(&mut state, &target, Some(&clear)).unwrap();
        let mark = create_wgpu_custom_draw_render_pipeline(&mut draw, &mark).unwrap();
        let fill = create_wgpu_custom_draw_render_pipeline(&mut draw, &fill).unwrap();
        assert!(set_wgpu_custom_draw_stencil_reference(&mut draw, 1));
        assert!(set_wgpu_custom_draw_pipeline(&mut draw, &mark));
        assert!(draw_wgpu_custom(&mut draw, 6, 1, 0, 0));
        assert!(set_wgpu_custom_draw_pipeline(&mut draw, &fill));
        assert!(draw_wgpu_custom(&mut draw, 6, 1, 0, 0));
        assert!(end_wgpu_custom_render_target_draw(draw));
        let row = read_back_first_row(&native, &color);
        assert_eq!(
            &row[0..4],
            &[0, 255, 0, 255],
            "the marked left half is green"
        );
        assert_eq!(
            &row[12..16],
            &[0, 0, 0, 255],
            "the unmarked right half keeps the clear"
        );
    }
}
