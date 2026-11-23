//! flight-compiler: rust-only

//! flight-compiler: data-union StateRef

use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Ref, Unknown};
use flight_signals::Signal;

pub type TargetRef = Unknown;

pub type Payload = usize;

// flight-lint: allow(f32) easing over bounded 0-1 progress (flight-easing contract)
pub type EasingFn = Arc<dyn Fn(f32) -> f32 + Send + Sync>;

pub type AnimationPlayerRef = Ref<AnimationPlayer>;

pub type AnimationBlendTreeRef = Ref<AnimationBlendTree>;

pub type AnimationStateMachineRef = Ref<AnimationStateMachine>;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum AnimationInterpolation {
    Cubic,
    Linear,
    Step,
}

pub const ANIMATION_INTERPOLATION_CUBIC: AnimationInterpolation = AnimationInterpolation::Cubic;
pub const ANIMATION_INTERPOLATION_LINEAR: AnimationInterpolation = AnimationInterpolation::Linear;
pub const ANIMATION_INTERPOLATION_STEP: AnimationInterpolation = AnimationInterpolation::Step;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum AnimationLoopMode {
    PingPong,
    Repeat,
}

pub const ANIMATION_LOOP_MODE_PING_PONG: AnimationLoopMode = AnimationLoopMode::PingPong;
pub const ANIMATION_LOOP_MODE_REPEAT: AnimationLoopMode = AnimationLoopMode::Repeat;

#[derive(Clone, Debug)]
pub enum StateRef {
    Name(String),
    Index(usize),
}

#[derive(Clone, Debug)]
pub struct AnimationBlendTree {
    pub channels: Vec<AnimationBlendTreeChannel>,
    pub inputs: Vec<AnimationBlendTreeInput>,
    pub players: Vec<AnimationPlayerRef>,
    pub sample_scratch: Vec<f64>,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationBlendTreeChannel {
    pub accumulator: AnimationSampleAccumulator,
    pub channel: AnimationChannel,
    pub sources: Vec<AnimationBlendTreeChannelSource>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct AnimationBlendTreeChannelSource {
    pub channel_index: usize,
    pub input_index: usize,
}

#[derive(Clone, Debug)]
#[repr(C)]
// flight-lint: allow(f32) blend weight is a bounded input
pub struct AnimationBlendTreeInput {
    pub additive: bool,
    pub player: AnimationPlayerRef,
    pub weight: f32,
    pub(crate) runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationChannel {
    pub track: Ref<AnimationTrack>,
    pub target_ref: TargetRef,
    pub(crate) runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct AnimationClip {
    pub channels: Vec<AnimationChannel>,
    pub duration: f64,
    pub events: Vec<AnimationClipEvent>,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct AnimationClipEvent {
    pub name: String,
    pub payload: Payload,
    pub time: f64,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone)]
#[repr(C)]
// flight-lint: allow(f32) transition weight is a bounded 0-1 blend weight
pub struct AnimationCrossfade {
    pub channels: Vec<AnimationCrossfadeChannel>,
    pub curve: EasingFn,
    pub duration: f64,
    pub elapsed: f64,
    pub from: AnimationPlayerRef,
    pub from_sample: Vec<f64>,
    pub to: AnimationPlayerRef,
    pub to_sample: Vec<f64>,
    pub weight: f32,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationCrossfadeChannel {
    pub channel: AnimationChannel,
    pub from_index: Option<usize>,
    pub to_index: Option<usize>,
}

#[derive(Clone, Default)]
pub struct AnimationCrossfadeOptions {
    pub curve: Option<EasingFn>,
}

#[derive(Clone, Debug)]
#[repr(C)]
// flight-lint: allow(f32) blend weight is a bounded input
pub struct AnimationLayer {
    pub additive: bool,
    pub blend_tree: Option<AnimationBlendTreeRef>,
    pub channel_indices: Option<Vec<usize>>,
    pub state_machine: Option<AnimationStateMachineRef>,
    pub weight: f32,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug, Default)]
// flight-lint: allow(f32) blend weight is a bounded input
pub struct AnimationLayerOptions {
    pub additive: Option<bool>,
    pub channel_indices: Option<Vec<usize>>,
    pub weight: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct AnimationLayerStack {
    pub advance_scratch: Vec<AnimationPlayerRef>,
    pub blend_trees: Vec<AnimationBlendTreeRef>,
    pub channels: Vec<AnimationLayerStackChannel>,
    pub layers: Vec<AnimationLayer>,
    pub sample_scratch: Vec<f64>,
    pub state_machines: Vec<AnimationStateMachineRef>,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationLayerStackChannel {
    pub channel: AnimationChannel,
    pub sources: Vec<AnimationLayerStackChannelSource>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct AnimationLayerStackChannelSource {
    pub channel_index: usize,
    pub layer_index: usize,
}

#[derive(Clone)]
#[repr(C)]
pub struct AnimationPlayer {
    pub clip: Ref<AnimationClip>,
    pub loop_enabled: bool,
    pub loop_mode: AnimationLoopMode,
    pub on_event: Option<Signal<AnimationClipEvent>>,
    pub on_finished: Option<Signal<()>>,
    pub on_looped: Option<Signal<()>>,
    pub playing: bool,
    pub repeat_count: i32,
    pub speed: f64,
    pub time: f64,
    pub(crate) runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct AnimationRootMotionExtractor {
    pub channel: AnimationChannel,
    pub channel_index: usize,
    pub clip: Ref<AnimationClip>,
    pub cycle_delta: Vec<f64>,
    pub from_motion: Vec<f64>,
    pub from_sample: Vec<f64>,
    pub power_scratch: Vec<f64>,
    pub start_sample: Vec<f64>,
    pub to_motion: Vec<f64>,
    pub to_sample: Vec<f64>,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
#[repr(C)]
// flight-lint: allow(f32) blend weight is a bounded input
pub struct AnimationSampleAccumulator {
    pub components: usize,
    pub quaternion: bool,
    pub values: Vec<f64>,
    pub weight: f32,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone)]
#[repr(C)]
// flight-lint: allow(f32) transition weight is a bounded 0-1 blend weight
pub struct AnimationStateMachine {
    pub advance_scratch: Vec<AnimationPlayerRef>,
    pub channels: Vec<AnimationStateMachineChannel>,
    pub current_state_index: usize,
    pub from_sample: Vec<f64>,
    pub states: Vec<AnimationStateMachineState>,
    pub to_sample: Vec<f64>,
    pub transition_curve: EasingFn,
    pub transition_duration: f64,
    pub transition_elapsed: f64,
    pub transition_from_state_index: Option<usize>,
    pub transition_to_state_index: Option<usize>,
    pub transition_weight: f32,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationStateMachineChannel {
    pub channel: AnimationChannel,
    pub state_channel_indices: Vec<Option<usize>>,
}

#[derive(Clone, Debug)]
pub struct AnimationStateMachineState {
    pub blend_tree: AnimationBlendTreeRef,
    pub name: String,
    pub(crate) runtime: EntityRuntimeSlot,
}

#[derive(Clone)]
#[repr(C)]
pub struct AnimationTrack {
    pub interpolation: AnimationInterpolation,
    pub times: Vec<f64>,
    pub values: Vec<f64>,
    pub components: usize,
    pub quaternion: bool,
    pub easing: Option<EasingFn>,
    pub segment_easings: Option<Vec<Option<EasingFn>>>,
    runtime: EntityRuntimeSlot,
}

#[derive(Clone, Debug)]
pub struct AnimationTrackValidationDiagnostic {
    pub code: String,
    pub index: Option<usize>,
    pub message: String,
}

/// Returns the `ANIMATION_INTERPOLATION_CUBIC` value, `AnimationInterpolationCubic` in TypeScript, as its native byte.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn animation_interpolation_cubic() -> u8 {
    return ANIMATION_INTERPOLATION_CUBIC as u8;
}

/// Returns the `ANIMATION_INTERPOLATION_LINEAR` value, `AnimationInterpolationLinear` in TypeScript, as its native byte.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn animation_interpolation_linear() -> u8 {
    return ANIMATION_INTERPOLATION_LINEAR as u8;
}

/// Returns the `ANIMATION_INTERPOLATION_STEP` value, `AnimationInterpolationStep` in TypeScript, as its native byte.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn animation_interpolation_step() -> u8 {
    return ANIMATION_INTERPOLATION_STEP as u8;
}

/// Returns the `ANIMATION_LOOP_MODE_PING_PONG` value, `AnimationLoopModePingPong` in TypeScript, as its native byte.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn animation_loop_mode_ping_pong() -> u8 {
    return ANIMATION_LOOP_MODE_PING_PONG as u8;
}

/// Returns the `ANIMATION_LOOP_MODE_REPEAT` value, `AnimationLoopModeRepeat` in TypeScript, as its native byte.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn animation_loop_mode_repeat() -> u8 {
    return ANIMATION_LOOP_MODE_REPEAT as u8;
}

// flight-lint: allow(conform-extra) Rust sugar-layer free function backing impl From<usize> for StateRef
pub fn create_state_ref_from_index(index: usize) -> StateRef {
    return StateRef::Index(index);
}

// flight-lint: allow(conform-extra) Rust sugar-layer free function backing impl From<&str> for StateRef
pub fn create_state_ref_from_name(name: &str) -> StateRef {
    return StateRef::Name(name.to_string());
}

// flight-lint: allow(conform-extra) internal easing identity used as default curve value
// flight-lint: allow(f32) easing over bounded 0-1 progress (flight-easing contract)
pub fn linear_easing_identity(t: f32) -> f32 {
    return t;
}

impl Default for AnimationBlendTree {
    fn default() -> Self {
        return AnimationBlendTree {
            channels: Vec::new(),
            inputs: Vec::new(),
            players: Vec::new(),
            sample_scratch: Vec::new(),
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationBlendTreeInput {
    fn default() -> Self {
        return AnimationBlendTreeInput {
            additive: false,
            player: Arc::new(RwLock::new(AnimationPlayer::default())),
            weight: 1.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationChannel {
    fn default() -> Self {
        return AnimationChannel {
            track: Arc::new(RwLock::new(AnimationTrack::default())),
            target_ref: None,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationClip {
    fn default() -> Self {
        return AnimationClip {
            channels: Vec::new(),
            duration: 0.0,
            events: Vec::new(),
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationClipEvent {
    fn default() -> Self {
        return AnimationClipEvent {
            name: String::new(),
            payload: 0,
            time: 0.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationCrossfade {
    fn default() -> Self {
        return AnimationCrossfade {
            channels: Vec::new(),
            curve: Arc::new(linear_easing_identity),
            duration: 0.0,
            elapsed: 0.0,
            from: Arc::new(RwLock::new(AnimationPlayer::default())),
            from_sample: Vec::new(),
            to: Arc::new(RwLock::new(AnimationPlayer::default())),
            to_sample: Vec::new(),
            weight: 0.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationLayer {
    fn default() -> Self {
        return AnimationLayer {
            additive: false,
            blend_tree: None,
            channel_indices: None,
            state_machine: None,
            weight: 1.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationLayerStack {
    fn default() -> Self {
        return AnimationLayerStack {
            advance_scratch: Vec::new(),
            blend_trees: Vec::new(),
            channels: Vec::new(),
            layers: Vec::new(),
            sample_scratch: Vec::new(),
            state_machines: Vec::new(),
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        return AnimationPlayer {
            clip: Arc::new(RwLock::new(AnimationClip::default())),
            loop_enabled: true,
            loop_mode: AnimationLoopMode::Repeat,
            on_event: None,
            on_finished: None,
            on_looped: None,
            playing: true,
            repeat_count: -1,
            speed: 1.0,
            time: 0.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationRootMotionExtractor {
    fn default() -> Self {
        return AnimationRootMotionExtractor {
            channel: AnimationChannel::default(),
            channel_index: 0,
            clip: Arc::new(RwLock::new(AnimationClip::default())),
            cycle_delta: Vec::new(),
            from_motion: Vec::new(),
            from_sample: Vec::new(),
            power_scratch: Vec::new(),
            start_sample: Vec::new(),
            to_motion: Vec::new(),
            to_sample: Vec::new(),
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationSampleAccumulator {
    fn default() -> Self {
        return AnimationSampleAccumulator {
            components: 0,
            quaternion: false,
            values: Vec::new(),
            weight: 0.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationStateMachine {
    fn default() -> Self {
        return AnimationStateMachine {
            advance_scratch: Vec::new(),
            channels: Vec::new(),
            current_state_index: 0,
            from_sample: Vec::new(),
            states: Vec::new(),
            to_sample: Vec::new(),
            transition_curve: Arc::new(linear_easing_identity),
            transition_duration: 0.0,
            transition_elapsed: 0.0,
            transition_from_state_index: None,
            transition_to_state_index: None,
            transition_weight: 0.0,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationStateMachineState {
    fn default() -> Self {
        return AnimationStateMachineState {
            blend_tree: Arc::new(RwLock::new(AnimationBlendTree::default())),
            name: String::new(),
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl Default for AnimationTrack {
    fn default() -> Self {
        return AnimationTrack {
            interpolation: AnimationInterpolation::Linear,
            times: Vec::new(),
            values: Vec::new(),
            components: 1,
            quaternion: false,
            easing: None,
            segment_easings: None,
            runtime: EntityRuntimeSlot::default(),
        };
    }
}

impl std::fmt::Debug for AnimationCrossfade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("AnimationCrossfade")
            .field("channels", &self.channels)
            .field("curve", &"<easing>")
            .field("duration", &self.duration)
            .field("elapsed", &self.elapsed)
            .field("from", &self.from)
            .field("from_sample", &self.from_sample)
            .field("to", &self.to)
            .field("to_sample", &self.to_sample)
            .field("weight", &self.weight)
            .finish();
    }
}

impl std::fmt::Debug for AnimationCrossfadeOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("AnimationCrossfadeOptions")
            .field("curve", &self.curve.is_some())
            .finish();
    }
}

impl std::fmt::Debug for AnimationStateMachine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("AnimationStateMachine")
            .field("advance_scratch", &self.advance_scratch)
            .field("channels", &self.channels)
            .field("current_state_index", &self.current_state_index)
            .field("from_sample", &self.from_sample)
            .field("states", &self.states)
            .field("to_sample", &self.to_sample)
            .field("transition_curve", &"<easing>")
            .field("transition_duration", &self.transition_duration)
            .field("transition_elapsed", &self.transition_elapsed)
            .field(
                "transition_from_state_index",
                &self.transition_from_state_index,
            )
            .field("transition_to_state_index", &self.transition_to_state_index)
            .field("transition_weight", &self.transition_weight)
            .finish();
    }
}

impl std::fmt::Debug for AnimationTrack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("AnimationTrack")
            .field("interpolation", &self.interpolation)
            .field("times", &self.times)
            .field("values", &self.values)
            .field("components", &self.components)
            .field("quaternion", &self.quaternion)
            .field("easing", &self.easing.is_some())
            .field(
                "segment_easings",
                &self
                    .segment_easings
                    .as_ref()
                    .map(|entries| entries.iter().map(Option::is_some).collect::<Vec<_>>()),
            )
            .finish();
    }
}

impl std::fmt::Debug for AnimationPlayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("AnimationPlayer")
            .field("loop_enabled", &self.loop_enabled)
            .field("loop_mode", &self.loop_mode)
            .field("playing", &self.playing)
            .field("repeat_count", &self.repeat_count)
            .field("speed", &self.speed)
            .field("time", &self.time)
            .finish();
    }
}

impl From<&str> for StateRef {
    fn from(s: &str) -> Self {
        return create_state_ref_from_name(s);
    }
}

impl From<usize> for StateRef {
    fn from(i: usize) -> Self {
        return create_state_ref_from_index(i);
    }
}

flight_entity::impl_entity!(AnimationBlendTree);
flight_entity::impl_entity!(AnimationBlendTreeInput);
flight_entity::impl_entity!(AnimationChannel);
flight_entity::impl_entity!(AnimationClip);
flight_entity::impl_entity!(AnimationClipEvent);
flight_entity::impl_entity!(AnimationCrossfade);
flight_entity::impl_entity!(AnimationLayer);
flight_entity::impl_entity!(AnimationLayerStack);
flight_entity::impl_entity!(AnimationPlayer);
flight_entity::impl_entity!(AnimationRootMotionExtractor);
flight_entity::impl_entity!(AnimationSampleAccumulator);
flight_entity::impl_entity!(AnimationStateMachine);
flight_entity::impl_entity!(AnimationStateMachineState);
flight_entity::impl_entity!(AnimationTrack);
