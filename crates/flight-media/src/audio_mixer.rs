//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::{Ref, allocate_entity};
use flight_host::{
    AudioBusNodeHandle, AudioDeviceHandle, AudioMixerGraphHandle, AudioSourceHandle,
};

use crate::audio_channel::{
    get_audio_channel_source_handle, pause_audio_channel, resume_audio_channel,
    set_audio_channel_source_route, stop_audio_channel,
};
use crate::audio_spatial::{AudioEmitter, AudioListener};
use crate::audio_stream::{get_audio_stream_source_handle, set_audio_stream_source_route};
use crate::media_clamp::clamp_media_value;
use crate::types::*;
use flight_audio_effects::contract::AudioEffectRef;

// flight-lint: allow(conform-params) D23 (B) zero-field create (foreman-f2e28724): callers assign gain, muted, name and pan after create
pub fn create_audio_bus() -> Ref<AudioBus> {
    let mut out: AudioBus = allocate_entity();
    initialize_audio_bus(&mut out);
    return Arc::new(RwLock::new(out));
}

pub fn create_audio_mixer(
    host_audio_mixer: &HostAudioMixerCapability,
    device: AudioDeviceHandle,
    options: Option<&AudioMixerOptions>,
) -> Ref<AudioMixer> {
    let mut mixer: AudioMixer = allocate_entity();
    initialize_audio_mixer(&mut mixer, host_audio_mixer, device, options);
    return Arc::new(RwLock::new(mixer));
}

// flight-lint: allow(conform-params) D23 (B) receiver-only initializer (foreman-f2e28724): reset public fields while preserving identity and mixer bindings
pub fn initialize_audio_bus(out: &mut AudioBus) {
    out.gain = 1.0;
    out.muted = false;
    out.name = String::new();
    out.pan = 0.0;
}

// flight-lint: allow(conform-extra, conform-params) Principal c0f9227c D23 keeps host, device and options because construction derives the host mixer graph and its initial gain
pub fn initialize_audio_mixer(
    out: &mut AudioMixer,
    host_audio_mixer: &HostAudioMixerCapability,
    device: AudioDeviceHandle,
    options: Option<&AudioMixerOptions>,
) {
    let master_gain = options
        .and_then(|options| options.master_gain)
        .unwrap_or(1.0);
    let master_muted = options
        .and_then(|options| options.master_muted)
        .unwrap_or(false);
    let graph =
        (host_audio_mixer.create_mixer_graph)(device, if master_muted { 0.0 } else { master_gain });
    out.master_gain = master_gain;
    out.master_muted = master_muted;
    out.mixer_runtime = Some(AudioMixerRuntime {
        active_channels: Vec::new(),
        buses: Vec::new(),
        channels_paused_by_mixer: Vec::new(),
        channel_to_bus: Vec::new(),
        graph,
        routed_streams: Vec::new(),
        emitters: Vec::new(),
    });
}

pub fn add_audio_bus_to_mixer(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
) {
    let graph = {
        let mixer = mixer.read().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_ref() else {
            return;
        };
        if runtime
            .buses
            .iter()
            .any(|binding| Arc::ptr_eq(&binding.bus, bus))
        {
            return;
        }
        runtime.graph
    };
    let (gain, pan) = {
        let bus = bus.read().unwrap();
        (if bus.muted { 0.0 } else { bus.gain }, bus.pan)
    };
    let node = (host_audio_mixer.create_bus_node)(graph, gain, pan);
    {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            (host_audio_mixer.destroy_bus_node)(graph, node);
            return;
        };
        runtime.buses.push(AudioMixerBusBinding {
            bus: bus.clone(),
            node,
        });
    }
    let effects = {
        let mut bus = bus.write().unwrap();
        bus.memberships.push(AudioBusMembership {
            graph,
            mixer: Arc::downgrade(mixer),
            node,
        });
        bus.effects.clone()
    };
    if !effects.is_empty()
        && let Some(set_effects) = host_audio_mixer.set_bus_node_effects.as_ref()
    {
        set_effects(graph, node, &effects);
    }
}

pub fn destroy_audio_mixer(host_audio_mixer: &HostAudioMixerCapability, mixer: &Ref<AudioMixer>) {
    let Some(runtime) = mixer.write().unwrap().mixer_runtime.take() else {
        return;
    };
    for channel in &runtime.active_channels {
        stop_audio_channel(channel);
        set_audio_channel_source_route(channel, None);
    }
    // A routed stream keeps playing; destroying the graph releases its route, and the stream forgets
    // the bus so a later play does not reach for a node that no longer exists.
    for stream in &runtime.routed_streams {
        set_audio_stream_source_route(stream, None);
    }
    for binding in runtime.buses {
        binding
            .bus
            .write()
            .unwrap()
            .memberships
            .retain(|membership| match membership.mixer.upgrade() {
                Some(owner) => !Arc::ptr_eq(&owner, mixer),
                None => false,
            });
        (host_audio_mixer.destroy_bus_node)(runtime.graph, binding.node);
    }
    (host_audio_mixer.destroy_mixer_graph)(runtime.graph);
}

/// Whether `host_audio_mixer` applies `effect` on a bus, and if not, why: the host applies no bus
/// effects at all, or has no handler for the effect's kind. A bus given an effect the host cannot
/// apply leaves it out of the chain; this is how a caller learns that instead of hearing it.
pub fn explain_audio_mixer_effect(
    host_audio_mixer: &HostAudioMixerCapability,
    effect: &AudioEffectRef,
) -> AudioEffectExplanationReason {
    let (Some(_), Some(is_supported)) = (
        host_audio_mixer.set_bus_node_effects.as_ref(),
        host_audio_mixer.is_effect_kind_supported.as_ref(),
    ) else {
        return AudioEffectExplanationReason::EffectsUnsupported;
    };
    let kind = effect.read().unwrap().audio_effect_fields().kind.clone();
    if !is_supported(&kind) {
        return AudioEffectExplanationReason::KindUnsupported;
    }
    return AudioEffectExplanationReason::Ready;
}

/// Whether `update_audio_mixer` can position sound on this host.
pub fn explain_audio_mixer_spatial(
    host_audio_mixer: &HostAudioMixerCapability,
) -> AudioMixerSpatialExplanationReason {
    if host_audio_mixer.set_graph_listener.is_none()
        || host_audio_mixer.set_source_emitter.is_none()
    {
        return AudioMixerSpatialExplanationReason::SpatialUnsupported;
    }
    return AudioMixerSpatialExplanationReason::Ready;
}

pub fn fade_audio_bus_gain(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
    target_gain: f32,
    duration_ms: f32,
) {
    let node = {
        let mixer = mixer.read().unwrap();
        mixer.mixer_runtime.as_ref().and_then(|runtime| {
            return runtime
                .buses
                .iter()
                .find(|binding| Arc::ptr_eq(&binding.bus, bus))
                .map(|binding| (runtime.graph, binding.node));
        })
    };
    let muted = {
        let mut bus = bus.write().unwrap();
        bus.gain = target_gain;
        bus.muted
    };
    if let Some((graph, node)) = node {
        (host_audio_mixer.fade_bus_node_gain)(
            graph,
            node,
            if muted { 0.0 } else { target_gain },
            duration_ms,
        );
    }
}

/// The bus's ordered effect chain, as last set by `set_audio_bus_effects`.
pub fn get_audio_bus_effects(bus: &Ref<AudioBus>) -> Vec<AudioEffectRef> {
    return bus.read().unwrap().effects.clone();
}

// flight-lint: allow(conform-params) D24 caller-owned computed output (foreman-c420b5f8): out is first, required, cleared and refilled in active-channel order
pub fn get_audio_mixer_active_channels(out: &mut Vec<Ref<AudioChannel>>, mixer: &Ref<AudioMixer>) {
    out.clear();
    let mixer = mixer.read().unwrap();
    let Some(runtime) = mixer.mixer_runtime.as_ref() else {
        return;
    };
    out.extend(runtime.active_channels.iter().cloned());
}

fn get_audio_mixer_bus_nodes(
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
    parent: Option<&Ref<AudioBus>>,
) -> Option<(
    AudioMixerGraphHandle,
    AudioBusNodeHandle,
    Option<AudioBusNodeHandle>,
)> {
    let mixer = mixer.read().unwrap();
    let runtime = mixer.mixer_runtime.as_ref()?;
    let find = |target: &Ref<AudioBus>| {
        return runtime
            .buses
            .iter()
            .find(|binding| Arc::ptr_eq(&binding.bus, target))
            .map(|binding| binding.node);
    };
    let node = find(bus)?;
    let parent_node = match parent {
        Some(parent) => Some(find(parent)?),
        None => None,
    };
    return Some((runtime.graph, node, parent_node));
}

// The mixer's graph with the nodes of `bus` and, when given, `parent`; `None` when the mixer is
// destroyed or either bus is not in it.
fn is_same_audio_mixer_voice(a: &AudioMixerVoice, b: &AudioMixerVoice) -> bool {
    return match (a, b) {
        (AudioMixerVoice::Channel(a), AudioMixerVoice::Channel(b)) => Arc::ptr_eq(a, b),
        (AudioMixerVoice::Stream(a), AudioMixerVoice::Stream(b)) => Arc::ptr_eq(a, b),
        _ => false,
    };
}

pub fn pause_all_audio_mixer_channels(mixer: &Ref<AudioMixer>) {
    let mut channels = Vec::new();
    get_audio_mixer_active_channels(&mut channels, mixer);
    for channel in channels {
        if !crate::audio_channel::is_audio_channel_playing(&channel) {
            continue;
        }
        pause_audio_channel(&channel);
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            continue;
        };
        if !runtime
            .channels_paused_by_mixer
            .iter()
            .any(|paused| Arc::ptr_eq(paused, &channel))
        {
            runtime.channels_paused_by_mixer.push(channel);
        }
    }
}

fn report_unmixed_bus(
    guard_state: &AudioMixerGuardStateRef,
    bus: &Ref<AudioBus>,
    operation: AudioBusMixerOperation,
    memberships: &[AudioBusMembership],
) {
    if !memberships.is_empty() {
        return;
    }
    let guard = guard_state.read().unwrap().guard.clone();
    if let Some(guard) = guard {
        guard(operation, bus);
    }
}

pub fn resume_all_audio_mixer_channels(mixer: &Ref<AudioMixer>) {
    let channels = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        std::mem::take(&mut runtime.channels_paused_by_mixer)
    };
    for channel in channels {
        if channel.read().unwrap().state == flight_audio::AudioChannelState::Paused {
            resume_audio_channel(&channel);
        }
    }
}

/// Feeds `bus` into `parent` instead of the mixer's master, adding both buses to the mixer first
/// when needed, so buses form a tree that ends at the master. Returns false, changing no routing,
/// when the host's buses only feed the master, when `parent` is `bus` or already fed by it (a
/// cycle), or when the mixer is destroyed.
pub fn route_audio_bus_to_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
    parent: &Ref<AudioBus>,
) -> bool {
    let Some(set_parent) = host_audio_mixer.set_bus_node_parent.clone() else {
        return false;
    };
    add_audio_bus_to_mixer(host_audio_mixer, mixer, bus);
    add_audio_bus_to_mixer(host_audio_mixer, mixer, parent);
    let Some((graph, node, parent_node)) = get_audio_mixer_bus_nodes(mixer, bus, Some(parent))
    else {
        return false;
    };
    return set_parent(graph, node, parent_node);
}

pub fn route_audio_channel_to_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    channel: &Ref<AudioChannel>,
    bus: &Ref<AudioBus>,
) {
    add_audio_bus_to_mixer(host_audio_mixer, mixer, bus);
    let route = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        let Some(node) = runtime
            .buses
            .iter()
            .find(|binding| Arc::ptr_eq(&binding.bus, bus))
            .map(|binding| binding.node)
        else {
            return;
        };
        if !runtime
            .active_channels
            .iter()
            .any(|active| Arc::ptr_eq(active, channel))
        {
            runtime.active_channels.push(channel.clone());
        }
        runtime
            .channel_to_bus
            .retain(|binding| !Arc::ptr_eq(&binding.channel, channel));
        runtime.channel_to_bus.push(AudioMixerChannelBinding {
            bus: bus.clone(),
            channel: channel.clone(),
        });
        (runtime.graph, node)
    };
    let host = host_audio_mixer.clone();
    let source_route: AudioSourceRoute = Arc::new(move |source| {
        (host.route_source_to_bus)(route.0, source, route.1);
    });
    set_audio_channel_source_route(channel, Some(source_route));
}

/// Routes the stream through `bus`, adding the bus to the mixer first when needed. A live stream
/// source moves to the bus immediately; a stopped or destroyed stream takes the route on its next
/// play. A stream routes to one bus per mixer, so routing it again moves it.
pub fn route_audio_stream_to_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    stream: &Ref<AudioStream>,
    bus: &Ref<AudioBus>,
) {
    add_audio_bus_to_mixer(host_audio_mixer, mixer, bus);
    let route = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        let Some(node) = runtime
            .buses
            .iter()
            .find(|binding| Arc::ptr_eq(&binding.bus, bus))
            .map(|binding| binding.node)
        else {
            return;
        };
        if !runtime
            .routed_streams
            .iter()
            .any(|routed| Arc::ptr_eq(routed, stream))
        {
            runtime.routed_streams.push(stream.clone());
        }
        (runtime.graph, node)
    };
    let host = host_audio_mixer.clone();
    let source_route: AudioSourceRoute = Arc::new(move |source| {
        (host.route_source_to_bus)(route.0, source, route.1);
    });
    set_audio_stream_source_route(stream, Some(source_route));
}

/// Replaces the ordered effect chain `bus` applies before its gain and pan, in every mixer it is in
/// and in any it joins later. An effect is a plain descriptor read when this is called: after
/// changing an effect's fields, call this again to apply them. Returns false, storing the chain for a
/// later host, when the host's buses apply no effects; kinds the host cannot apply are left out, and
/// `explain_audio_mixer_effect` says which.
pub fn set_audio_bus_effects(
    host_audio_mixer: &HostAudioMixerCapability,
    bus: &Ref<AudioBus>,
    effects: &[AudioEffectRef],
) -> bool {
    let memberships = {
        let mut bus = bus.write().unwrap();
        bus.effects = effects.to_vec();
        bus.memberships.clone()
    };
    let Some(set_effects) = host_audio_mixer.set_bus_node_effects.as_ref() else {
        return false;
    };
    for membership in memberships {
        if membership.mixer.upgrade().is_some() {
            set_effects(membership.graph, membership.node, effects);
        }
    }
    return true;
}

// flight-lint: allow(conform-params) D5: caller-owned guard state replaces the source module-global guard slot
pub fn set_audio_bus_gain(
    host_audio_mixer: &HostAudioMixerCapability,
    guard_state: &AudioMixerGuardStateRef,
    bus: &Ref<AudioBus>,
    value: f32,
) -> f32 {
    let (muted, memberships) = {
        let mut bus_value = bus.write().unwrap();
        bus_value.gain = value;
        (bus_value.muted, bus_value.memberships.clone())
    };
    report_unmixed_bus(guard_state, bus, AudioBusMixerOperation::Gain, &memberships);
    for membership in memberships {
        (host_audio_mixer.set_bus_node_gain)(
            membership.graph,
            membership.node,
            if muted { 0.0 } else { value },
        );
    }
    return value;
}

/// Contract-only diagnostics seam.
// flight-lint: allow(conform-params) D5: caller-owned guard state replaces the source module-global guard slot
pub fn set_audio_bus_mixer_guard(
    guard_state: &AudioMixerGuardStateRef,
    guard: Option<AudioBusMixerGuard>,
) {
    guard_state.write().unwrap().guard = guard;
}

// flight-lint: allow(conform-params) D5: caller-owned guard state replaces the source module-global guard slot
pub fn set_audio_bus_muted(
    host_audio_mixer: &HostAudioMixerCapability,
    guard_state: &AudioMixerGuardStateRef,
    bus: &Ref<AudioBus>,
    muted: bool,
) -> bool {
    let (gain, memberships) = {
        let mut bus_value = bus.write().unwrap();
        bus_value.muted = muted;
        (bus_value.gain, bus_value.memberships.clone())
    };
    report_unmixed_bus(guard_state, bus, AudioBusMixerOperation::Mute, &memberships);
    for membership in memberships {
        (host_audio_mixer.set_bus_node_gain)(
            membership.graph,
            membership.node,
            if muted { 0.0 } else { gain },
        );
    }
    return muted;
}

// flight-lint: allow(conform-params) D5: caller-owned guard state replaces the source module-global guard slot
pub fn set_audio_bus_pan(
    host_audio_mixer: &HostAudioMixerCapability,
    guard_state: &AudioMixerGuardStateRef,
    bus: &Ref<AudioBus>,
    value: f32,
) -> f32 {
    let value = clamp_media_value(value, -1.0, 1.0);
    let memberships = {
        let mut bus_value = bus.write().unwrap();
        bus_value.pan = value;
        bus_value.memberships.clone()
    };
    report_unmixed_bus(guard_state, bus, AudioBusMixerOperation::Pan, &memberships);
    for membership in memberships {
        (host_audio_mixer.set_bus_node_pan)(membership.graph, membership.node, value);
    }
    return value;
}

/// Copies `bus`'s output, after its gain and pan, into `target` at `gain` beside wherever `bus` feeds,
/// adding both buses to the mixer first when needed; a later call for the same pair replaces the gain,
/// and a gain of 0 removes the send. Returns false, changing no routing, when the host has no sends,
/// when `target` is `bus` or already feeds it (a cycle), or when the mixer is destroyed.
pub fn set_audio_bus_send(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
    target: &Ref<AudioBus>,
    gain: f32,
) -> bool {
    let Some(set_send) = host_audio_mixer.set_bus_node_send.clone() else {
        return false;
    };
    add_audio_bus_to_mixer(host_audio_mixer, mixer, bus);
    add_audio_bus_to_mixer(host_audio_mixer, mixer, target);
    let Some((graph, node, Some(target_node))) =
        get_audio_mixer_bus_nodes(mixer, bus, Some(target))
    else {
        return false;
    };
    let gain = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
    return set_send(graph, node, target_node, gain);
}

/// Gives `channel` an emitter, or takes it away with `None`, from the next `update_audio_mixer`
/// on. The emitter is shared, not copied, so moving it moves the channel on every later update; the
/// channel need not be routed. Does nothing when the mixer is destroyed.
pub fn set_audio_channel_emitter(
    mixer: &Ref<AudioMixer>,
    channel: &Ref<AudioChannel>,
    emitter: Option<&Ref<AudioEmitter>>,
) {
    set_audio_mixer_voice_emitter(mixer, AudioMixerVoice::Channel(channel.clone()), emitter);
}

/// Sends a copy of the channel's current source to `target`. A new source starts without sends.
/// Zero removes this send. Returns false when there is no live source or the host lacks sends.
pub fn set_audio_channel_send(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    channel: &Ref<AudioChannel>,
    target: &Ref<AudioBus>,
    gain: f32,
) -> bool {
    let source = get_audio_channel_source_handle(channel);
    return set_audio_voice_send(host_audio_mixer, mixer, source, target, gain);
}

pub fn set_audio_mixer_master_gain(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    value: f32,
) -> f32 {
    let graph = {
        let mut mixer = mixer.write().unwrap();
        mixer.master_gain = value;
        let muted = mixer.master_muted;
        mixer
            .mixer_runtime
            .as_ref()
            .map(|runtime| (runtime.graph, muted))
    };
    if let Some((graph, muted)) = graph {
        (host_audio_mixer.set_master_gain)(graph, if muted { 0.0 } else { value });
    }
    return value;
}

pub fn set_audio_mixer_master_muted(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    muted: bool,
) -> bool {
    let graph = {
        let mut mixer = mixer.write().unwrap();
        mixer.master_muted = muted;
        let gain = mixer.master_gain;
        mixer
            .mixer_runtime
            .as_ref()
            .map(|runtime| (runtime.graph, gain))
    };
    if let Some((graph, gain)) = graph {
        (host_audio_mixer.set_master_gain)(graph, if muted { 0.0 } else { gain });
    }
    return muted;
}

fn set_audio_mixer_voice_emitter(
    mixer: &Ref<AudioMixer>,
    voice: AudioMixerVoice,
    emitter: Option<&Ref<AudioEmitter>>,
) {
    let mut mixer = mixer.write().unwrap();
    let Some(runtime) = mixer.mixer_runtime.as_mut() else {
        return;
    };
    let existing = runtime
        .emitters
        .iter_mut()
        .find(|binding| is_same_audio_mixer_voice(&binding.voice, &voice));
    match existing {
        Some(binding) => binding.emitter = emitter.cloned(),
        None => {
            if emitter.is_some() {
                runtime.emitters.push(AudioMixerEmitterBinding {
                    applied_source: AudioSourceHandle(0),
                    emitter: emitter.cloned(),
                    voice,
                });
            }
        }
    }
}

/// Gives `stream` an emitter, or takes it away with `None`, from the next `update_audio_mixer` on,
/// as `set_audio_channel_emitter` does for a channel.
pub fn set_audio_stream_emitter(
    mixer: &Ref<AudioMixer>,
    stream: &Ref<AudioStream>,
    emitter: Option<&Ref<AudioEmitter>>,
) {
    set_audio_mixer_voice_emitter(mixer, AudioMixerVoice::Stream(stream.clone()), emitter);
}

/// Sends a copy of the stream's current source to `target`. A new source starts without sends.
/// Zero removes this send. Returns false when there is no live source or the host lacks sends.
pub fn set_audio_stream_send(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    stream: &Ref<AudioStream>,
    target: &Ref<AudioBus>,
    gain: f32,
) -> bool {
    let source = get_audio_stream_source_handle(stream);
    return set_audio_voice_send(host_audio_mixer, mixer, source, target, gain);
}

fn set_audio_voice_send(
    host: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    source: AudioSourceHandle,
    target: &Ref<AudioBus>,
    gain: f32,
) -> bool {
    let Some(send) = host.set_source_send.as_ref() else {
        return false;
    };
    if source.0 == 0 {
        return false;
    }
    add_audio_bus_to_mixer(host, mixer, target);
    let Some((graph, node, _)) = get_audio_mixer_bus_nodes(mixer, target, None) else {
        return false;
    };
    let gain = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
    return send(graph, source, node, gain);
}

pub fn stop_all_audio_mixer_channels(mixer: &Ref<AudioMixer>) {
    let channels = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        let channels_paused_by_mixer: &mut Vec<Ref<AudioChannel>> =
            &mut runtime.channels_paused_by_mixer;
        channels_paused_by_mixer.clear();
        std::mem::take(&mut runtime.active_channels)
    };
    for channel in channels {
        stop_audio_channel(&channel);
    }
}

pub fn unroute_audio_bus_from_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    bus: &Ref<AudioBus>,
) -> bool {
    let Some(set_parent) = host_audio_mixer.set_bus_node_parent.clone() else {
        return false;
    };
    let Some((graph, node, _)) = get_audio_mixer_bus_nodes(mixer, bus, None) else {
        return false;
    };
    return set_parent(graph, node, None);
}

pub fn unroute_audio_channel_from_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    channel: &Ref<AudioChannel>,
) {
    let graph = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        runtime
            .active_channels
            .retain(|active| !Arc::ptr_eq(active, channel));
        runtime
            .channels_paused_by_mixer
            .retain(|paused| !Arc::ptr_eq(paused, channel));
        let _routed_bus = runtime
            .channel_to_bus
            .iter()
            .find(|binding| Arc::ptr_eq(&binding.channel, channel))
            .map(|binding| binding.bus.clone());
        runtime
            .channel_to_bus
            .retain(|binding| !Arc::ptr_eq(&binding.channel, channel));
        runtime.graph
    };
    set_audio_channel_source_route(channel, None);
    let source = get_audio_channel_source_handle(channel);
    (host_audio_mixer.unroute_source)(graph, source);
    (host_audio_mixer.route_source_to_default)(graph, source);
}

/// Returns the stream to the mixer's default output and forgets its bus, so a later play is not
/// routed. A stream this mixer never routed is left alone.
pub fn unroute_audio_stream_from_mixer_bus(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    stream: &Ref<AudioStream>,
) {
    let graph = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return;
        };
        let before = runtime.routed_streams.len();
        runtime
            .routed_streams
            .retain(|routed| !Arc::ptr_eq(routed, stream));
        if runtime.routed_streams.len() == before {
            return;
        }
        runtime.graph
    };
    set_audio_stream_source_route(stream, None);
    let source = get_audio_stream_source_handle(stream);
    if source == AudioSourceHandle(0) {
        return;
    }
    (host_audio_mixer.unroute_source)(graph, source);
    (host_audio_mixer.route_source_to_default)(graph, source);
}

/// Feeds `bus` back into the mixer's master. Returns false when the host's buses only feed the
/// master, when `bus` is not in the mixer, or when the mixer is destroyed.
/// The explicit per-frame step: places the graph's listener as `listener`, positions every voice
/// given an emitter as that emitter now stands, makes voices whose emitter was taken away
/// unpositioned, then runs the host's own per-frame step. Nothing moves between calls. A voice that is
/// not playing is skipped, and a voice that replays on a new source is positioned on the next call.
/// Returns false, positioning nothing, when the host does not position sound (see
/// `explain_audio_mixer_spatial`) or the mixer is destroyed.
pub fn update_audio_mixer(
    host_audio_mixer: &HostAudioMixerCapability,
    mixer: &Ref<AudioMixer>,
    listener: &Ref<AudioListener>,
) -> bool {
    let (Some(set_listener), Some(set_emitter)) = (
        host_audio_mixer.set_graph_listener.clone(),
        host_audio_mixer.set_source_emitter.clone(),
    ) else {
        return false;
    };
    // The pushes are gathered under the mixer's lock and made after it is released.
    let (graph, pushes) = {
        let mut mixer = mixer.write().unwrap();
        let Some(runtime) = mixer.mixer_runtime.as_mut() else {
            return false;
        };
        let mut pushes: Vec<(AudioSourceHandle, Option<Ref<AudioEmitter>>)> = Vec::new();
        for binding in &mut runtime.emitters {
            let source = match &binding.voice {
                AudioMixerVoice::Channel(channel) => get_audio_channel_source_handle(channel),
                AudioMixerVoice::Stream(stream) => get_audio_stream_source_handle(stream),
            };
            match &binding.emitter {
                Some(emitter) => {
                    if source.0 != 0 {
                        pushes.push((source, Some(emitter.clone())));
                    }
                    binding.applied_source = source;
                }
                // Only the source the emitter was last pushed to is made unpositioned; a voice that
                // has since replayed on a new source was never positioned there.
                None => {
                    if binding.applied_source.0 != 0 && binding.applied_source == source {
                        pushes.push((source, None));
                    }
                    binding.applied_source = AudioSourceHandle(0);
                }
            }
        }
        runtime.emitters.retain(|binding| binding.emitter.is_some());
        (runtime.graph, pushes)
    };
    set_listener(graph, &listener.read().unwrap());
    for (source, emitter) in pushes {
        match emitter {
            Some(emitter) => set_emitter(graph, source, Some(&emitter.read().unwrap())),
            None => set_emitter(graph, source, None),
        };
    }
    if let Some(update) = host_audio_mixer.update_mixer_graph.as_ref() {
        update(graph);
    }
    return true;
}
