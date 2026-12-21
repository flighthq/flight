//! flight-compiler: target-native

//! Backend-neutral helpers every indexed-triangle draw shares: which indices draw, and which face
//! culls.

use crate::{RenderTriangleCullFace, RenderTriangleCulling, RenderTrianglesLike};

// flight-lint: allow(conform-array) D9 vertex indices are the TS Uint32Array lane; Rust grows a Vec in place of a caller-sized array
/// Writes the indices of every drawable triangle (whole, all three indices below `vertex_count`)
/// into `out` in draw order and returns how many it wrote (TS `compactRenderTriangleIndices`).
/// `out` is cleared first. Backends call it only when `get_render_triangles_draw_index_count`
/// reports that the index stream cannot be drawn as-is.
pub fn compact_render_triangle_indices(
    out: &mut Vec<u32>,
    triangles: &RenderTrianglesLike<'_>,
) -> usize {
    out.clear();
    let vertex_count = triangles.vertex_count;
    let end = get_whole_triangle_index_end(triangles);
    for triangle in triangles.indices[..end].chunks_exact(3) {
        if triangle
            .iter()
            .all(|&index| (index as usize) < vertex_count)
        {
            out.extend_from_slice(triangle);
        }
    }
    return out.len();
}

/// How many leading indices draw as-is: `index_count` rounded down to whole triangles when every
/// one of them is below `vertex_count`, or `None` when an out-of-range index means the stream must
/// be compacted first (TS `getRenderTrianglesDrawIndexCount`, which reports -1).
pub fn get_render_triangles_draw_index_count(triangles: &RenderTrianglesLike<'_>) -> Option<usize> {
    let end = get_whole_triangle_index_end(triangles);
    let vertex_count = triangles.vertex_count;
    if triangles.indices[..end]
        .iter()
        .any(|&index| (index as usize) >= vertex_count)
    {
        return None;
    }
    return Some(end);
}

fn get_whole_triangle_index_end(triangles: &RenderTrianglesLike<'_>) -> usize {
    let count = triangles.index_count.min(triangles.indices.len());
    return count - count % 3;
}

// flight-lint: allow(f64) the determinant comes from the f64 local-to-clip transform the scene computes; only its sign is read (foreman-c7b4134d)
/// The face a CCW-front rasterizer culls so `culling` discards the right local winding, given the
/// determinant of the linear part of the local-to-clip transform (TS
/// `resolveRenderTriangleCullFace`). Clip space is y-up, so a clip-space triangle's winding is its
/// local (y-down) winding times the determinant's sign; a zero determinant collapses every
/// triangle, so nothing needs culling.
pub fn resolve_render_triangle_cull_face(
    culling: RenderTriangleCulling,
    determinant: f64,
) -> RenderTriangleCullFace {
    if culling == RenderTriangleCulling::None || determinant == 0.0 {
        return RenderTriangleCullFace::None;
    }
    let positive_is_front = determinant > 0.0;
    if (culling == RenderTriangleCulling::Positive) == positive_is_front {
        return RenderTriangleCullFace::Front;
    }
    return RenderTriangleCullFace::Back;
}
