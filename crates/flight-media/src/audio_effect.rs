//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D16 open AudioEffect family is the approved structural family bound
use std::fmt;
use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Kind, Ref, allocate_entity};

pub const AUDIO_DELAY_EFFECT_KIND: &str = "AudioDelayEffect";
pub const AUDIO_FILTER_EFFECT_KIND: &str = "AudioFilterEffect";

/// The fields every audio effect descriptor shares: the open `kind` an engine looks its handler up by.
#[derive(Clone, Debug, Default)]
pub struct AudioEffectFields {
    runtime: EntityRuntimeSlot,
    pub kind: Kind,
}

/// The open audio-effect family: plain descriptors an engine applies in order on a bus. Custom kinds
/// compose `AudioEffectFields` and implement this trait through `impl_audio_effect!`; an engine with no
/// handler for a kind leaves it out and says so through `explain_audio_mixer_effect`. `Any` is a
/// supertrait so an engine can narrow a `&dyn AudioEffect` to the kind it looked up.
pub trait AudioEffect: flight_entity::Entity + std::any::Any + fmt::Debug + Send + Sync {
    fn audio_effect_fields(&self) -> &AudioEffectFields;
    fn audio_effect_fields_mut(&mut self) -> &mut AudioEffectFields;
}

/// One shared open-family audio effect handle. Native callers obtain it by upcasting a concrete
/// effect and release each owned handle independently.
pub type AudioEffectRef = Ref<dyn AudioEffect>;

/// A repeating echo: the input mixed with itself `delay_time` seconds later, each repeat scaled by
/// `feedback`.
#[derive(Clone, Debug)]
pub struct AudioDelayEffect {
    fields: AudioEffectFields,
    /// Seconds between the input and its first repeat.
    pub delay_time: f32,
    /// How much of each repeat feeds the next, from 0 (one repeat) toward 1 (endless).
    pub feedback: f32,
    /// The share of the output that is repeats, from 0 (dry) to 1 (only repeats).
    pub mix: f32,
}

/// A second-order filter of `filter_type` at `frequency` Hz.
#[derive(Clone, Debug)]
pub struct AudioFilterEffect {
    fields: AudioEffectFields,
    pub filter_type: AudioFilterType,
    /// The cutoff, centre or corner frequency in Hz.
    pub frequency: f32,
    /// Boost or cut in dB for the shelves and peak; the other types ignore it.
    pub gain: f32,
    /// The linear quality factor of the pass, peak and notch types; 0.7071 is the flattest pass
    /// band. The shelves use a slope of 1 and ignore it.
    pub q: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioFilterType {
    #[default]
    LowPass,
    HighPass,
    BandPass,
    LowShelf,
    HighShelf,
    Peak,
    Notch,
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn create_audio_delay_effect() -> Ref<AudioDelayEffect> {
    let mut out: AudioDelayEffect = allocate_entity();
    initialize_audio_delay_effect(&mut out);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn create_audio_filter_effect() -> Ref<AudioFilterEffect> {
    let mut out: AudioFilterEffect = allocate_entity();
    initialize_audio_filter_effect(&mut out);
    return Arc::new(RwLock::new(out));
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn initialize_audio_delay_effect(out: &mut AudioDelayEffect) {
    initialize_audio_effect(out, AUDIO_DELAY_EFFECT_KIND);
    out.delay_time = 0.25;
    out.feedback = 0.3;
    out.mix = 0.5;
}

pub fn initialize_audio_effect<T: AudioEffect + ?Sized>(out: &mut T, kind: &str) {
    out.audio_effect_fields_mut().kind = kind.to_string();
}

// flight-lint: allow(conform-params) D23 entity construction takes no field/options arguments
pub fn initialize_audio_filter_effect(out: &mut AudioFilterEffect) {
    initialize_audio_effect(out, AUDIO_FILTER_EFFECT_KIND);
    out.filter_type = AudioFilterType::LowPass;
    out.frequency = 1_000.0;
    out.gain = 0.0;
    out.q = std::f32::consts::FRAC_1_SQRT_2;
}

#[macro_export]
macro_rules! impl_audio_effect {
    ($t:ty) => {
        impl ::flight_entity::Entity for $t {
            fn entity_runtime(&self) -> &::flight_entity::EntityRuntimeSlot {
                return ::flight_entity::Entity::entity_runtime(&self.fields);
            }

            fn entity_runtime_mut(&mut self) -> &mut ::flight_entity::EntityRuntimeSlot {
                return ::flight_entity::Entity::entity_runtime_mut(&mut self.fields);
            }
        }

        impl $crate::contract::AudioEffect for $t {
            fn audio_effect_fields(&self) -> &$crate::contract::AudioEffectFields {
                return &self.fields;
            }

            fn audio_effect_fields_mut(&mut self) -> &mut $crate::contract::AudioEffectFields {
                return &mut self.fields;
            }
        }
    };
}

flight_entity::impl_entity!(AudioEffectFields);

impl_audio_effect!(AudioDelayEffect);
impl_audio_effect!(AudioFilterEffect);

impl Default for AudioDelayEffect {
    fn default() -> Self {
        return Self {
            fields: AudioEffectFields::default(),
            delay_time: 0.25,
            feedback: 0.3,
            mix: 0.5,
        };
    }
}

impl Default for AudioFilterEffect {
    fn default() -> Self {
        return Self {
            fields: AudioEffectFields::default(),
            filter_type: AudioFilterType::LowPass,
            frequency: 1_000.0,
            gain: 0.0,
            q: std::f32::consts::FRAC_1_SQRT_2,
        };
    }
}
