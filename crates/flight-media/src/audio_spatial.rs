//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Ref, allocate_entity};

/// How an emitter's level falls with distance `d` beyond `reference_distance`, the three laws every
/// positional engine shares. `d` below `reference_distance` counts as `reference_distance`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioDistanceModel {
    /// `reference / (reference + rolloff * (d - reference))`.
    #[default]
    Inverse,
    /// `1 - rolloff * (d - reference) / (max - reference)`, with `d` held at `max_distance` beyond it
    /// and `rolloff` held to `[0, 1]`, so the level stops falling at `max_distance`.
    Linear,
    /// `(d / reference) ^ -rolloff`.
    Exponential,
}

/// A positioned sound in the same world space as the listener. An emitter is plain data: it moves a
/// voice only when `update_audio_mixer` pushes it to the engine.
#[derive(Clone, Debug)]
pub struct AudioEmitter {
    runtime: EntityRuntimeSlot,
    /// The full angle in degrees of the cone, around `direction`, inside which the emitter is heard at
    /// full level.
    pub cone_inner_angle: f32,
    /// The full angle in degrees of the cone outside which the emitter is heard at `cone_outer_gain`;
    /// between the cones the level blends. 360 with an inner angle of 360 is omnidirectional.
    pub cone_outer_angle: f32,
    pub cone_outer_gain: f32,
    /// The axis of the cones. The cones only apply when it is not zero.
    pub direction_x: f32,
    pub direction_y: f32,
    pub direction_z: f32,
    pub distance_model: AudioDistanceModel,
    /// The distance past which the `Linear` model stops falling; the other models ignore it.
    pub max_distance: f32,
    /// The distance at and within which the emitter is heard at full level.
    pub reference_distance: f32,
    /// How fast the level falls past `reference_distance`; 0 never falls.
    pub rolloff: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// The point the world is heard from, with its facing: `forward` and `up` need not be unit length but
/// must not be parallel. The space is right-handed; the default faces -z with +y up, so +x is to the
/// right.
#[derive(Clone, Debug)]
pub struct AudioListener {
    runtime: EntityRuntimeSlot,
    pub forward_x: f32,
    pub forward_y: f32,
    pub forward_z: f32,
    pub up_x: f32,
    pub up_y: f32,
    pub up_z: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn create_audio_emitter() -> Ref<AudioEmitter> {
    let mut out: AudioEmitter = allocate_entity();
    initialize_audio_emitter(&mut out);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn create_audio_listener() -> Ref<AudioListener> {
    let mut out: AudioListener = allocate_entity();
    initialize_audio_listener(&mut out);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn initialize_audio_emitter(out: &mut AudioEmitter) {
    out.cone_inner_angle = 360.0;
    out.cone_outer_angle = 360.0;
    out.cone_outer_gain = 0.0;
    out.direction_x = 0.0;
    out.direction_y = 0.0;
    out.direction_z = 0.0;
    out.distance_model = AudioDistanceModel::Inverse;
    out.max_distance = 10_000.0;
    out.reference_distance = 1.0;
    out.rolloff = 1.0;
    out.x = 0.0;
    out.y = 0.0;
    out.z = 0.0;
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn initialize_audio_listener(out: &mut AudioListener) {
    out.forward_x = 0.0;
    out.forward_y = 0.0;
    out.forward_z = -1.0;
    out.up_x = 0.0;
    out.up_y = 1.0;
    out.up_z = 0.0;
    out.x = 0.0;
    out.y = 0.0;
    out.z = 0.0;
}

flight_entity::impl_entity!(AudioEmitter);
flight_entity::impl_entity!(AudioListener);

impl Default for AudioEmitter {
    fn default() -> Self {
        let mut out = Self {
            runtime: EntityRuntimeSlot::default(),
            cone_inner_angle: 0.0,
            cone_outer_angle: 0.0,
            cone_outer_gain: 0.0,
            direction_x: 0.0,
            direction_y: 0.0,
            direction_z: 0.0,
            distance_model: AudioDistanceModel::Inverse,
            max_distance: 0.0,
            reference_distance: 0.0,
            rolloff: 0.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        initialize_audio_emitter(&mut out);
        return out;
    }
}

impl Default for AudioListener {
    fn default() -> Self {
        let mut out = Self {
            runtime: EntityRuntimeSlot::default(),
            forward_x: 0.0,
            forward_y: 0.0,
            forward_z: 0.0,
            up_x: 0.0,
            up_y: 0.0,
            up_z: 0.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        initialize_audio_listener(&mut out);
        return out;
    }
}
