//! flight-compiler: target-native

mod clean_path;
mod contains_path_point;
mod copy_path;
mod dash_path;
mod decimate_path;
mod explain_path_morph_creation;
mod explain_stroke_path_tessellation;
mod fit_path_curves;
mod flatten_path;
mod for_each_path_segment;
mod get_path_bounds;
mod get_path_contour_lengths;
mod get_path_curvature_at_distance;
mod get_path_length;
mod get_path_nearest_point;
mod get_path_point_at_distance;
mod get_path_segment_at_parameter;
mod get_path_signed_area;
mod path;
mod path_mesh_pool;
mod path_morph;
mod path_morph_geometry;
mod path_morph_geometry_native;
mod reverse_path;
mod stroke_path;
mod stroke_path_geometry;
mod stroke_path_geometry_native;
mod tessellate_path;
mod tessellate_path_typed;
mod tessellate_stroke_path;
mod transform_path;

pub mod contract;

// Public lane: the names exported by the pinned TS `index.ts`, plus the Rust types the public
// signatures require. Contract-only seams (initialize_* and the remaining path.ts/pathMorph helpers
// that TS index.ts does not name) stay in `contract`.
pub use contract::ContourOrientation;
pub use contract::PATH_MORPH_ISSUE_CONTOUR_CLOSEDNESS_MISMATCH;
pub use contract::PATH_MORPH_ISSUE_CONTOUR_COUNT_MISMATCH;
pub use contract::PATH_MORPH_ISSUE_CONTOUR_ORIENTATION_MISMATCH;
pub use contract::PATH_MORPH_ISSUE_NONE;
pub use contract::PATH_MORPH_ISSUE_WINDING_MISMATCH;

pub use contract::{
    path_morph_issue_contour_closedness_mismatch, path_morph_issue_contour_count_mismatch,
    path_morph_issue_contour_orientation_mismatch, path_morph_issue_none,
    path_morph_issue_winding_mismatch,
};

pub use contract::Path;
pub use contract::PathCommand;
pub use contract::PathMesh;
pub use contract::PathMeshTyped;
pub use contract::PathMorph;
pub use contract::PathMorphCreationExplanation;
pub use contract::PathMorphCreationReason;
pub use contract::PathSegment;
pub use contract::PathWinding;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_INVALID_PATH;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_INVALID_STYLE;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_NONE;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_REVERSING_JOIN;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_CENTERLINE;
pub use contract::STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_OUTLINE;
pub use contract::StrokeCap;
pub use contract::StrokeJoin;
pub use contract::StrokePathTessellationExplanation;
pub use contract::StrokePathTessellationReason;
pub use contract::StrokeStyle;
pub use contract::acquire_path_mesh;
pub use contract::acquire_path_mesh_typed;
pub use contract::append_path_arc;
pub use contract::append_path_circle;
pub use contract::append_path_close;
pub use contract::append_path_cubic_curve_to;
pub use contract::append_path_ellipse;
pub use contract::append_path_elliptical_arc_to;
pub use contract::append_path_line_to;
pub use contract::append_path_move_to;
pub use contract::append_path_polygon;
pub use contract::append_path_polyline;
pub use contract::append_path_quadratic_curve_to;
pub use contract::append_path_rectangle;
pub use contract::append_path_rounded_rectangle;
pub use contract::append_path_rounded_rectangle_with_corner_radii;
pub use contract::append_path_tangent_arc_to;
pub use contract::build_path_morph;
pub use contract::build_stroke_path_geometry;
pub use contract::clean_path;
pub use contract::clone_path;
pub use contract::contains_path_point;
pub use contract::copy_path;
pub use contract::create_path;
pub use contract::create_path_morph;
pub use contract::dash_path;
pub use contract::decimate_path;
pub use contract::explain_path_morph_creation;
pub use contract::explain_stroke_path_tessellation;
pub use contract::fit_path_curves;
pub use contract::flatten_path;
pub use contract::for_each_path_segment;
pub use contract::get_cubic_bezier_curvature;
pub use contract::get_cubic_bezier_point;
pub use contract::get_cubic_bezier_tangent;
pub use contract::get_path_bounds;
pub use contract::get_path_contour_lengths;
pub use contract::get_path_contour_orientation;
pub use contract::get_path_curvature_at_distance;
pub use contract::get_path_last_point;
pub use contract::get_path_length;
pub use contract::get_path_nearest_point;
pub use contract::get_path_point_at_distance;
pub use contract::get_path_position_at_distance;
pub use contract::get_path_segment_curvature_at_parameter;
pub use contract::get_path_segment_point_at_parameter;
pub use contract::get_path_segment_tangent_at_parameter;
pub use contract::get_path_signed_area;
pub use contract::get_path_tangent_at_distance;
pub use contract::get_quadratic_bezier_curvature;
pub use contract::get_quadratic_bezier_point;
pub use contract::get_quadratic_bezier_tangent;
pub use contract::release_path_mesh;
pub use contract::release_path_mesh_typed;
pub use contract::reverse_path;
pub use contract::sample_path_morph;
pub use contract::stroke_path;
pub use contract::tessellate_path;
pub use contract::tessellate_path_into;
pub use contract::tessellate_path_typed;
pub use contract::tessellate_path_typed_into;
pub use contract::tessellate_stroke_path;
pub use contract::transform_path;
pub use contract::translate_path;

pub use contract::{
    stroke_path_tessellation_issue_invalid_path, stroke_path_tessellation_issue_invalid_style,
    stroke_path_tessellation_issue_none, stroke_path_tessellation_issue_reversing_join,
    stroke_path_tessellation_issue_self_intersecting_centerline,
    stroke_path_tessellation_issue_self_intersecting_outline,
};
