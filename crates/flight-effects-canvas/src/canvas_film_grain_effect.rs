//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Film grain: draw the scene, then overlay a tiled noise pattern at `intensity` through the
//! `overlay` composite operation. The noise is drawn once into a small scratch target — cells of
//! `size` pixels, jittered by `seed` — and tiled across the frame as a repeating pattern.

use std::sync::PoisonError;

use flight_effects::{Effect, FilmGrainEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_effect_target_image};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{acquire_canvas_render_target, release_canvas_render_target};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s grain into `dest`, borrowing the noise target from `pool` (TS
/// `applyFilmGrainEffectToCanvas`).
pub fn apply_film_grain_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: &mut CanvasRenderTargetPool,
    effect: &FilmGrainEffect,
) {
    let intensity = effect.intensity.unwrap_or(0.1);
    let size = (effect.size.unwrap_or(1.0) + 0.5).floor().max(1.0);
    let seed = f64::from(effect.seed.unwrap_or(0.0));

    draw_canvas_effect_pass(dest, source, "none", None);

    // A 64-cell square keeps the patch small while large enough to hide an obvious repeat.
    let patch_size = FILM_GRAIN_CELLS as f64 * size;
    let noise = acquire_canvas_render_target(pool, patch_size, patch_size);
    {
        let noise = noise.read().unwrap_or_else(PoisonError::into_inner);
        let nctx = &*noise.context.handle;
        nctx.save();
        nctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        nctx.set_global_composite_operation("source-over");
        nctx.set_filter("none");
        nctx.clear_rect(0.0, 0.0, patch_size, patch_size);
        let mut state = seed;
        for y in 0..FILM_GRAIN_CELLS {
            for x in 0..FILM_GRAIN_CELLS {
                // A cheap deterministic hash: stable for a seed, animatable by changing it.
                state = next_canvas_film_grain_state(state);
                let value = (state / 2147483647.0 * 255.0).floor();
                nctx.set_fill_style(&format!("rgb({value},{value},{value})"));
                nctx.fill_rect(f64::from(x) * size, f64::from(y) * size, size, size);
            }
        }
        nctx.restore();

        let ctx = &*dest.context.handle;
        ctx.save();
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_filter("none");
        ctx.set_global_composite_operation("overlay");
        ctx.set_global_alpha(intensity.clamp(0.0, 1.0));
        let pattern = get_canvas_effect_target_image(&noise)
            .and_then(|image| ctx.create_pattern(&image, "repeat"));
        if let Some(pattern) = pattern {
            ctx.set_fill_style_pattern(&pattern);
            ctx.fill_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
        }
        ctx.restore();
    }
    release_canvas_render_target(pool, &noise);
}

pub fn canvas_film_grain_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<FilmGrainEffect>() else {
        return;
    };
    apply_film_grain_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        ctx.pool,
        effect,
    );
}

// `(s * 1103515245 + 12345) & 0x7fffffff` as a TS number computes it: the product rounds to a double,
// and the mask applies to that double truncated to a 32-bit integer.
fn next_canvas_film_grain_state(state: f64) -> f64 {
    let product = state * 1103515245.0 + 12345.0;
    return ((product.trunc() as i128) & 0x7fffffff) as f64;
}

pub fn register_canvas_film_grain_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "FilmGrainEffect", canvas_film_grain_effect_runner);
}

const FILM_GRAIN_CELLS: u32 = 64;
