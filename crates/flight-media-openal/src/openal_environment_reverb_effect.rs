//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) D16 open AudioEffect family is the approved structural family bound
use std::sync::{Arc, RwLock};

use flight_audio_effects::{AudioEffectFields, impl_audio_effect, initialize_audio_effect};
use flight_entity::{Ref, allocate_entity};

pub const OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND: &str = "OpenAlEnvironmentReverbEffect";

/// The OpenAL Soft engine's own room model, its EAX reverb, set on a bus: the bus's voices keep their
/// dry signal and feed a tail shaped by every parameter below. Only the OpenAL engine applies it;
/// another engine leaves it out and reports the kind unsupported. Levels are linear gains, times are
/// seconds.
#[derive(Clone, Debug)]
pub struct OpenAlEnvironmentReverbEffect {
    fields: AudioEffectFields,
    /// How much faster the highs die than the whole tail, from 0.1 to 2.
    pub decay_hf_ratio: f32,
    /// Seconds for the late tail to fall by 60 dB, from 0.1 to 20.
    pub decay_time: f32,
    /// Modal density of the late tail, from 0 (sparse) to 1.
    pub density: f32,
    /// Echo density of the late tail, from 0 (discrete echoes) to 1.
    pub diffusion: f32,
    /// The level of the whole tail, from 0 to 1.
    pub gain: f32,
    /// The tail's level at high frequencies relative to `gain`, from 0 to 1.
    pub gain_hf: f32,
    /// Seconds between the early reflections and the late tail, from 0 to 0.1.
    pub late_reverb_delay: f32,
    /// The late tail's level relative to `gain`, from 0 to 10.
    pub late_reverb_gain: f32,
    /// Seconds between the dry sound and the first reflection, from 0 to 0.3.
    pub reflections_delay: f32,
    /// The early reflections' level relative to `gain`, from 0 to 3.16.
    pub reflections_gain: f32,
    /// How fast the tail fades with the emitter's distance, as the distance law's rolloff, from 0 to 10.
    pub room_rolloff_factor: f32,
}

pub fn create_openal_environment_reverb_effect() -> Ref<OpenAlEnvironmentReverbEffect> {
    let mut out = allocate_entity::<OpenAlEnvironmentReverbEffect>();
    initialize_openal_environment_reverb_effect(&mut out);
    return Arc::new(RwLock::new(out));
}

/// The generic room the engine's reverb starts from.
pub fn initialize_openal_environment_reverb_effect(out: &mut OpenAlEnvironmentReverbEffect) {
    initialize_audio_effect(out, OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND);
    out.decay_hf_ratio = 0.83;
    out.decay_time = 1.49;
    out.density = 1.0;
    out.diffusion = 1.0;
    out.gain = 0.32;
    out.gain_hf = 0.89;
    out.late_reverb_delay = 0.011;
    out.late_reverb_gain = 1.26;
    out.reflections_delay = 0.007;
    out.reflections_gain = 0.05;
    out.room_rolloff_factor = 0.0;
}

impl_audio_effect!(OpenAlEnvironmentReverbEffect);

impl Default for OpenAlEnvironmentReverbEffect {
    fn default() -> Self {
        return Self {
            fields: AudioEffectFields::default(),
            decay_hf_ratio: 0.83,
            decay_time: 1.49,
            density: 1.0,
            diffusion: 1.0,
            gain: 0.32,
            gain_hf: 0.89,
            late_reverb_delay: 0.011,
            late_reverb_gain: 1.26,
            reflections_delay: 0.007,
            reflections_gain: 0.05,
            room_rolloff_factor: 0.0,
        };
    }
}
