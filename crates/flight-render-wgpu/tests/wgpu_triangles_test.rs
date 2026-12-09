//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_render::{RenderTriangleCulling, RenderTrianglesLike};
use flight_render_wgpu::contract::{
    WgpuCommandRecord, create_wgpu_triangles_buffers, dispose_wgpu_triangles_buffers,
    draw_wgpu_triangles, ensure_wgpu_triangles_resources,
};
use flight_render_wgpu::*;

use crate::support::*;

// Identity local space over an 800x600 target: x to clip, y flipped (negative determinant).
const MATRIX: [f32; 9] = [
    2.0 / 800.0,
    0.0,
    0.0,
    0.0,
    -2.0 / 600.0,
    0.0,
    -1.0,
    1.0,
    1.0,
];
const POSITIONS: [f32; 8] = [0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0];
const UVS: [f32; 12] = [0.0; 12];
const SQUARE: [u32; 6] = [0, 1, 2, 0, 2, 3];
const COLORS: [u32; 4] = [0xff00_00ff, 0x00ff_00ff, 0x0000_ffff, 0xffff_ffff];

fn square<'a>(indices: &'a [u32], colors: Option<&'a [u32]>) -> RenderTrianglesLike<'a> {
    return RenderTrianglesLike {
        colors,
        culling: RenderTriangleCulling::None,
        index_count: indices.len(),
        indices,
        positions: &POSITIONS,
        uvs: &UVS,
        vertex_count: 4,
    };
}

// Draws each list in one validated screen pass and returns every command the device recorded.
fn record_draws(
    lists: &[RenderTrianglesLike<'_>],
    alpha: f64,
) -> (Vec<WgpuCommandRecord>, WgpuTrianglesBuffers) {
    let mut state = create_wgpu_render_state_for_test(None);
    let native = get_wgpu_render_state_native_device(&state);
    let records = Arc::new(Mutex::new(Vec::new()));
    let sink = records.clone();
    set_wgpu_native_device_command_observer(
        &native,
        Some(Arc::new(move |record: &WgpuCommandRecord| {
            sink.lock().unwrap().push(record.clone())
        })),
    );
    let mut buffers = create_wgpu_triangles_buffers();
    let ((), error) = capture_wgpu_validation_error(&native, || {
        let pass = begin_wgpu_screen_render_pass_for_test(&mut state, None, None, false);
        for list in lists {
            draw_wgpu_triangles(
                pass.state,
                list,
                &mut buffers,
                None,
                false,
                &MATRIX,
                alpha,
                None,
                None,
            );
        }
        end_wgpu_render_pass(pass);
        submit_wgpu_frame(&mut state);
    });
    assert!(error.is_none(), "{error:?}");
    set_wgpu_native_device_command_observer(&native, None);
    let records = records.lock().unwrap().clone();
    return (records, buffers);
}

fn indexed_draw_counts(records: &[WgpuCommandRecord]) -> Vec<u32> {
    return records
        .iter()
        .filter_map(|record| match record {
            WgpuCommandRecord::DrawIndexed(draw) => Some(draw.index_count),
            _ => None,
        })
        .collect();
}

mod create_wgpu_triangles_buffers {
    use super::*;

    #[test]
    fn starts_with_no_buffers() {
        let buffers = create_wgpu_triangles_buffers();
        assert!(buffers.position_buffer.is_none());
        assert_eq!(buffers.index_capacity, 0);
    }
}

mod dispose_wgpu_triangles_buffers {
    use super::*;

    #[test]
    fn retires_every_buffer_and_empties_the_set() {
        let (_, mut buffers) = record_draws(&[square(&SQUARE, Some(&COLORS))], 1.0);
        assert!(buffers.color_buffer.is_some());
        let mut state = create_wgpu_render_state_for_test(None);
        dispose_wgpu_triangles_buffers(&mut state, &mut buffers);
        assert!(buffers.position_buffer.is_none());
        assert!(buffers.uniform_bind_group.is_none());
    }
}

mod draw_wgpu_triangles {
    use super::*;

    #[test]
    fn issues_one_validated_32_bit_indexed_draw() {
        let (records, buffers) = record_draws(&[square(&SQUARE, None)], 1.0);
        assert_eq!(indexed_draw_counts(&records), vec![6]);
        assert!(records.iter().any(|record| matches!(
            record,
            WgpuCommandRecord::SetIndexBuffer(set) if set.format == wgpu::IndexFormat::Uint32
        )));
        assert!(buffers.color_buffer.is_none());
    }

    #[test]
    fn streams_colors_only_when_the_list_carries_them() {
        let (_, buffers) = record_draws(&[square(&SQUARE, Some(&COLORS))], 1.0);
        assert!(buffers.color_buffer.is_some());
    }

    #[test]
    fn compacts_out_of_range_triangles_and_skips_empty_work() {
        let (records, _) = record_draws(
            &[
                square(&[0, 1, 9, 0, 2, 3], None),
                square(&[7, 8, 9], None),
                square(&SQUARE[..2], None),
            ],
            1.0,
        );
        assert_eq!(indexed_draw_counts(&records), vec![3]);
        let (records, _) = record_draws(&[square(&SQUARE, None)], 0.0);
        assert!(indexed_draw_counts(&records).is_empty());
    }

    #[test]
    fn bakes_cull_face_into_cached_pipelines() {
        let mut positive = square(&SQUARE, None);
        positive.culling = RenderTriangleCulling::Positive;
        let mut negative = square(&SQUARE, None);
        negative.culling = RenderTriangleCulling::Negative;
        let (records, _) = record_draws(&[positive, positive, negative], 1.0);
        let pipelines = records
            .iter()
            .filter(|record| matches!(record, WgpuCommandRecord::CreateRenderPipeline(_)))
            .count();
        assert_eq!(pipelines, 2);
        assert_eq!(indexed_draw_counts(&records), vec![6, 6, 6]);
    }
}

mod ensure_wgpu_triangles_resources {
    use super::*;

    #[test]
    fn creates_the_device_resources_once() {
        let state = create_wgpu_render_state_for_test(None);
        let first = ensure_wgpu_triangles_resources(&state);
        let second = ensure_wgpu_triangles_resources(&state);
        assert_eq!(first.module, second.module);
        assert!(first.pipelines.is_empty());
    }
}
