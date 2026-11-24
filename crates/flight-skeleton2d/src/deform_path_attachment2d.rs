//! flight-compiler: target-native

//! Path attachment deformation (TS `deformPathAttachment2D.ts`).

use flight_path::Path;

use crate::skeleton2d_guards::Skeleton2DGuardState;
use crate::skin_attachment2d_points::skin_skeleton_2d_attachment_points;
use crate::types::*;

/// Deforms a path attachment into `out`, writing its command/winding stream and world coordinates
/// (TS `deformSkeleton2DPathAttachment`). Control points need no special case: an importer gives a
/// handle its anchor's influence set, so it arrives as an ordinary influence entry.
// flight-lint: allow(conform-params) D5: the caller-owned guard state is threaded explicitly instead of a module-global slot
// flight-lint: allow(f32) reads or writes the TS Float32Array buffer lane; scalar math is f64 and narrows once at each store
pub fn deform_skeleton_2d_path_attachment(
    out: &mut Path,
    attachment: &PathAttachment2D,
    skeleton: &Skeleton2D,
    bone_index: i32,
    deform: Option<&[f32]>,
    guards: &Skeleton2DGuardState,
) {
    let out_commands: &mut Vec<u8> = &mut out.commands;
    out_commands.clear();
    out_commands.extend_from_slice(&attachment.commands);
    out.winding = attachment.winding;
    let mut points = vec![0.0f32; attachment.point_count * 2];
    skin_skeleton_2d_attachment_points(
        &mut points,
        attachment.skin.as_ref(),
        attachment.vertices.as_deref(),
        skeleton,
        bone_index,
        deform,
        "PathAttachment2D",
        guards,
    );
    let out_data: &mut Vec<f64> = &mut out.data;
    out_data.clear();
    out_data.extend(points.iter().map(|value| *value as f64));
}

/// Returns the `PATH_ATTACHMENT_2D_KIND` value, `PathAttachment2DKind` in TypeScript.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_attachment_2d_kind() -> &'static str {
    return PATH_ATTACHMENT_2D_KIND;
}
