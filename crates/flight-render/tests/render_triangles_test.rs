//! flight-compiler: target-native

use flight_render::contract::*;

fn triangles(indices: &[u32], vertex_count: usize) -> RenderTrianglesLike<'_> {
    return RenderTrianglesLike {
        colors: None,
        culling: RenderTriangleCulling::None,
        index_count: indices.len(),
        indices,
        positions: &[],
        uvs: &[],
        vertex_count,
    };
}

mod compact_render_triangle_indices {
    use super::*;

    #[test]
    fn keeps_whole_in_range_triangles_in_order_and_drops_the_rest() {
        let mut out = vec![99];
        let written = compact_render_triangle_indices(
            &mut out,
            &triangles(&[0, 1, 2, 0, 9, 2, 2, 1, 0, 1, 2], 3),
        );
        assert_eq!(written, 6);
        assert_eq!(out, vec![0, 1, 2, 2, 1, 0]);
    }
}

mod get_render_triangles_draw_index_count {
    use super::*;

    #[test]
    fn rounds_down_to_whole_triangles_or_reports_out_of_range() {
        assert_eq!(
            get_render_triangles_draw_index_count(&triangles(&[0, 1, 2, 0, 1], 3)),
            Some(3)
        );
        assert_eq!(
            get_render_triangles_draw_index_count(&triangles(&[0, 1, 3], 3)),
            None
        );
        assert_eq!(
            get_render_triangles_draw_index_count(&triangles(&[0, 1, 2, 7], 3)),
            Some(3)
        );
        let mut partial = triangles(&[0, 1, 2, 9, 9, 9], 3);
        partial.index_count = 3;
        assert_eq!(get_render_triangles_draw_index_count(&partial), Some(3));
    }
}

mod resolve_render_triangle_cull_face {
    use super::*;

    #[test]
    fn maps_local_winding_through_the_transform_orientation() {
        use RenderTriangleCullFace::{Back, Front, None};
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::None, 1.0),
            None
        );
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::Positive, 0.0),
            None
        );
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::Positive, 1.0),
            Front
        );
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::Positive, -1.0),
            Back
        );
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::Negative, 1.0),
            Back
        );
        assert_eq!(
            resolve_render_triangle_cull_face(RenderTriangleCulling::Negative, -1.0),
            Front
        );
    }
}
