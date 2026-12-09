use std::sync::{Arc, Mutex};

use flight_geometry::{create_rectangle, create_vector2};
use flight_materials::contract::ShaderAttribute;
use flight_node::{NodeRef, get_node_local_bounds_rectangle};
use flight_signals::connect_signal;
use flight_trianglebatch::contract::*;

use crate::support::lock_guard_slot;

// Two triangles making a 10x10 square at the origin, plus a third over (20..30, 0..10).
fn square_batch() -> flight_entity::Ref<TriangleBatch> {
    let batch = create_triangle_batch();
    {
        let mut b = batch.write().unwrap();
        resize_triangle_batch(&mut b, 7, 9);
        set_triangle_batch_position_range(
            &mut b,
            0,
            &[
                0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0, 20.0, 0.0, 30.0, 0.0, 20.0, 10.0,
            ],
        );
        set_triangle_batch_index_range(&mut b, 0, &[0, 1, 2, 0, 2, 3, 4, 5, 6]);
    }
    return batch;
}

fn bounds(batch: &TriangleBatch) -> (f64, f64, f64, f64) {
    let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
    compute_triangle_batch_local_bounds_rectangle(&mut out, batch);
    return (out.x, out.y, out.width, out.height);
}

mod clear_triangle_batch {
    use super::*;

    #[test]
    fn empties_keeps_capacity_bumps_the_version_and_fires_on_cleared() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        let fired = Arc::new(Mutex::new(0));
        let counter = fired.clone();
        let signals = enable_triangle_batch_signals(&mut b);
        connect_signal(
            &signals.read().unwrap().on_cleared,
            Arc::new(move |_| *counter.lock().unwrap() += 1),
            None,
        );
        let version = b.data.version;
        clear_triangle_batch(&mut b);
        assert_eq!((b.data.vertex_count, b.data.index_count), (0, 0));
        assert!(get_triangle_batch_vertex_capacity(&b) >= 7);
        assert!(b.data.version > version);
        assert_eq!(*fired.lock().unwrap(), 1);
    }
}

mod clear_triangle_batch_colors {
    use super::*;

    #[test]
    fn drops_per_vertex_colors() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        set_triangle_batch_color_range(&mut b, 0, &[0xff0000ff]);
        clear_triangle_batch_colors(&mut b);
        assert!(b.data.colors.is_none());
    }
}

mod clone_triangle_batch {
    use super::*;

    #[test]
    fn deep_copies_the_attribute_streams() {
        let batch = square_batch();
        batch.write().unwrap().data.attributes = Some(vec![(
            "wave".to_string(),
            ShaderAttribute {
                components: 1,
                values: vec![0.5, 0.25],
            },
        )]);
        let clone = clone_triangle_batch(&batch.read().unwrap());
        let c = clone.read().unwrap();
        assert_eq!(c.data.attributes, batch.read().unwrap().data.attributes);
    }

    #[test]
    fn copies_the_arrays_and_settings() {
        let batch = square_batch();
        batch.write().unwrap().data.culling = TriangleBatchCulling::Negative;
        let clone = clone_triangle_batch(&batch.read().unwrap());
        let c = clone.read().unwrap();
        assert_eq!(c.data.positions, batch.read().unwrap().data.positions);
        assert_eq!((c.data.vertex_count, c.data.index_count), (7, 9));
        assert_eq!(c.data.culling, TriangleBatchCulling::Negative);
    }
}

mod compute_triangle_batch_local_bounds_rectangle {
    use super::*;

    #[test]
    fn bounds_whole_in_range_triangles_only() {
        let _slot = lock_guard_slot();
        let batch = square_batch();
        assert_eq!(bounds(&batch.read().unwrap()), (0.0, 0.0, 30.0, 10.0));
        let mut b = batch.write().unwrap();
        resize_triangle_batch(&mut b, 7, 14);
        set_triangle_batch_index_range(&mut b, 9, &[0, 1, 99, 4, 5]);
        assert_eq!(bounds(&b), (0.0, 0.0, 30.0, 10.0));
        assert_eq!(
            bounds(&create_triangle_batch().read().unwrap()),
            (0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn feeds_node_local_bounds_and_recomputes_when_the_version_moves() {
        let batch = square_batch();
        let node: NodeRef = batch.clone();
        assert_eq!(get_node_local_bounds_rectangle(&node).width, 30.0);
        set_triangle_batch_position_range(&mut batch.write().unwrap(), 5, &[50.0, 0.0]);
        assert_eq!(get_node_local_bounds_rectangle(&node).width, 50.0);
        batch.write().unwrap().data.positions[10] = 70.0;
        assert_eq!(get_node_local_bounds_rectangle(&node).width, 50.0);
        invalidate_triangle_batch(&mut batch.write().unwrap());
        assert_eq!(get_node_local_bounds_rectangle(&node).width, 70.0);
    }
}

mod create_triangle_batch {
    use super::*;

    #[test]
    fn creates_an_empty_node() {
        let batch = create_triangle_batch();
        let b = batch.read().unwrap();
        assert_eq!(
            (b.data.vertex_count, b.data.index_count, b.data.version),
            (0, 0, 0)
        );
        assert!(b.data.colors.is_none() && b.data.texture.is_none());
        assert_eq!(b.data.culling, TriangleBatchCulling::None);
    }
}

mod create_triangle_batch_data {
    use super::*;

    #[test]
    fn creates_empty_data() {
        assert!(create_triangle_batch_data().positions.is_empty());
    }
}

mod create_triangle_batch_runtime {
    use super::*;

    #[test]
    fn installs_the_vertex_bounds_callback() {
        // The runtime is consumed by node creation; a batch built through it measures its vertices.
        let _runtime = create_triangle_batch_runtime();
        let batch = square_batch();
        let node: NodeRef = batch;
        assert_eq!(get_node_local_bounds_rectangle(&node).width, 30.0);
    }
}

mod create_triangle_batch_signals {
    use super::*;

    #[test]
    fn creates_the_group() {
        let signals = create_triangle_batch_signals();
        let _ = &signals.read().unwrap().on_invalidated;
    }
}

mod enable_triangle_batch_signals {
    use super::*;

    #[test]
    fn creates_once_and_reports_each_version() {
        let batch = create_triangle_batch();
        let mut b = batch.write().unwrap();
        assert!(get_triangle_batch_signals(&b).is_none());
        let signals = enable_triangle_batch_signals(&mut b);
        assert!(Arc::ptr_eq(
            &signals,
            &enable_triangle_batch_signals(&mut b)
        ));
        let versions = Arc::new(Mutex::new(Vec::new()));
        let record = versions.clone();
        connect_signal(
            &signals.read().unwrap().on_invalidated,
            Arc::new(move |version: &u32| record.lock().unwrap().push(*version)),
            None,
        );
        resize_triangle_batch(&mut b, 3, 3);
        invalidate_triangle_batch(&mut b);
        assert_eq!(*versions.lock().unwrap(), vec![1, 2]);
    }
}

mod explain_triangle_batch {
    use super::*;

    #[test]
    fn counts_drawn_triangles_out_of_range_indices_and_a_partial_triangle() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        assert_eq!(
            explain_triangle_batch(&b).status,
            TriangleBatchStatus::Complete
        );
        assert_eq!(explain_triangle_batch(&b).triangle_count, 3);
        resize_triangle_batch(&mut b, 7, 11);
        set_triangle_batch_index_range(&mut b, 9, &[1, 2]);
        assert_eq!(
            explain_triangle_batch(&b).status,
            TriangleBatchStatus::PartialTriangle
        );
        set_triangle_batch_index_range(&mut b, 0, &[7, 8]);
        assert_eq!(
            explain_triangle_batch(&b),
            TriangleBatchExplanation {
                out_of_range_index_count: 2,
                partial_triangle_index_count: 2,
                status: TriangleBatchStatus::OutOfRangeIndices,
                triangle_count: 2,
            }
        );
    }
}

mod get_triangle_batch_index_capacity {
    use super::*;

    #[test]
    fn reports_reserved_index_room() {
        let batch = create_triangle_batch();
        reserve_triangle_batch(&mut batch.write().unwrap(), 4, 12);
        assert_eq!(
            get_triangle_batch_index_capacity(&batch.read().unwrap()),
            12
        );
    }
}

mod get_triangle_batch_runtime {
    use super::*;

    #[test]
    fn starts_without_cached_bounds() {
        let runtime = get_triangle_batch_runtime(&create_triangle_batch().read().unwrap());
        assert_eq!(runtime.read().unwrap().local_bounds_version, None);
    }
}

mod get_triangle_batch_signals {
    use super::*;

    #[test]
    fn is_none_until_enabled() {
        assert!(get_triangle_batch_signals(&create_triangle_batch().read().unwrap()).is_none());
    }
}

mod get_triangle_batch_vertex_capacity {
    use super::*;

    #[test]
    fn reports_reserved_vertex_room() {
        let batch = create_triangle_batch();
        reserve_triangle_batch(&mut batch.write().unwrap(), 5, 0);
        assert_eq!(
            get_triangle_batch_vertex_capacity(&batch.read().unwrap()),
            5
        );
    }
}

mod hit_test_triangle_batch_point {
    use super::*;

    #[test]
    fn delegates_to_the_xy_form() {
        assert_eq!(
            hit_test_triangle_batch_point(
                &square_batch().read().unwrap(),
                &create_vector2(25.0, 2.0)
            ),
            2
        );
    }
}

mod hit_test_triangle_batch_point_xy {
    use super::*;

    #[test]
    fn returns_the_topmost_triangle_edges_included() {
        let batch = square_batch();
        let b = batch.read().unwrap();
        assert_eq!(hit_test_triangle_batch_point_xy(&b, 8.0, 2.0), 0);
        assert_eq!(hit_test_triangle_batch_point_xy(&b, 2.0, 8.0), 1);
        assert_eq!(hit_test_triangle_batch_point_xy(&b, 5.0, 5.0), 1);
        assert_eq!(hit_test_triangle_batch_point_xy(&b, 28.0, 8.0), -1);
        assert_eq!(hit_test_triangle_batch_point_xy(&b, 15.0, 5.0), -1);
    }

    #[test]
    fn never_hits_culled_zero_area_or_out_of_range_triangles() {
        let batch = square_batch();
        batch.write().unwrap().data.culling = TriangleBatchCulling::Positive;
        assert_eq!(
            hit_test_triangle_batch_point_xy(&batch.read().unwrap(), 8.0, 2.0),
            -1
        );
        batch.write().unwrap().data.culling = TriangleBatchCulling::Negative;
        assert_eq!(
            hit_test_triangle_batch_point_xy(&batch.read().unwrap(), 8.0, 2.0),
            0
        );
        let flat = create_triangle_batch();
        let mut f = flat.write().unwrap();
        resize_triangle_batch(&mut f, 3, 6);
        set_triangle_batch_position_range(&mut f, 0, &[0.0, 0.0, 5.0, 5.0, 10.0, 10.0]);
        set_triangle_batch_index_range(&mut f, 0, &[0, 1, 2, 0, 1, 9]);
        assert_eq!(hit_test_triangle_batch_point_xy(&f, 5.0, 5.0), -1);
    }
}

mod initialize_triangle_batch {
    use super::*;

    #[test]
    fn resets_data_runtime_and_signals() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        enable_triangle_batch_signals(&mut b);
        initialize_triangle_batch(&mut b);
        assert_eq!(b.data.vertex_count, 0);
        assert!(get_triangle_batch_signals(&b).is_none());
    }
}

mod initialize_triangle_batch_data {
    use super::*;

    #[test]
    fn writes_the_empty_layout() {
        let mut data = create_triangle_batch_data();
        data.vertex_count = 9;
        initialize_triangle_batch_data(&mut data);
        assert_eq!(data.vertex_count, 0);
    }
}

mod initialize_triangle_batch_signals {
    use super::*;

    #[test]
    fn writes_fresh_signals() {
        let signals = create_triangle_batch_signals();
        initialize_triangle_batch_signals(&mut signals.write().unwrap());
    }
}

mod invalidate_triangle_batch {
    use super::*;

    #[test]
    fn bumps_the_version_wrapping_at_32_bits() {
        let batch = create_triangle_batch();
        let mut b = batch.write().unwrap();
        b.data.version = u32::MAX;
        invalidate_triangle_batch(&mut b);
        assert_eq!(b.data.version, 0);
    }
}

mod reserve_triangle_batch {
    use super::*;

    #[test]
    fn grows_without_changing_counts_contents_or_version() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        let version = b.data.version;
        reserve_triangle_batch(&mut b, 100, 300);
        assert_eq!(get_triangle_batch_vertex_capacity(&b), 100);
        assert_eq!(get_triangle_batch_index_capacity(&b), 300);
        assert_eq!(b.data.positions[2], 10.0);
        assert_eq!((b.data.vertex_count, b.data.version), (7, version));
    }
}

mod resize_triangle_batch {
    use super::*;

    #[test]
    fn doubles_capacity_and_grows_colors_white() {
        let batch = create_triangle_batch();
        let mut b = batch.write().unwrap();
        resize_triangle_batch(&mut b, 4, 6);
        resize_triangle_batch(&mut b, 5, 9);
        assert_eq!(get_triangle_batch_vertex_capacity(&b), 8);
        assert_eq!(get_triangle_batch_index_capacity(&b), 12);
        set_triangle_batch_color_range(&mut b, 0, &[0xff0000ff]);
        resize_triangle_batch(&mut b, 20, 9);
        let colors = b.data.colors.as_ref().unwrap();
        assert_eq!((colors[0], colors[19]), (0xff0000ff, 0xffffffff));
    }
}

mod set_triangle_batch_color_range {
    use super::*;

    #[test]
    fn turns_colors_on_and_refuses_a_range_past_vertex_count() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        set_triangle_batch_color_range(&mut b, 2, &[0x00ff00ff]);
        let colors = b.data.colors.clone().unwrap();
        assert_eq!((colors[1], colors[2]), (0xffffffff, 0x00ff00ff));
        let version = b.data.version;
        set_triangle_batch_color_range(&mut b, 6, &[1, 2]);
        assert_eq!(b.data.version, version);
    }
}

mod set_triangle_batch_guard {
    use super::*;

    #[test]
    fn installs_and_clears_the_hook() {
        let _slot = lock_guard_slot();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        set_triangle_batch_guard(Some(Arc::new(move |_, explanation| {
            record.lock().unwrap().push(explanation.status);
        })));
        let batch = create_triangle_batch();
        resize_triangle_batch(&mut batch.write().unwrap(), 0, 1);
        bounds(&batch.read().unwrap());
        set_triangle_batch_guard(None);
        bounds(&batch.read().unwrap());
        assert_eq!(
            *seen.lock().unwrap(),
            vec![TriangleBatchStatus::PartialTriangle]
        );
    }
}

mod set_triangle_batch_index_range {
    use super::*;

    #[test]
    fn writes_inside_index_count_only() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        set_triangle_batch_index_range(&mut b, 6, &[6, 5, 4]);
        assert_eq!(&b.data.indices[6..9], &[6, 5, 4]);
        set_triangle_batch_index_range(&mut b, 8, &[0, 0]);
        assert_eq!(b.data.indices[8], 4);
    }
}

mod set_triangle_batch_position_range {
    use super::*;

    #[test]
    fn writes_pairs_inside_vertex_count_and_refuses_uneven_pairs() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        set_triangle_batch_position_range(&mut b, 6, &[1.0, 2.0]);
        set_triangle_batch_position_range(&mut b, 6, &[3.0, 4.0, 5.0, 6.0]);
        set_triangle_batch_position_range(&mut b, 0, &[9.0]);
        assert_eq!(
            (
                b.data.positions[0],
                b.data.positions[12],
                b.data.positions[13]
            ),
            (0.0, 1.0, 2.0)
        );
    }
}

mod set_triangle_batch_uv_range {
    use super::*;

    #[test]
    fn writes_uvw_triples_and_refuses_pairs() {
        let batch = square_batch();
        let mut b = batch.write().unwrap();
        let version = b.data.version;
        set_triangle_batch_uv_range(&mut b, 1, &[1.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!(&b.data.uvs[3..9], &[1.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        set_triangle_batch_uv_range(&mut b, 0, &[0.5, 0.5]);
        assert_eq!(b.data.version, version + 1);
    }
}
