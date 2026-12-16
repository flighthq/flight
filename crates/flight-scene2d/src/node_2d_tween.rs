//! flight-compiler: rust-only

use flight_tween::{TweenProp, tween_with, tween_with_f32};

use crate::types::Node2D;

/// Resolves a scalar TypeScript Node2D property for applying, creating or stopping a tween.
/// The accessor marks appearance (alpha) or local transform (all other keys) dirty.
/// Unknown keys return None so a caller can validate a whole list before applying it.
// flight-lint: allow(conform-extra) Rust typed accessor for TypeScript numeric property keys
// flight-lint: allow(f64) TweenProp stores the numeric endpoint as a JS number
pub fn node_2d_tween_property(key: &str, value: f64) -> Option<TweenProp<dyn Node2D>> {
    macro_rules! transform {
        ($field:ident, $key:literal) => {
            tween_with::<dyn Node2D>(
                |node| {
                    let runtime = node.node_runtime_mut();
                    runtime.local_transform_id = runtime.local_transform_id.wrapping_add(1);
                    &mut node.node2d_fields_mut().$field
                },
                $key,
                value,
            )
        };
    }
    Some(match key {
        "alpha" => tween_with_f32::<dyn Node2D>(
            |node| {
                let runtime = node.node_runtime_mut();
                runtime.appearance_id = runtime.appearance_id.wrapping_add(1);
                &mut node.node2d_fields_mut().alpha
            },
            "alpha",
            value,
        ),
        "pivotX" => transform!(pivot_x, "pivotX"),
        "pivotY" => transform!(pivot_y, "pivotY"),
        "rotation" => transform!(rotation, "rotation"),
        "scaleX" => transform!(scale_x, "scaleX"),
        "scaleY" => transform!(scale_y, "scaleY"),
        "skewX" => transform!(skew_x, "skewX"),
        "skewY" => transform!(skew_y, "skewY"),
        "x" => transform!(x, "x"),
        "y" => transform!(y, "y"),
        _ => return None,
    })
}
