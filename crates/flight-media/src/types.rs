//! flight-compiler: rust-only

use crate::audio_spatial::{AudioEmitter, AudioListener};
use flight_audio_effects::contract::AudioEffectRef;
use std::sync::{Arc, Weak};

use flight_audio::{AudioChannelState, AudioResource};
use flight_entity::{EntityRuntimeSlot, Ref};
use flight_host::{
    AudioBufferHandle, AudioBusNodeHandle, AudioDeviceHandle, AudioMixerGraphHandle,
    AudioSourceHandle, HostImageSource, HostSpawnCapability, ProviderRef,
};
use flight_signals::Signal;
use flight_video::{HostVideoCapability, VideoChannelState, VideoResource};

/// One host source-ended callback.
pub type AudioSourceEndedListener = Arc<dyn Fn() + Send + Sync>;

/// One host stream needs-samples callback.
pub type AudioStreamNeedsSamplesListener = Arc<dyn Fn() + Send + Sync>;

/// Opaque routing callback installed by the mixer and re-applied to every replacement source.
pub type AudioSourceRoute = Arc<dyn Fn(AudioSourceHandle) + Send + Sync>;

/// The audio capability group (TS `HostAudioCapabilities`). `codec` is owned by flight-audio; the
/// device and mixer slots by this crate. An omitted slot is capability absence.
#[derive(Clone, Default)]
pub struct HostAudioCapabilities {
    pub codec: Option<flight_audio::HostAudioCodecCapability>,
    pub device: Option<HostAudioDeviceCapability>,
    pub mixer: Option<HostAudioMixerCapability>,
    pub stream: Option<HostAudioStreamCapability>,
}

/// Platform audio-device operations. The provider token preserves the identity shared by every
/// facet from one host.
// flight-lint: allow(f64) host media time and playback offsets are JS-number seconds
#[derive(Clone)]
pub struct HostAudioDeviceCapability {
    pub provider: ProviderRef,
    pub create_buffer: Arc<
        dyn Fn(AudioDeviceHandle, usize, usize, f32, &[Ref<Box<[f32]>>]) -> AudioBufferHandle
            + Send
            + Sync,
    >,
    pub create_device: Arc<dyn Fn(f32) -> AudioDeviceHandle + Send + Sync>,
    pub create_source:
        Arc<dyn Fn(AudioDeviceHandle, AudioBufferHandle) -> AudioSourceHandle + Send + Sync>,
    pub destroy_buffer: Arc<dyn Fn(AudioBufferHandle) + Send + Sync>,
    pub destroy_device: Arc<dyn Fn(AudioDeviceHandle) + Send + Sync>,
    pub destroy_source: Arc<dyn Fn(AudioSourceHandle) + Send + Sync>,
    pub fade_source_gain: Option<Arc<dyn Fn(AudioSourceHandle, f32, f32) + Send + Sync>>,
    pub get_device_time: Arc<dyn Fn(AudioDeviceHandle) -> f64 + Send + Sync>,
    pub on_source_ended:
        Arc<dyn Fn(AudioSourceHandle, Option<AudioSourceEndedListener>) + Send + Sync>,
    pub resume_device: Arc<dyn Fn(AudioDeviceHandle) + Send + Sync>,
    pub set_source_gain: Arc<dyn Fn(AudioSourceHandle, f32) + Send + Sync>,
    pub set_source_pan: Arc<dyn Fn(AudioSourceHandle, f32) + Send + Sync>,
    pub set_source_playback_rate: Arc<dyn Fn(AudioSourceHandle, f32) + Send + Sync>,
    pub start_source: Arc<dyn Fn(AudioSourceHandle, f64, f64) + Send + Sync>,
    pub stop_source: Arc<dyn Fn(AudioSourceHandle) + Send + Sync>,
    /// Pauses the device's output and its clock, keeping every source, buffer and stream queue;
    /// `resume_device` continues from where it stopped. `None` when the host cannot suspend a device.
    pub suspend_device: Option<Arc<dyn Fn(AudioDeviceHandle) + Send + Sync>>,
    /// Replaces the ordered effect chain `source` applies before its gain and pan, and returns whether
    /// it did. Effects whose kind the host has no handler for are left out;
    /// `is_source_effect_kind_supported` says which. Absent when the host's sources apply no effects.
    pub set_source_effects:
        Option<Arc<dyn Fn(AudioSourceHandle, &[AudioEffectRef]) -> bool + Send + Sync>>,
    /// Whether the host's sources apply effects of `kind`. Absent when they apply none.
    pub is_source_effect_kind_supported: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
}

/// A platform mixer graph. All operations are provider-first: callers may select a different
/// compatible provider for each write exactly as the source contract permits.
#[derive(Clone)]
pub struct HostAudioMixerCapability {
    pub provider: ProviderRef,
    pub create_mixer_graph:
        Arc<dyn Fn(AudioDeviceHandle, f32) -> AudioMixerGraphHandle + Send + Sync>,
    pub destroy_mixer_graph: Arc<dyn Fn(AudioMixerGraphHandle) + Send + Sync>,
    pub create_bus_node:
        Arc<dyn Fn(AudioMixerGraphHandle, f32, f32) -> AudioBusNodeHandle + Send + Sync>,
    pub destroy_bus_node: Arc<dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle) + Send + Sync>,
    pub set_bus_node_gain:
        Arc<dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, f32) + Send + Sync>,
    pub set_bus_node_pan: Arc<dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, f32) + Send + Sync>,
    pub fade_bus_node_gain:
        Arc<dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, f32, f32) + Send + Sync>,
    pub set_master_gain: Arc<dyn Fn(AudioMixerGraphHandle, f32) + Send + Sync>,
    pub route_source_to_bus:
        Arc<dyn Fn(AudioMixerGraphHandle, AudioSourceHandle, AudioBusNodeHandle) + Send + Sync>,
    pub unroute_source: Arc<dyn Fn(AudioMixerGraphHandle, AudioSourceHandle) + Send + Sync>,
    pub route_source_to_default:
        Arc<dyn Fn(AudioMixerGraphHandle, AudioSourceHandle) + Send + Sync>,
    /// Replaces the ordered effect chain `bus` applies before its gain and pan, and returns whether it
    /// did. Effects whose kind the host has no handler for are left out; `is_effect_kind_supported`
    /// says which. Absent when the host's buses apply no effects.
    pub set_bus_node_effects: Option<
        Arc<
            dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, &[AudioEffectRef]) -> bool
                + Send
                + Sync,
        >,
    >,
    /// Whether the host applies effects of `kind` (an `AudioEffect` kind such as
    /// `AudioFilterEffect`). Absent when the host's buses apply no effects.
    pub is_effect_kind_supported: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    /// Feeds `bus` into `parent` instead of the master, or back into the master for `None`, and
    /// returns whether it did. A host refuses a parent that would make a cycle or that belongs to
    /// another graph, and leaves the routing as it was. Absent when the host's buses only feed the
    /// master.
    pub set_bus_node_parent: Option<
        Arc<
            dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, Option<AudioBusNodeHandle>) -> bool
                + Send
                + Sync,
        >,
    >,
    /// Copies `bus`'s output, after its gain and pan, into `target` at `gain` beside wherever the bus
    /// feeds, replacing any earlier send from `bus` to `target`; a gain of 0 removes the send. Returns
    /// whether it did. A host refuses a send to `bus` itself, to a bus of another graph, or to a bus
    /// that already feeds `bus`, and leaves the routing as it was. Absent when the host has no sends.
    pub set_bus_node_send: Option<
        Arc<
            dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, AudioBusNodeHandle, f32) -> bool
                + Send
                + Sync,
        >,
    >,
    /// Places the graph's listener, reading the fields of `listener` now; later changes to it reach
    /// the host only through another call. Returns whether it did. Absent when the host does not
    /// position sound.
    pub set_graph_listener:
        Option<Arc<dyn Fn(AudioMixerGraphHandle, &AudioListener) -> bool + Send + Sync>>,
    /// Positions `source` as `emitter`, reading its fields now, or makes it unpositioned again for
    /// `None`; a positioned source is heard relative to the graph's listener, after its own gain and
    /// pan. Returns whether it did. Absent when the host does not position sound.
    pub set_source_emitter: Option<
        Arc<
            dyn Fn(AudioMixerGraphHandle, AudioSourceHandle, Option<&AudioEmitter>) -> bool
                + Send
                + Sync,
        >,
    >,
    /// The engine's per-frame step, run once by `update_audio_mixer` after it has pushed the
    /// listener and emitters. Absent when the host needs none.
    pub update_mixer_graph: Option<Arc<dyn Fn(AudioMixerGraphHandle) + Send + Sync>>,
    /// Copies a live source after its effects, gain, pan and placement into a bus. Zero removes
    /// that tap. The source's main destination is independent of its sends.
    pub set_source_send: Option<
        Arc<
            dyn Fn(AudioMixerGraphHandle, AudioSourceHandle, AudioBusNodeHandle, f32) -> bool
                + Send
                + Sync,
        >,
    >,
}

/// Streamed-PCM operations a host supplies beside its clip operations (TS
/// `HostAudioStreamCapability`). A stream source is an ordinary source on its device: the device
/// capability starts, stops, gains, pans and destroys it, and a mixer routes it, exactly as it does
/// a clip's source. While started, the source renders queued frames in order and renders silence
/// when the queue runs dry; it never ends on its own. Stopping it keeps its queue and position.
#[derive(Clone)]
pub struct HostAudioStreamCapability {
    pub provider: ProviderRef,
    /// A stopped stream source on `device` for interleaved PCM with the given channel count and
    /// sample rate, or the zero handle for an unknown device or a refused format.
    pub create_stream_source:
        Arc<dyn Fn(AudioDeviceHandle, usize, f32) -> AudioSourceHandle + Send + Sync>,
    /// Frames queued and not yet rendered. An unknown source reads 0.
    pub get_stream_pending_length: Arc<dyn Fn(AudioSourceHandle) -> usize + Send + Sync>,
    /// Queued frames the source has played since it was created; it does not advance while the
    /// source is stopped or its queue is empty. An unknown source reads 0.
    pub get_stream_position: Arc<dyn Fn(AudioSourceHandle) -> usize + Send + Sync>,
    /// Sets, or clears with `None`, the listener that runs when the playing source's pending frames
    /// fall to the low-water length or below. It runs once per fall, on the thread that pumps the
    /// host and never on the audio thread, and re-arms once queued frames rise above the mark. `None`
    /// when the host cannot signal; poll `get_stream_pending_length` instead.
    pub on_stream_needs_samples: Option<
        Arc<
            dyn Fn(AudioSourceHandle, usize, Option<AudioStreamNeedsSamplesListener>) + Send + Sync,
        >,
    >,
    /// Appends interleaved samples after the frames already queued. Returns false, queueing
    /// nothing, for an unknown or non-stream source or a slice that is not whole frames.
    pub queue_stream_samples: Arc<dyn Fn(AudioSourceHandle, &[f32]) -> bool + Send + Sync>,
}

/// Which audio-device operation a caller is checking (TS `AudioDeviceOperation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioDeviceOperation {
    CreateBuffer,
    CreateDevice,
    CreateSource,
    DestroyBuffer,
    DestroyDevice,
    DestroySource,
    FadeSourceGain,
    GetDeviceTime,
    OnSourceEnded,
    ResumeDevice,
    SetSourceGain,
    SetSourcePan,
    SetSourcePlaybackRate,
    StartSource,
    StopSource,
    SuspendDevice,
}

/// Why `explain_audio_mixer_spatial` says `update_audio_mixer` positions nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioMixerSpatialExplanationReason {
    Ready,
    /// The host does not position sound: it has no listener or no emitters.
    SpatialUnsupported,
}

/// Why `explain_audio_mixer_effect` says a host cannot apply an effect on a bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioEffectExplanationReason {
    Ready,
    /// The host's buses apply no effects.
    EffectsUnsupported,
    /// The host applies effects, but has no handler for this effect's kind.
    KindUnsupported,
}

/// Which bus property a write targeted when no mixer node received it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioBusMixerOperation {
    Gain,
    Mute,
    Pan,
}

/// Opt-in readiness vocabulary shared by audio and video channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaReadyState {
    Buffering,
    Error,
    Idle,
    Ready,
}

/// All opt-in events for one media channel. The lifecycle signals are emitted by this crate; the
/// transport signals remain available for a backend to report when it owns that information.
pub struct MediaChannelSignals {
    pub on_buffering: Signal<()>,
    pub on_complete: Signal<()>,
    pub on_error: Signal<String>,
    pub on_loop: Signal<()>,
    pub on_pause: Signal<()>,
    pub on_play: Signal<()>,
    pub on_ready: Signal<()>,
    pub on_seeked: Signal<()>,
    pub on_stop: Signal<()>,
}

/// One audio playback channel. The private runtime is the source WeakMap entry, and the optional
/// signal group is the source signal registry entry; neither allocates until playback/opt-in.
pub struct AudioChannel {
    pub current_time: f32,
    pub gain: f32,
    pub length: f32,
    pub loop_end: f32,
    pub loops: i32,
    pub loop_start: f32,
    pub muted: bool,
    pub on_complete: Signal<()>,
    pub pan: f32,
    pub playback_rate: f32,
    pub source: Ref<AudioResource>,
    pub state: AudioChannelState,
    /// The ordered effect chain, applied before the channel's gain and pan on every source it plays.
    pub(crate) effects: Vec<AudioEffectRef>,
    pub(crate) channel_runtime: Option<AudioChannelRuntime>,
    pub(crate) signals: Option<Ref<MediaChannelSignals>>,
}

// flight-lint: allow(f64) host audio clocks use JS-number seconds
pub(crate) struct AudioChannelRuntime {
    pub backend: HostAudioDeviceCapability,
    pub buffer_handle: AudioBufferHandle,
    pub device: AudioDeviceHandle,
    pub loops_remaining: i32,
    pub source_handle: AudioSourceHandle,
    pub source_route: Option<AudioSourceRoute>,
    pub started_at: f64,
}

/// One stream of caller-generated interleaved PCM playing on a device (TS `AudioStream`). The
/// stream's source mixes with clip sources on the same device through the same per-source gain
/// and pan. `state` is `Stopped` until the stream is played, then `Playing` or `Paused`; a stream
/// never completes.
pub struct AudioStream {
    pub channels: usize,
    pub gain: f32,
    /// Pending frames at or below which `on_needs_samples` fires while the stream plays.
    pub low_water_length: usize,
    pub muted: bool,
    /// Fires on the host pump each time the stream's pending frames fall to `low_water_length` or
    /// below while it plays, when its host can signal.
    pub on_needs_samples: Signal<()>,
    pub pan: f32,
    pub sample_rate: f32,
    pub state: AudioChannelState,
    /// The ordered effect chain, applied before the stream's gain and pan on every source it plays.
    pub(crate) effects: Vec<AudioEffectRef>,
    // The bus route outlives the host source: it is kept across pause, destroy and replay and is
    // applied to each new source the stream plays on.
    pub(crate) source_route: Option<AudioSourceRoute>,
    pub(crate) stream_runtime: Option<AudioStreamRuntime>,
}

pub(crate) struct AudioStreamRuntime {
    pub backend: HostAudioDeviceCapability,
    pub device: AudioDeviceHandle,
    pub source_handle: AudioSourceHandle,
    pub stream_backend: HostAudioStreamCapability,
}

/// One video playback channel. The retained element lets channel teardown remove its listener even
/// after the independently owned `VideoResource` has already been destroyed.
pub struct VideoChannel {
    pub current_time: f32,
    pub gain: f32,
    pub length: f32,
    pub loops: i32,
    pub muted: bool,
    pub on_complete: Signal<()>,
    pub playback_rate: f32,
    pub source: Option<Ref<VideoResource>>,
    pub state: VideoChannelState,
    pub(crate) retained_element: Option<Arc<HostImageSource>>,
    pub(crate) signals: Option<Ref<MediaChannelSignals>>,
    pub(crate) video_runtime: Option<VideoChannelRuntime>,
}

pub(crate) struct VideoChannelRuntime {
    pub host_video: HostVideoCapability,
    pub host_spawn: HostSpawnCapability,
    pub runtime_state: VideoChannelRuntimeStateRef,
}

/// Caller-owned replacement for the source's `WeakMap<HostImageSource, VideoChannelRuntime>`.
/// Entries weakly key the exact opaque source identity, so a stopped-but-undestroyed channel does
/// not make its source, channel, or listener permanently live through this registry.
#[derive(Default)]
pub struct VideoChannelRuntimeState {
    pub(crate) source_runtimes: Vec<VideoSourceRuntime>,
}

pub(crate) struct VideoSourceRuntime {
    pub element: Weak<HostImageSource>,
    pub loops_remaining: i32,
    pub on_ended: Weak<dyn Fn() + Send + Sync>,
}

/// Shared caller-owned video-channel runtime state.
pub type VideoChannelRuntimeStateRef = Ref<VideoChannelRuntimeState>;

/// Audio-bus construction options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioBusOptions {
    pub gain: Option<f32>,
    pub muted: Option<bool>,
    pub name: Option<String>,
    pub pan: Option<f32>,
}

/// Mixer construction options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioMixerOptions {
    pub master_gain: Option<f32>,
    pub master_muted: Option<bool>,
}

/// An entity bus shared by any number of mixers. Its private memberships replace the source's
/// reverse object-keyed map and are removed deterministically with each mixer.
pub struct AudioBus {
    runtime: EntityRuntimeSlot,
    pub gain: f32,
    pub muted: bool,
    pub name: String,
    pub pan: f32,
    /// The ordered effect chain, applied on the bus before its gain and pan in every mixer it joins.
    pub(crate) effects: Vec<AudioEffectRef>,
    pub(crate) memberships: Vec<AudioBusMembership>,
}

#[derive(Clone)]
pub(crate) struct AudioBusMembership {
    pub graph: AudioMixerGraphHandle,
    pub mixer: Weak<std::sync::RwLock<AudioMixer>>,
    pub node: AudioBusNodeHandle,
}

/// An entity mixer with host graph state held on the object that owns it.
pub struct AudioMixer {
    runtime: EntityRuntimeSlot,
    pub master_gain: f32,
    pub master_muted: bool,
    pub(crate) mixer_runtime: Option<AudioMixerRuntime>,
}

pub(crate) struct AudioMixerRuntime {
    pub active_channels: Vec<Ref<AudioChannel>>,
    pub buses: Vec<AudioMixerBusBinding>,
    pub channels_paused_by_mixer: Vec<Ref<AudioChannel>>,
    pub channel_to_bus: Vec<AudioMixerChannelBinding>,
    pub graph: AudioMixerGraphHandle,
    pub routed_streams: Vec<Ref<AudioStream>>,
    /// The voices given an emitter, pushed to the host by `update_audio_mixer`.
    pub emitters: Vec<AudioMixerEmitterBinding>,
}

/// A voice's emitter and the source it was last pushed to. A binding whose emitter was cleared stays
/// until the next update has made that source unpositioned.
pub(crate) struct AudioMixerEmitterBinding {
    pub applied_source: AudioSourceHandle,
    pub emitter: Option<Ref<AudioEmitter>>,
    pub voice: AudioMixerVoice,
}

/// A mixer voice: a clip channel or a stream.
pub(crate) enum AudioMixerVoice {
    Channel(Ref<AudioChannel>),
    Stream(Ref<AudioStream>),
}

pub(crate) struct AudioMixerBusBinding {
    pub bus: Ref<AudioBus>,
    pub node: AudioBusNodeHandle,
}

pub(crate) struct AudioMixerChannelBinding {
    pub bus: Ref<AudioBus>,
    pub channel: Ref<AudioChannel>,
}

/// Optional bus-write callback.
pub type AudioBusMixerGuard = Arc<dyn Fn(AudioBusMixerOperation, &Ref<AudioBus>) + Send + Sync>;

/// Caller-owned replacement for the source's module-global mixer guard slot.
#[derive(Default)]
pub struct AudioMixerGuardState {
    pub guard: Option<AudioBusMixerGuard>,
}

/// Shared caller-owned mixer guard state.
pub type AudioMixerGuardStateRef = Ref<AudioMixerGuardState>;

// flight-lint: allow(conform-extra) D9e: Rust canonical string table for the TS AudioBusMixerOperation string union
pub fn get_audio_bus_mixer_operation_string(value: AudioBusMixerOperation) -> &'static str {
    return match value {
        AudioBusMixerOperation::Gain => "gain",
        AudioBusMixerOperation::Mute => "mute",
        AudioBusMixerOperation::Pan => "pan",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust canonical string table for the TS AudioDeviceOperation keyof union
pub fn get_audio_device_operation_string(value: AudioDeviceOperation) -> &'static str {
    return match value {
        AudioDeviceOperation::CreateBuffer => "createBuffer",
        AudioDeviceOperation::CreateDevice => "createDevice",
        AudioDeviceOperation::CreateSource => "createSource",
        AudioDeviceOperation::DestroyBuffer => "destroyBuffer",
        AudioDeviceOperation::DestroyDevice => "destroyDevice",
        AudioDeviceOperation::DestroySource => "destroySource",
        AudioDeviceOperation::FadeSourceGain => "fadeSourceGain",
        AudioDeviceOperation::GetDeviceTime => "getDeviceTime",
        AudioDeviceOperation::OnSourceEnded => "onSourceEnded",
        AudioDeviceOperation::ResumeDevice => "resumeDevice",
        AudioDeviceOperation::SetSourceGain => "setSourceGain",
        AudioDeviceOperation::SetSourcePan => "setSourcePan",
        AudioDeviceOperation::SetSourcePlaybackRate => "setSourcePlaybackRate",
        AudioDeviceOperation::StartSource => "startSource",
        AudioDeviceOperation::StopSource => "stopSource",
        AudioDeviceOperation::SuspendDevice => "suspendDevice",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust canonical string table for the TS MediaReadyState string union
pub fn get_media_ready_state_string(value: MediaReadyState) -> &'static str {
    return match value {
        MediaReadyState::Buffering => "buffering",
        MediaReadyState::Error => "error",
        MediaReadyState::Idle => "idle",
        MediaReadyState::Ready => "ready",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust parser paired with the AudioBusMixerOperation string table
pub fn parse_audio_bus_mixer_operation(value: &str) -> Option<AudioBusMixerOperation> {
    return match value {
        "gain" => Some(AudioBusMixerOperation::Gain),
        "mute" => Some(AudioBusMixerOperation::Mute),
        "pan" => Some(AudioBusMixerOperation::Pan),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust parser paired with the AudioDeviceOperation string table
pub fn parse_audio_device_operation(value: &str) -> Option<AudioDeviceOperation> {
    return match value {
        "createBuffer" => Some(AudioDeviceOperation::CreateBuffer),
        "createDevice" => Some(AudioDeviceOperation::CreateDevice),
        "createSource" => Some(AudioDeviceOperation::CreateSource),
        "destroyBuffer" => Some(AudioDeviceOperation::DestroyBuffer),
        "destroyDevice" => Some(AudioDeviceOperation::DestroyDevice),
        "destroySource" => Some(AudioDeviceOperation::DestroySource),
        "fadeSourceGain" => Some(AudioDeviceOperation::FadeSourceGain),
        "getDeviceTime" => Some(AudioDeviceOperation::GetDeviceTime),
        "onSourceEnded" => Some(AudioDeviceOperation::OnSourceEnded),
        "resumeDevice" => Some(AudioDeviceOperation::ResumeDevice),
        "setSourceGain" => Some(AudioDeviceOperation::SetSourceGain),
        "setSourcePan" => Some(AudioDeviceOperation::SetSourcePan),
        "setSourcePlaybackRate" => Some(AudioDeviceOperation::SetSourcePlaybackRate),
        "startSource" => Some(AudioDeviceOperation::StartSource),
        "stopSource" => Some(AudioDeviceOperation::StopSource),
        "suspendDevice" => Some(AudioDeviceOperation::SuspendDevice),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust parser paired with the MediaReadyState string table
pub fn parse_media_ready_state(value: &str) -> Option<MediaReadyState> {
    return match value {
        "buffering" => Some(MediaReadyState::Buffering),
        "error" => Some(MediaReadyState::Error),
        "idle" => Some(MediaReadyState::Idle),
        "ready" => Some(MediaReadyState::Ready),
        _ => None,
    };
}

impl Default for AudioBus {
    fn default() -> Self {
        return AudioBus {
            runtime: EntityRuntimeSlot::default(),
            gain: 0.0,
            muted: false,
            name: String::new(),
            pan: 0.0,
            effects: Vec::new(),
            memberships: Vec::new(),
        };
    }
}

impl Default for AudioMixer {
    fn default() -> Self {
        return AudioMixer {
            runtime: EntityRuntimeSlot::default(),
            master_gain: 0.0,
            master_muted: false,
            mixer_runtime: None,
        };
    }
}

flight_entity::impl_entity!(AudioBus);
flight_entity::impl_entity!(AudioMixer);
