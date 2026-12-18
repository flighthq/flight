//! flight-compiler: target-native

//! A batch of custom draws whose per-draw dynamic offsets select each draw's uniform, drawn into a
//! caller-owned target and read back on a real adapter. The noop device the render-wgpu tests use
//! records the rebinding but draws nothing.

use flight_host_headless::*;
use flight_render::RenderTargetClear;
use flight_render_wgpu::*;

use crate::support::*;

const WIDTH: u32 = 16;
// Each draw reads its quad's left edge and its color from the uniform at its dynamic offset.
const BATCH_WGSL: &str = r#"
struct U { left: f32, color: vec4f }
@group(0) @binding(0) var<uniform> u: U;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let x = select(u.left, u.left + 0.5, i == 1u || i == 2u || i == 4u);
    let y = select(1.0, -1.0, i == 2u || i == 4u || i == 5u);
    return vec4f(x, y, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4f { return u.color; }
"#;

// The uniform at `slot`: the quad's left edge, padding to the vec4 alignment, then the color.
fn uniform_bytes(left: f32, color: [f32; 4]) -> Vec<u8> {
    let values = [left, 0.0, 0.0, 0.0, color[0], color[1], color[2], color[3]];
    return values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
}

mod draw_wgpu_custom_batch {
    use super::*;

    #[test]
    fn draws_each_range_with_the_uniform_its_dynamic_offset_selects() {
        let Some(host) = create_test_headless_host(
            "draws_each_range_with_the_uniform_its_dynamic_offset_selects",
        ) else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let color = create_wgpu_attachment_texture(&state, WIDTH, 4, rgba, 1).unwrap();
        let depth = wgpu::TextureFormat::Depth24PlusStencil8;
        let stencil = create_wgpu_attachment_texture(&state, WIDTH, 4, depth, 1).unwrap();
        let target = create_wgpu_custom_render_target(&state, &color, &stencil, None).unwrap();

        let uniform_usage = WGPU_CUSTOM_BUFFER_USAGE
            .iter()
            .find(|(name, _)| *name == "UNIFORM")
            .unwrap()
            .1;
        let uniform = create_wgpu_buffer(&state, 768, uniform_usage).unwrap();
        let slots = [
            (-1.0, [1.0, 0.0, 0.0, 1.0]),
            (-0.5, [0.0, 1.0, 0.0, 1.0]),
            (0.0, [0.0, 0.0, 1.0, 1.0]),
        ];
        for (slot, (left, rgba)) in slots.iter().enumerate() {
            let bytes = uniform_bytes(*left, *rgba);
            assert!(write_wgpu_buffer(
                &state,
                &uniform,
                slot as u64 * 256,
                &bytes
            ));
        }
        let mut layout_descriptor = create_wgpu_bind_group_layout_descriptor();
        let stages = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        assert!(append_wgpu_bind_group_layout_buffer(
            &mut layout_descriptor,
            0,
            stages,
            false,
            true
        ));
        let layout = create_wgpu_bind_group_layout(&state, &layout_descriptor).unwrap();
        let mut group_descriptor = create_wgpu_bind_group_descriptor(&layout);
        assert!(append_wgpu_bind_group_buffer(
            &mut group_descriptor,
            0,
            &uniform,
            0,
            32
        ));
        let group = create_wgpu_bind_group(&state, &group_descriptor).unwrap();
        let module = create_wgpu_shader_module(&state, BATCH_WGSL).unwrap();
        let mut descriptor = create_wgpu_render_pipeline_descriptor(&module, "vs", "fs");
        assert!(append_wgpu_render_pipeline_bind_group_layout(
            &mut descriptor,
            &layout
        ));

        let clear = RenderTargetClear {
            color: Some([0.0, 0.0, 0.0, 1.0]),
            colors: None,
            depth: Some(1.0),
            stencil: Some(0),
        };
        let mut draw =
            begin_wgpu_custom_render_target_draw(&mut state, &target, Some(&clear)).unwrap();
        let pipeline = create_wgpu_custom_draw_render_pipeline(&mut draw, &descriptor).unwrap();
        assert!(set_wgpu_custom_draw_pipeline(&mut draw, &pipeline));
        assert!(set_wgpu_custom_draw_bind_group(&mut draw, 0, &group, &[0]));
        let ranges = [WgpuCustomDrawRange {
            vertex_count: 6,
            instance_count: 1,
            first_vertex: 0,
            first_instance: 0,
        }; 3];
        assert_eq!(
            explain_wgpu_custom_draw_batch(&mut draw, &ranges, &[0, 256, 512]),
            -1
        );
        assert!(draw_wgpu_custom_batch(&mut draw, &ranges, &[0, 256, 512]));
        assert!(end_wgpu_custom_render_target_draw(draw));

        let mut row = vec![0u8; (WIDTH * 4) as usize];
        assert!(read_wgpu_texture(
            &state, &color, 0, 0, 0, 0, WIDTH, 1, 1, &mut row
        ));
        let pixel = |x: usize| -> [u8; 4] { return row[x * 4..x * 4 + 4].try_into().unwrap() };
        assert_eq!(
            pixel(2),
            [255, 0, 0, 255],
            "range 0 reads the uniform at offset 0"
        );
        assert_eq!(
            pixel(6),
            [0, 255, 0, 255],
            "range 1 reads the uniform at offset 256"
        );
        assert_eq!(
            pixel(10),
            [0, 0, 255, 255],
            "range 2 reads the uniform at offset 512"
        );
        assert_eq!(
            pixel(14),
            [0, 0, 0, 255],
            "no range covers the last quarter"
        );
    }
}
