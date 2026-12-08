//! flight-compiler: target-native

use std::sync::Arc;

use flight_geometry::{create_vector2, inverse_matrix_transform_point_xy};
use flight_node::{NodeRef, get_node_world_matrix};
use flight_path::contains_path_point;
use flight_shape::contract::{MORPH_SHAPE_KIND, SCALE9_SHAPE_KIND, SHAPE_KIND};
use flight_shape::{
    MorphShape, Scale9Shape, Shape, expand_shape_draw_triangles_commands, get_shape_fill_regions,
};

use crate::hit_tests::{HitTestContext, register_hit_test_precise};

// Returns 0 when the point is inside any fill region of the expanded stream, -1 otherwise.
// flight-lint: allow(f64) D1: path containment API uses f64 coordinates
fn hit_test_shape_draw_triangles_fill(source: &NodeRef, x: f64, y: f64) -> i32 {
    let node = source.read().unwrap();
    let commands = if let Some(shape) = node.as_any().downcast_ref::<Shape>() {
        shape.data.commands.clone()
    } else if let Some(morph) = node.as_any().downcast_ref::<MorphShape>() {
        morph.data.commands.clone()
    } else if let Some(s9) = node.as_any().downcast_ref::<Scale9Shape>() {
        s9.data.commands.clone()
    } else {
        return -1;
    };
    drop(node);

    let mut expanded = Vec::new();
    expand_shape_draw_triangles_commands(&mut expanded, &commands);
    let Some(regions) = get_shape_fill_regions(&expanded) else {
        return -1;
    };
    let matrix = get_node_world_matrix(source);
    let mut local_point = create_vector2(0.0, 0.0);
    inverse_matrix_transform_point_xy(&mut local_point, &matrix, x, y);
    for region in &regions {
        let path = region.path.read().unwrap();
        if contains_path_point(&path, local_point.x, local_point.y, None) {
            return 0;
        }
    }
    return -1;
}

/// Opt-in exact hit provider for shapes that carry condensed triangles (TS
/// `registerShapeDrawTrianglesHitTest`): the precise queries then hit a Shape, MorphShape or
/// Scale9Shape where the point falls inside a surviving triangle's fill as well as inside its other
/// filled geometry. It replaces `register_shape_hit_test` for those kinds, which treats a shape
/// carrying triangles as having no solid fill. Culled and degenerate triangles never hit, and like
/// every texture fill, a textured triangle is not hit-tested.
// flight-lint: allow(conform-params) D5: caller-owned hit test context
pub fn register_shape_draw_triangles_hit_test(ctx: &mut HitTestContext) {
    for kind in [SHAPE_KIND, MORPH_SHAPE_KIND, SCALE9_SHAPE_KIND] {
        register_hit_test_precise(
            ctx,
            kind.to_string(),
            Arc::new(hit_test_shape_draw_triangles_fill),
        );
    }
}
