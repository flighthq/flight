//! flight-compiler: target-native
//! flight-compiler: nullable-options

//! Opt-in clip diagnostics (TS `clipGuards.ts`). Like the other guard tiers that take a caller's
//! `LogState`, its TypeScript twin is hand-owned; core clip modules never import it.

use std::sync::Arc;

use flight_entity::{EntityConstruction, Ref, allocate_entity};
use flight_log::LogStateRef;

use crate::clip_log::log_clip_warning;
use crate::clip_region::{
    create_clip_region_from_contours, explain_clip_region_contours, release_clip_region,
    set_clip_region_to_contours,
};
use crate::clip_region_runtime::is_clip_region_released;
use crate::clip_region_strings::get_clip_region_contours_reason_string;
use crate::types::*;

const DOUBLE_RELEASE_MESSAGE: &str = "releaseGuardedClipRegion: this region is already in the pool, so this second release was refused and the region was left as it is. Releasing it twice would let two later acquireClipRegion calls hand back the same object, aliasing their clips. Every acquireClipRegion pairs with exactly one release, and the region must not be used after release.";

/// Creates the opt-in clip diagnostics value. The clock is captured now but sampled only when a
/// guarded entry point reports a misuse.
// flight-lint: allow(f64) the injected clock returns a millisecond operation timestamp
pub fn create_clip_guards(
    log_state: &LogStateRef,
    clock: Arc<dyn Fn() -> f64 + Send + Sync>,
) -> ClipGuards {
    let mut out: ClipGuards = allocate_entity();
    initialize_clip_guards(&mut out, log_state, clock);
    return out;
}

/// Creates a region from contours like `create_clip_region_from_contours`, first warning once per
/// reason through `guards` when a contour is invalid.
// flight-lint: allow(f64) clip contours preserve the source Path.data coordinate precision
pub fn create_guarded_clip_region_from_contours(
    guards: &ClipGuards,
    contours: &[Vec<f64>],
    winding: PathWinding,
) -> Ref<ClipRegion> {
    report_invalid_clip_region_contours(guards, "createGuardedClipRegionFromContours", contours);
    return create_clip_region_from_contours(contours, winding);
}

// flight-lint: allow(f64) the injected clock returns a millisecond operation timestamp
pub fn initialize_clip_guards(
    out: &mut ClipGuards,
    log_state: &LogStateRef,
    clock: Arc<dyn Fn() -> f64 + Send + Sync>,
) {
    out.log_state = log_state.clone();
    out.clock = clock;
}

/// Releases `clip` to the pool like `release_clip_region`, with two checks the plain release does
/// not make. A region already in the pool is reported once through `guards` and left untouched:
/// it is neither modified nor enqueued again. A first, valid release empties the region (empty
/// rectangle, no contours, version bumped) before pooling it, so a caller still holding it reads
/// empty results rather than stale geometry, and `explain_clip_region` reports it released until
/// it is acquired again. Once the pool hands the object out again, an old holder is an alias of the
/// new owner and nothing can tell them apart; there is no per-operation use-after-release warning.
pub fn release_guarded_clip_region(guards: &ClipGuards, clip: &Ref<ClipRegion>) {
    if is_clip_region_released(clip) {
        log_clip_warning(
            &guards.log_state,
            (guards.clock)(),
            "clip:double-release",
            DOUBLE_RELEASE_MESSAGE,
        );
        return;
    }
    {
        let mut region = clip.write().unwrap();
        let mutable_region: &mut EntityConstruction<ClipRegion> = &mut region;
        mutable_region.rect.x = 0.0;
        mutable_region.rect.y = 0.0;
        mutable_region.rect.width = 0.0;
        mutable_region.rect.height = 0.0;
        mutable_region.contours = None;
        mutable_region.winding = PathWinding::NonZero;
        mutable_region.version = mutable_region.version.wrapping_add(1);
    }
    release_clip_region(clip);
}

// flight-lint: allow(f64) clip contours preserve the source Path.data coordinate precision
fn report_invalid_clip_region_contours(guards: &ClipGuards, entry: &str, contours: &[Vec<f64>]) {
    let Some(explanation) = explain_clip_region_contours(contours) else {
        return;
    };
    let reason = get_clip_region_contours_reason_string(explanation.reason);
    let key = format!("clip:invalid-contour:{reason}");
    let message = format!(
        "{entry}: contour {} has {} coordinates ({}). Contours require at least three complete x/y pairs.",
        explanation.contour_index, explanation.coordinate_count, reason
    );
    log_clip_warning(&guards.log_state, (guards.clock)(), &key, &message);
}

/// Sets `out` to contours like `set_clip_region_to_contours`, first warning once per reason
/// through `guards` when a contour is invalid.
// flight-lint: allow(f64) clip contours preserve the source Path.data coordinate precision
pub fn set_guarded_clip_region_to_contours(
    guards: &ClipGuards,
    out: &Ref<ClipRegion>,
    contours: &[Vec<f64>],
    winding: PathWinding,
) {
    report_invalid_clip_region_contours(guards, "setGuardedClipRegionToContours", contours);
    set_clip_region_to_contours(out, contours, winding);
}
