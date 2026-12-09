//! flight-compiler: target-native

use std::sync::Arc;

use flight_geometry::{create_vector2, inverse_matrix_transform_point_xy};
use flight_node::{NodeRef, get_node_world_matrix};
use flight_trianglebatch::{TRIANGLE_BATCH_KIND, TriangleBatch, hit_test_triangle_batch_point_xy};

use crate::hit_tests::{HitTestContext, register_hit_test_precise};

/// Opt-in exact hit provider for triangle batches (TS `registerTriangleBatchHitTest`): the point
/// resolves to the triangle under it, so a graph hit's `sub_index` is the triangle index. It agrees
/// with the renderers: the last triangle drawn wins, edges count as inside, and culled, zero-area
/// and out-of-range triangles never hit.
// flight-lint: allow(conform-params) D5: caller-owned hit test context
pub fn register_triangle_batch_hit_test(ctx: &mut HitTestContext) {
    register_hit_test_precise(
        ctx,
        TRIANGLE_BATCH_KIND.to_string(),
        Arc::new(resolve_triangle_batch_triangle_index),
    );
}

// flight-lint: allow(f64) hit points are f64 scene coordinates (Task Q)
fn resolve_triangle_batch_triangle_index(source: &NodeRef, x: f64, y: f64) -> i32 {
    let matrix = get_node_world_matrix(source);
    let mut local_point = create_vector2(0.0, 0.0);
    inverse_matrix_transform_point_xy(&mut local_point, &matrix, x, y);
    let node = source.read().unwrap();
    let Some(batch) = node.as_any().downcast_ref::<TriangleBatch>() else {
        return -1;
    };
    return hit_test_triangle_batch_point_xy(batch, local_point.x, local_point.y);
}
