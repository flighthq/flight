//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, enum-payload-named) D17 canvas effect contracts carry the scene2d-canvas target handles and the open Effect/Adjustment family references

use flight_adjustments::{Adjustment, ColorLutCache};
use flight_effects::{EffectRef, EffectSourceMode, EffectStateOptions};
use flight_entity::Ref;
use flight_scene2d_canvas::{CanvasRenderTarget, CanvasRenderTargetPool};

pub use flight_scene2d_canvas::{CanvasEffectContext, CanvasEffectRunner};

/// What a canvas effect does with its own source image (TS `CanvasEffectSourceMode`): draw it,
/// hide it, or knock it out of the result.
pub type CanvasEffectSourceMode = EffectSourceMode;

/// How faithfully a canvas recipe realizes its effect (TS `CanvasEffectSupport`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasEffectSupport {
    Approximate,
    Passthrough,
    Real,
}

/// One member of a pass's operation list (TS `Effect | Adjustment`): consecutive pointwise
/// adjustments fuse into one color pass; effects run through the registry.
#[derive(Clone)]
pub enum CanvasEffectOperation {
    Adjustment(Ref<dyn Adjustment>),
    Effect(EffectRef),
}

/// Retains the offscreen canvases an effect pass needs across frames (TS `CanvasEffectState`).
/// The per-frame effect list is data passed to `end_canvas_effect_pass`, not retained here.
pub struct CanvasEffectState {
    pub options: EffectStateOptions,
    pub scene_target: Option<Ref<CanvasRenderTarget>>,
    pub pool: CanvasRenderTargetPool,
    pub lut_cache: ColorLutCache,
}
