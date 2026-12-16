//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state, sugar-delegates) A software mixer owns capability closure state shared with a native audio thread; playback positions and the device clock are f64

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use crate::audio_effect_processor::{
    SoftwareAudioEffectProcessor, SoftwareAudioEffectProcessorFactory,
    create_software_audio_compressor_effect_processor,
    create_software_audio_delay_effect_processor, create_software_audio_filter_effect_processor,
    create_software_audio_reverb_effect_processor,
};
use crate::audio_spatial_processor::{
    AudioEmitterPlacement, AudioListenerPlacement, apply_audio_spatial_gains,
    compute_audio_spatial_gains, create_audio_emitter_placement, create_audio_listener_placement,
    get_default_audio_listener_placement,
};

use flight_audio_effects::{
    AUDIO_COMPRESSOR_EFFECT_KIND, AUDIO_DELAY_EFFECT_KIND, AUDIO_FILTER_EFFECT_KIND,
    AUDIO_REVERB_EFFECT_KIND, AudioEffectRef,
};
use flight_host::{
    AudioBufferHandle, AudioBusNodeHandle, AudioDeviceHandle, AudioMixerGraphHandle,
    AudioSourceHandle, ProviderRef,
};
use flight_media::{
    AudioEmitter, AudioListener, AudioStreamNeedsSamplesListener, HostAudioCapabilities,
    HostAudioDeviceCapability, HostAudioMixerCapability, HostAudioStreamCapability,
};

/// Device work only the host's owning thread can do, in request order.
pub enum SoftwareAudioCommand {
    Destroy(AudioDeviceHandle),
    Open(AudioDeviceHandle, f32),
    Resume(AudioDeviceHandle),
    Suspend(AudioDeviceHandle),
}

struct AudioBufferState {
    channels: Vec<Vec<f32>>,
    device: AudioDeviceHandle,
    length: usize,
    sample_rate: f32,
}

struct AudioEffectSlot {
    kind: String,
    descriptor: std::any::TypeId,
    // Identity only. A retired factory can release its captures while its processors live on.
    factory: Weak<<SoftwareAudioEffectProcessorFactory as std::ops::Deref>::Target>,
    // Retain a declined slot so it cannot force adjacent processors to rebuild on every set.
    processor: Option<Box<dyn SoftwareAudioEffectProcessor>>,
    sample_rate: f32,
}

struct AudioBusState {
    fade: Option<AudioFade>,
    gain: f32,
    pan: f32,
    /// The ordered effect chain, run before the bus's gain and pan.
    effects: Vec<AudioEffectSlot>,
    /// The bus this one feeds, or `None` for the graph's master.
    parent: Option<i32>,
    /// Post-fader copies of the bus's output into other buses, as (bus, gain).
    sends: Vec<(i32, f32)>,
}

#[derive(Clone, Copy)]
struct AudioFade {
    end_frame: u64,
    from: f32,
    start_frame: u64,
    to: f32,
}

struct AudioDeviceState {
    rendered_frames: u64,
    sample_rate: f32,
    status: SoftwareAudioDeviceStatus,
    suspended: bool,
}

#[derive(Default)]
struct AudioGraphState {
    buffers: BTreeMap<i32, AudioBufferState>,
    buses: BTreeMap<i32, (AudioMixerGraphHandle, AudioBusState)>,
    commands: Vec<SoftwareAudioCommand>,
    devices: BTreeMap<i32, AudioDeviceState>,
    graphs: BTreeMap<i32, (AudioDeviceHandle, f32)>,
    /// Each graph's listener, once it has been given one.
    listeners: BTreeMap<i32, AudioListenerPlacement>,
    pending_callbacks: Vec<(i32, Arc<dyn Fn() + Send + Sync>)>,
    sources: BTreeMap<i32, AudioSourceState>,
}

#[derive(Clone, Copy)]
enum AudioMixDestination {
    Bus(i32),
    Master(i32),
    Output,
    Silent,
}

#[derive(Clone, Copy)]
enum AudioRoute {
    Bus(AudioMixerGraphHandle, AudioBusNodeHandle),
    Default(AudioMixerGraphHandle),
}

struct AudioSourceState {
    buffer: AudioBufferHandle,
    device: AudioDeviceHandle,
    duration_frames: Option<f64>,
    ended: Option<Arc<dyn Fn() + Send + Sync>>,
    /// The ordered effect chain, run on the source's frames before its gain and pan.
    effects: Vec<AudioEffectSlot>,
    gain: f32,
    pan: f32,
    playback_rate: f32,
    playing: bool,
    position: f64,
    route: Option<AudioRoute>,
    sends: Vec<(AudioMixerGraphHandle, AudioBusNodeHandle, f32)>,
    /// The emitter the source is heard as, and the graph whose listener hears it.
    spatial: Option<(AudioMixerGraphHandle, AudioEmitterPlacement)>,
    stream: Option<AudioStreamQueue>,
}

/// Queued interleaved PCM behind a stream source. `cursor` is the fractional frame within the queue
/// the next output frame reads; frames behind it are drained after each mix and counted in `played`.
struct AudioStreamQueue {
    channels: usize,
    cursor: f64,
    needs_samples: Option<AudioStreamNeedsSamples>,
    played: usize,
    sample_rate: f32,
    samples: VecDeque<f32>,
}

/// A stream's refill listener. `armed` drops when the listener is queued for the pump and rises again
/// once queued frames climb above `low_water_length`, so each fall to the mark asks once.
struct AudioStreamNeedsSamples {
    armed: bool,
    listener: AudioStreamNeedsSamplesListener,
    low_water_length: usize,
}

/// Readiness of one logical Flight audio device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoftwareAudioDeviceStatus {
    Failed(String),
    Invalid,
    Pending,
    Ready,
}

/// Buffers, sources, buses and device clocks, mixed in software. It opens no device itself: a host
/// takes its commands, opens native streams, and feeds them from [`mix_software_audio_frames`].
pub struct SoftwareAudioMixer {
    alive: AtomicBool,
    // This mixer's own processor factories by effect kind. A chain is built from them when it is set,
    // so registering or unregistering a kind changes only chains set afterwards.
    effect_processors: RwLock<BTreeMap<String, SoftwareAudioEffectProcessorFactory>>,
    graph: Mutex<AudioGraphState>,
    next_handle: AtomicI32,
    provider: ProviderRef,
}

fn create_audio_buffer(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    channel_count: usize,
    length: usize,
    sample_rate: f32,
    channels: &[flight_entity::Ref<Box<[f32]>>],
) -> AudioBufferHandle {
    if channel_count == 0
        || channel_count > 2
        || channel_count != channels.len()
        || length == 0
        || !sample_rate.is_finite()
        || sample_rate <= 0.0
    {
        return AudioBufferHandle(0);
    }
    let handle = AudioBufferHandle(allocate_audio_handle(state));
    if handle.0 == 0 {
        return handle;
    }
    let data: Vec<Vec<f32>> = channels
        .iter()
        .map(|channel| {
            channel
                .read()
                .unwrap()
                .iter()
                .copied()
                .take(length)
                .collect()
        })
        .collect();
    if data.iter().any(|channel| channel.len() < length) {
        return AudioBufferHandle(0);
    }
    let mut audio = state.graph.lock().unwrap();
    if !audio.devices.contains_key(&device.0) {
        return AudioBufferHandle(0);
    }
    audio.buffers.insert(
        handle.0,
        AudioBufferState {
            channels: data,
            device,
            length,
            sample_rate,
        },
    );
    return handle;
}

fn create_audio_bus(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    gain: f32,
    pan: f32,
) -> AudioBusNodeHandle {
    let handle = AudioBusNodeHandle(allocate_audio_handle(state));
    let mut audio = state.graph.lock().unwrap();
    if handle.0 == 0 || !audio.graphs.contains_key(&graph.0) {
        return AudioBusNodeHandle(0);
    }
    audio.buses.insert(
        handle.0,
        (
            graph,
            AudioBusState {
                fade: None,
                gain: gain.max(0.0),
                pan: pan.clamp(-1.0, 1.0),
                effects: Vec::new(),
                parent: None,
                sends: Vec::new(),
            },
        ),
    );
    return handle;
}

fn create_audio_device(state: &SoftwareAudioMixer, sample_rate: f32) -> AudioDeviceHandle {
    if !sample_rate.is_finite() || sample_rate <= 0.0 {
        return AudioDeviceHandle(0);
    }
    let handle = AudioDeviceHandle(allocate_audio_handle(state));
    if handle.0 == 0 {
        return handle;
    }
    let mut audio = state.graph.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return AudioDeviceHandle(0);
    }
    audio.devices.insert(
        handle.0,
        AudioDeviceState {
            rendered_frames: 0,
            sample_rate,
            status: SoftwareAudioDeviceStatus::Pending,
            suspended: false,
        },
    );
    audio
        .commands
        .push(SoftwareAudioCommand::Open(handle, sample_rate));
    return handle;
}

fn create_audio_graph(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    gain: f32,
) -> AudioMixerGraphHandle {
    let handle = AudioMixerGraphHandle(allocate_audio_handle(state));
    let mut audio = state.graph.lock().unwrap();
    if handle.0 == 0 || !audio.devices.contains_key(&device.0) {
        return AudioMixerGraphHandle(0);
    }
    audio.graphs.insert(handle.0, (device, gain.max(0.0)));
    return handle;
}

fn create_audio_source(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    buffer: AudioBufferHandle,
) -> AudioSourceHandle {
    let handle = AudioSourceHandle(allocate_audio_handle(state));
    let mut audio = state.graph.lock().unwrap();
    let valid = audio.devices.contains_key(&device.0)
        && audio
            .buffers
            .get(&buffer.0)
            .is_some_and(|buffer| buffer.device == device);
    if handle.0 == 0 || !valid {
        return AudioSourceHandle(0);
    }
    audio.sources.insert(
        handle.0,
        AudioSourceState {
            buffer,
            device,
            duration_frames: None,
            ended: None,
            effects: Vec::new(),
            gain: 1.0,
            pan: 0.0,
            playback_rate: 1.0,
            playing: false,
            position: 0.0,
            route: None,
            sends: Vec::new(),
            spatial: None,
            stream: None,
        },
    );
    return handle;
}

fn create_audio_stream_source(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    channels: usize,
    sample_rate: f32,
) -> AudioSourceHandle {
    if channels == 0 || !sample_rate.is_finite() || sample_rate <= 0.0 {
        return AudioSourceHandle(0);
    }
    let handle = AudioSourceHandle(allocate_audio_handle(state));
    let mut audio = state.graph.lock().unwrap();
    if handle.0 == 0 || !audio.devices.contains_key(&device.0) {
        return AudioSourceHandle(0);
    }
    audio.sources.insert(
        handle.0,
        AudioSourceState {
            buffer: AudioBufferHandle(0),
            device,
            duration_frames: None,
            ended: None,
            effects: Vec::new(),
            gain: 1.0,
            pan: 0.0,
            playback_rate: 1.0,
            playing: false,
            position: 0.0,
            route: None,
            sends: Vec::new(),
            spatial: None,
            stream: Some(AudioStreamQueue {
                channels,
                cursor: 0.0,
                needs_samples: None,
                played: 0,
                sample_rate,
                samples: VecDeque::new(),
            }),
        },
    );
    return handle;
}

/// Creates a live mixer whose capabilities carry the host's provider identity.
/// The four built-ins can be replaced or removed independently on this mixer.
pub fn create_software_audio_mixer(provider: &ProviderRef) -> Arc<SoftwareAudioMixer> {
    let mut effect_processors = BTreeMap::<String, SoftwareAudioEffectProcessorFactory>::new();
    effect_processors.insert(
        AUDIO_DELAY_EFFECT_KIND.to_string(),
        Arc::new(create_software_audio_delay_effect_processor),
    );
    effect_processors.insert(
        AUDIO_FILTER_EFFECT_KIND.to_string(),
        Arc::new(create_software_audio_filter_effect_processor),
    );
    effect_processors.insert(
        AUDIO_COMPRESSOR_EFFECT_KIND.to_string(),
        Arc::new(create_software_audio_compressor_effect_processor),
    );
    effect_processors.insert(
        AUDIO_REVERB_EFFECT_KIND.to_string(),
        Arc::new(create_software_audio_reverb_effect_processor),
    );
    return Arc::new(SoftwareAudioMixer {
        alive: AtomicBool::new(true),
        effect_processors: RwLock::new(effect_processors),
        graph: Mutex::new(AudioGraphState::default()),
        next_handle: AtomicI32::new(1),
        provider: provider.clone(),
    });
}

/// Builds the device, mixer and stream capabilities backed by `state`. They fail closed once it is
/// disposed.
pub fn create_software_audio_mixer_capabilities(
    state: &Arc<SoftwareAudioMixer>,
) -> HostAudioCapabilities {
    let create_buffer_state = state.clone();
    let create_device_state = state.clone();
    let create_source_state = state.clone();
    let destroy_buffer_state = state.clone();
    let destroy_device_state = state.clone();
    let destroy_source_state = state.clone();
    let time_state = state.clone();
    let ended_state = state.clone();
    let resume_state = state.clone();
    let gain_state = state.clone();
    let pan_state = state.clone();
    let rate_state = state.clone();
    let start_state = state.clone();
    let stop_state = state.clone();
    let create_graph_state = state.clone();
    let destroy_graph_state = state.clone();
    let create_bus_state = state.clone();
    let destroy_bus_state = state.clone();
    let bus_gain_state = state.clone();
    let bus_pan_state = state.clone();
    let fade_bus_state = state.clone();
    let master_state = state.clone();
    let route_bus_state = state.clone();
    let unroute_state = state.clone();
    let route_default_state = state.clone();
    let parent_state = state.clone();
    let effects_state = state.clone();
    let send_state = state.clone();
    let source_send_state = state.clone();
    let source_effects_state = state.clone();
    let listener_state = state.clone();
    let emitter_state = state.clone();
    let create_stream_state = state.clone();
    let pending_state = state.clone();
    let position_state = state.clone();
    let queue_state = state.clone();
    let suspend_state = state.clone();
    let needs_samples_state = state.clone();
    return HostAudioCapabilities {
        codec: None,
        device: Some(HostAudioDeviceCapability {
            provider: state.provider.clone(),
            create_buffer: Arc::new(
                move |device, channel_count, length, sample_rate, channels| {
                    create_audio_buffer(
                        &create_buffer_state,
                        device,
                        channel_count,
                        length,
                        sample_rate,
                        channels,
                    )
                },
            ),
            create_device: Arc::new(move |sample_rate| {
                create_audio_device(&create_device_state, sample_rate)
            }),
            create_source: Arc::new(move |device, buffer| {
                create_audio_source(&create_source_state, device, buffer)
            }),
            destroy_buffer: Arc::new(move |buffer| {
                destroy_buffer_state
                    .graph
                    .lock()
                    .unwrap()
                    .buffers
                    .remove(&buffer.0);
            }),
            destroy_device: Arc::new(move |device| {
                destroy_audio_device(&destroy_device_state, device);
            }),
            destroy_source: Arc::new(move |source| {
                let mut audio = destroy_source_state.graph.lock().unwrap();
                audio.sources.remove(&source.0);
                audio.pending_callbacks.retain(|(id, _)| *id != source.0);
            }),
            fade_source_gain: None,
            get_device_time: Arc::new(move |device| audio_device_time(&time_state, device)),
            on_source_ended: Arc::new(move |source, listener| {
                if let Some(source) = ended_state.graph.lock().unwrap().sources.get_mut(&source.0) {
                    source.ended = listener;
                }
            }),
            resume_device: Arc::new(move |device| {
                set_audio_device_suspended(&resume_state, device, false);
            }),
            set_source_gain: Arc::new(move |source, gain| {
                if let Some(source) = gain_state.graph.lock().unwrap().sources.get_mut(&source.0) {
                    source.gain = gain.max(0.0);
                }
            }),
            set_source_pan: Arc::new(move |source, pan| {
                if let Some(source) = pan_state.graph.lock().unwrap().sources.get_mut(&source.0) {
                    source.pan = pan.clamp(-1.0, 1.0);
                }
            }),
            set_source_playback_rate: Arc::new(move |source, rate| {
                if let Some(source) = rate_state.graph.lock().unwrap().sources.get_mut(&source.0) {
                    source.playback_rate = rate.max(0.0);
                }
            }),
            start_source: Arc::new(move |source, offset, duration| {
                start_audio_source(&start_state, source, offset, duration);
            }),
            stop_source: Arc::new(move |source| {
                if let Some(source) = stop_state.graph.lock().unwrap().sources.get_mut(&source.0) {
                    source.playing = false;
                }
            }),
            suspend_device: Some(Arc::new(move |device| {
                set_audio_device_suspended(&suspend_state, device, true);
            })),
            set_source_effects: Some(Arc::new(move |source, effects| {
                return set_audio_source_effects(&source_effects_state, source, effects);
            })),
            is_source_effect_kind_supported: Some(Arc::new({
                let state = state.clone();
                move |kind: &str| is_software_audio_effect_kind_registered(&state, kind)
            })),
        }),
        mixer: Some(HostAudioMixerCapability {
            provider: state.provider.clone(),
            create_mixer_graph: Arc::new(move |device, gain| {
                create_audio_graph(&create_graph_state, device, gain)
            }),
            destroy_mixer_graph: Arc::new(move |graph| {
                destroy_audio_graph(&destroy_graph_state, graph);
            }),
            create_bus_node: Arc::new(move |graph, gain, pan| {
                create_audio_bus(&create_bus_state, graph, gain, pan)
            }),
            destroy_bus_node: Arc::new(move |graph, bus| {
                destroy_audio_bus(&destroy_bus_state, graph, bus);
            }),
            set_bus_node_gain: Arc::new(move |graph, bus, gain| {
                set_audio_bus_gain(&bus_gain_state, graph, bus, gain);
            }),
            set_bus_node_pan: Arc::new(move |graph, bus, pan| {
                set_audio_bus_pan(&bus_pan_state, graph, bus, pan);
            }),
            fade_bus_node_gain: Arc::new(move |graph, bus, gain, duration| {
                fade_audio_bus_gain(&fade_bus_state, graph, bus, gain, duration);
            }),
            set_master_gain: Arc::new(move |graph, gain| {
                if let Some((_, master)) =
                    master_state.graph.lock().unwrap().graphs.get_mut(&graph.0)
                {
                    *master = gain.max(0.0);
                }
            }),
            route_source_to_bus: Arc::new(move |graph, source, bus| {
                set_audio_route(&route_bus_state, graph, source, Some(bus));
            }),
            unroute_source: Arc::new(move |graph, source| {
                let mut audio = unroute_state.graph.lock().unwrap();
                if let Some(source) = audio.sources.get_mut(&source.0)
                    && matches!(source.route, Some(AudioRoute::Bus(route, _) | AudioRoute::Default(route)) if route == graph)
                {
                    source.route = None;
                }
            }),
            route_source_to_default: Arc::new(move |graph, source| {
                set_audio_route(&route_default_state, graph, source, None);
            }),
            set_bus_node_effects: Some(Arc::new(move |graph, bus, effects| {
                return set_audio_bus_effects(&effects_state, graph, bus, effects);
            })),
            is_effect_kind_supported: Some(Arc::new({
                let state = state.clone();
                move |kind: &str| is_software_audio_effect_kind_registered(&state, kind)
            })),
            set_bus_node_parent: Some(Arc::new(move |graph, bus, parent| {
                return set_audio_bus_parent(&parent_state, graph, bus, parent);
            })),
            set_bus_node_send: Some(Arc::new(move |graph, bus, target, gain| {
                return set_audio_bus_send(&send_state, graph, bus, target, gain);
            })),
            set_graph_listener: Some(Arc::new(move |graph, listener| {
                return set_audio_graph_listener(&listener_state, graph, listener);
            })),
            set_source_emitter: Some(Arc::new(move |graph, source, emitter| {
                return set_audio_source_emitter(&emitter_state, graph, source, emitter);
            })),
            update_mixer_graph: None,
            set_source_send: Some(Arc::new(move |graph, source, target, gain| {
                set_audio_source_send(&source_send_state, graph, source, target, gain)
            })),
        }),
        stream: Some(HostAudioStreamCapability {
            provider: state.provider.clone(),
            create_stream_source: Arc::new(move |device, channels, sample_rate| {
                create_audio_stream_source(&create_stream_state, device, channels, sample_rate)
            }),
            get_stream_pending_length: Arc::new(move |source| {
                let audio = pending_state.graph.lock().unwrap();
                return audio
                    .sources
                    .get(&source.0)
                    .and_then(|source| source.stream.as_ref())
                    .map_or(0, get_audio_stream_pending_frames);
            }),
            on_stream_needs_samples: Some(Arc::new(move |source, low_water_length, listener| {
                let mut audio = needs_samples_state.graph.lock().unwrap();
                if let Some(stream) = audio
                    .sources
                    .get_mut(&source.0)
                    .and_then(|source| source.stream.as_mut())
                {
                    stream.needs_samples = listener.map(|listener| AudioStreamNeedsSamples {
                        armed: true,
                        listener,
                        low_water_length,
                    });
                }
                // A stream source never ends, so any callback it has pending is its old refill.
                audio.pending_callbacks.retain(|(id, _)| *id != source.0);
            })),
            get_stream_position: Arc::new(move |source| {
                let audio = position_state.graph.lock().unwrap();
                return audio
                    .sources
                    .get(&source.0)
                    .and_then(|source| source.stream.as_ref())
                    .map_or(0, |stream| stream.played);
            }),
            queue_stream_samples: Arc::new(move |source, samples| {
                return queue_audio_stream_samples(&queue_state, source, samples);
            }),
        }),
    };
}

fn allocate_audio_handle(state: &SoftwareAudioMixer) -> i32 {
    if !state.alive.load(Ordering::Acquire) {
        return 0;
    }
    return state
        .next_handle
        .try_update(Ordering::AcqRel, Ordering::Acquire, |current| {
            Some(if current == i32::MAX { 1 } else { current + 1 })
        })
        .unwrap_or(0)
        .max(1);
}

fn audio_device_time(state: &SoftwareAudioMixer, device: AudioDeviceHandle) -> f64 {
    let audio = state.graph.lock().unwrap();
    let Some(device) = audio.devices.get(&device.0) else {
        return 0.0;
    };
    return device.rendered_frames as f64 / f64::from(device.sample_rate.max(1.0));
}

fn audio_fade_gain(fade: AudioFade, frame: u64) -> f32 {
    if frame >= fade.end_frame || fade.end_frame <= fade.start_frame {
        return fade.to;
    }
    let elapsed = frame.saturating_sub(fade.start_frame) as f32;
    let duration = fade.end_frame.saturating_sub(fade.start_frame) as f32;
    return fade.from + (fade.to - fade.from) * (elapsed / duration);
}

// Take descriptor locks before the graph lock, once per distinct handle even when a chain
// repeats it. Registry changes take effect on the next set, never halfway through a block.
fn set_software_audio_effect_chain(
    state: &SoftwareAudioMixer,
    effects: &[AudioEffectRef],
    sample_rate: f32,
    select: impl Fn(&mut AudioGraphState) -> Option<&mut Vec<AudioEffectSlot>>,
) -> bool {
    let mut descriptors = BTreeMap::new();
    for effect in effects {
        descriptors
            .entry(Arc::as_ptr(effect).cast::<()>())
            .or_insert_with(|| effect.read().unwrap());
    }
    let requested: Vec<_> = {
        let registry = state.effect_processors.read().unwrap();
        effects
            .iter()
            .filter_map(|handle| {
                let effect = &*descriptors[&Arc::as_ptr(handle).cast::<()>()];
                let kind = &effect.audio_effect_fields().kind;
                Some((effect, kind, registry.get(kind)?.clone()))
            })
            .collect()
    };
    {
        let mut audio = state.graph.lock().unwrap();
        let Some(chain) = select(&mut audio) else {
            return false;
        };
        // Check every slot before changing any of them. A replaced factory, descriptor type
        // or device rate invalidates the state that was prepared for the old configuration.
        if chain.len() == requested.len()
            && chain
                .iter()
                .zip(&requested)
                .all(|(slot, (effect, kind, factory))| {
                    slot.kind == **kind
                        && slot.descriptor == (*effect).type_id()
                        && slot.sample_rate == sample_rate
                        && slot.factory.ptr_eq(&Arc::downgrade(factory))
                })
        {
            for (slot, (effect, _, _)) in chain.iter_mut().zip(&requested) {
                if let Some(processor) = &mut slot.processor {
                    processor.update(*effect, sample_rate);
                }
            }
            return true;
        }
    }

    // Factories and retired processors may allocate or run user destructors. Keep both
    // outside the graph lock and publish a complete replacement in one swap.
    let mut replacement = requested
        .into_iter()
        .map(|(effect, kind, factory)| AudioEffectSlot {
            kind: kind.clone(),
            descriptor: effect.type_id(),
            factory: Arc::downgrade(&factory),
            processor: factory(effect, sample_rate),
            sample_rate,
        })
        .collect();
    let mut audio = state.graph.lock().unwrap();
    let Some(chain) = select(&mut audio) else {
        return false;
    };
    std::mem::swap(chain, &mut replacement);
    return true;
}

fn destroy_audio_bus(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
) {
    let mut audio = state.graph.lock().unwrap();
    if audio
        .buses
        .get(&bus.0)
        .is_some_and(|(owner, _)| *owner == graph)
    {
        audio.buses.remove(&bus.0);
        for (_, child) in audio.buses.values_mut() {
            if child.parent == Some(bus.0) {
                child.parent = None;
            }
            child.sends.retain(|(target, _)| *target != bus.0);
        }
        for source in audio.sources.values_mut() {
            source.sends.retain(|(_, target, _)| *target != bus);
            if matches!(source.route, Some(AudioRoute::Bus(owner, node)) if owner == graph && node == bus)
            {
                source.route = None;
            }
        }
    }
}

fn destroy_audio_device(state: &SoftwareAudioMixer, device: AudioDeviceHandle) {
    let mut audio = state.graph.lock().unwrap();
    if audio.devices.remove(&device.0).is_none() {
        return;
    }
    audio.buffers.retain(|_, buffer| buffer.device != device);
    audio.sources.retain(|_, source| source.device != device);
    let graphs: Vec<i32> = audio
        .graphs
        .iter()
        .filter_map(|(handle, (owner, _))| (*owner == device).then_some(*handle))
        .collect();
    for graph in graphs {
        audio.graphs.remove(&graph);
        audio.buses.retain(|_, (owner, _)| owner.0 != graph);
    }
    let mut pending = std::mem::take(&mut audio.pending_callbacks);
    pending.retain(|(source, _)| audio.sources.contains_key(source));
    audio.pending_callbacks = pending;
    audio.commands.push(SoftwareAudioCommand::Destroy(device));
}

fn destroy_audio_graph(state: &SoftwareAudioMixer, graph: AudioMixerGraphHandle) {
    let mut audio = state.graph.lock().unwrap();
    if audio.graphs.remove(&graph.0).is_none() {
        return;
    }
    audio.buses.retain(|_, (owner, _)| *owner != graph);
    audio.listeners.remove(&graph.0);
    for source in audio.sources.values_mut() {
        source.sends.retain(|(owner, _, _)| *owner != graph);
        if source.spatial.is_some_and(|(owner, _)| owner == graph) {
            source.spatial = None;
        }
        if matches!(source.route, Some(AudioRoute::Bus(owner, _) | AudioRoute::Default(owner)) if owner == graph)
        {
            source.route = None;
        }
    }
}

pub fn dispatch_software_audio_mixer_callbacks(state: &SoftwareAudioMixer) {
    let callbacks = std::mem::take(&mut state.graph.lock().unwrap().pending_callbacks);
    for (source, callback) in callbacks {
        // An earlier listener may have destroyed this source.
        let live = state.graph.lock().unwrap().sources.contains_key(&source);
        if live {
            callback();
        }
    }
}

/// Releases everything the mixer holds. Retained capabilities and native callbacks then fail closed.
pub fn dispose_software_audio_mixer(state: &SoftwareAudioMixer) {
    state.alive.store(false, Ordering::Release);
    *state.graph.lock().unwrap() = AudioGraphState::default();
}

fn fade_audio_bus_gain(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    gain: f32,
    duration_ms: f32,
) {
    let mut audio = state.graph.lock().unwrap();
    let Some((device, _)) = audio.graphs.get(&graph.0).copied() else {
        return;
    };
    let Some(device) = audio.devices.get(&device.0) else {
        return;
    };
    let start_frame = device.rendered_frames;
    let duration_frames = if duration_ms.is_finite() && duration_ms > 0.0 {
        (duration_ms / 1_000.0 * device.sample_rate).ceil() as u64
    } else {
        0
    };
    let Some((owner, bus)) = audio.buses.get_mut(&bus.0) else {
        return;
    };
    if *owner != graph {
        return;
    }
    let target = gain.max(0.0);
    if duration_frames == 0 {
        bus.gain = target;
        bus.fade = None;
        return;
    }
    let from = bus
        .fade
        .map_or(bus.gain, |fade| audio_fade_gain(fade, start_frame));
    bus.fade = Some(AudioFade {
        end_frame: start_frame.saturating_add(duration_frames),
        from,
        start_frame,
        to: target,
    });
}

/// Returns a device's readiness, or `Invalid` for a handle that names no live device.
// How many buses lie between `bus` and its graph's master along its longest path through parents and
// sends; a bus always has a higher level than every bus it feeds, so running buses from the highest level
// down gives each one all its inputs. The routing setters keep the buses free of cycles.
fn get_audio_bus_level(
    audio: &AudioGraphState,
    bus: i32,
    levels: &mut BTreeMap<i32, usize>,
) -> usize {
    if let Some(level) = levels.get(&bus) {
        return *level;
    }
    let Some((_, state)) = audio.buses.get(&bus) else {
        return 0;
    };
    let level = state
        .parent
        .iter()
        .chain(state.sends.iter().map(|(target, _)| target))
        .map(|output| get_audio_bus_level(audio, *output, levels) + 1)
        .max()
        .unwrap_or(0);
    levels.insert(bus, level);
    return level;
}

/// Renders the next frames of `device` into `out`, interleaved stereo, and advances its clock. `out` is
/// silent when the device or the mixer is gone. A native audio callback calls this on its own thread.
/// Where a source's frames go this mix: its bus, its graph's master, straight out when unrouted, or
/// nowhere when its route names a stale or foreign graph or bus.
fn get_audio_mix_destination(
    audio: &AudioGraphState,
    device: AudioDeviceHandle,
    route: Option<AudioRoute>,
) -> AudioMixDestination {
    let owned = |graph: AudioMixerGraphHandle| {
        audio
            .graphs
            .get(&graph.0)
            .is_some_and(|(owner, _)| *owner == device)
    };
    return match route {
        None => AudioMixDestination::Output,
        Some(AudioRoute::Default(graph)) if owned(graph) => AudioMixDestination::Master(graph.0),
        Some(AudioRoute::Bus(graph, bus))
            if owned(graph)
                && audio
                    .buses
                    .get(&bus.0)
                    .is_some_and(|(owner, _)| *owner == graph) =>
        {
            AudioMixDestination::Bus(bus.0)
        }
        Some(_) => AudioMixDestination::Silent,
    };
}

fn get_audio_stream_pending_frames(stream: &AudioStreamQueue) -> usize {
    return (stream.samples.len() / stream.channels).saturating_sub(stream.cursor.floor() as usize);
}

pub fn get_software_audio_device_status(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
) -> SoftwareAudioDeviceStatus {
    return state
        .graph
        .lock()
        .unwrap()
        .devices
        .get(&device.0)
        .map_or(SoftwareAudioDeviceStatus::Invalid, |device| {
            device.status.clone()
        });
}

/// Runs every bus of `device`'s graphs, each after every bus that feeds it as a child or through a send:
/// its effect chain, then its gain (fading per frame) and pan, copied at each send's gain into the send's
/// bus and then into its parent bus or its graph's master. Buses with no input this mix still run, so a
/// delay's repeats ring out.
// Whether `from` reaches `to` by following parents and sends; a bus reaches itself.
fn is_audio_bus_feeding(audio: &AudioGraphState, from: i32, to: i32) -> bool {
    let mut pending = vec![from];
    let mut seen = Vec::new();
    while let Some(id) = pending.pop() {
        if id == to {
            return true;
        }
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if let Some((_, state)) = audio.buses.get(&id) {
            pending.extend(state.parent);
            pending.extend(state.sends.iter().map(|(target, _)| *target));
        }
    }
    return false;
}

/// Runs the completion listeners of sources that ended, and the refill listeners of streams that fell
/// to their low-water length, since the last call. Hosts call this from their pump, so listeners never
/// run on the audio thread.
/// Whether `state` has a processor factory for effects of `kind`, so a chain it builds keeps them.
pub fn is_software_audio_effect_kind_registered(state: &SoftwareAudioMixer, kind: &str) -> bool {
    return state.effect_processors.read().unwrap().contains_key(kind);
}

fn mix_audio_buses(
    audio: &mut AudioGraphState,
    device: AudioDeviceHandle,
    rendered_start: u64,
    frame_count: usize,
    bus_buffers: &mut BTreeMap<i32, Vec<f32>>,
    master_buffers: &mut BTreeMap<i32, Vec<f32>>,
) {
    let length = frame_count * 2;
    let mut levels = BTreeMap::new();
    let mut order: Vec<(usize, i32)> = audio
        .buses
        .iter()
        .filter(|(_, (graph, _))| {
            audio
                .graphs
                .get(&graph.0)
                .is_some_and(|(owner, _)| *owner == device)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<i32>>()
        .into_iter()
        .map(|id| (get_audio_bus_level(audio, id, &mut levels), id))
        .collect();
    order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, id) in order {
        let Some((graph, bus)) = audio.buses.get_mut(&id) else {
            continue;
        };
        let mut buffer = bus_buffers.remove(&id).unwrap_or_else(|| vec![0.0; length]);
        for effect in &mut bus.effects {
            if let Some(processor) = &mut effect.processor {
                processor.process(&mut buffer);
            }
        }
        let pan = bus.pan.clamp(-1.0, 1.0);
        for (frame, pair) in buffer.chunks_exact_mut(2).enumerate() {
            let at = rendered_start.saturating_add(frame as u64);
            let gain = bus.fade.map_or(bus.gain, |fade| audio_fade_gain(fade, at));
            pair[0] *= gain * if pan > 0.0 { 1.0 - pan } else { 1.0 };
            pair[1] *= gain * if pan < 0.0 { 1.0 + pan } else { 1.0 };
        }
        for (send, send_gain) in &bus.sends {
            let target = bus_buffers
                .entry(*send)
                .or_insert_with(|| vec![0.0; length]);
            for (sum, sample) in target.iter_mut().zip(&buffer) {
                *sum += sample * send_gain;
            }
        }
        let target = match bus.parent {
            Some(parent) => bus_buffers
                .entry(parent)
                .or_insert_with(|| vec![0.0; length]),
            None => master_buffers
                .entry(graph.0)
                .or_insert_with(|| vec![0.0; length]),
        };
        for (sum, sample) in target.iter_mut().zip(buffer) {
            *sum += sample;
        }
    }
}

pub fn mix_software_audio_frames(
    out: &mut [f32],
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
) {
    out.fill(0.0);
    let frame_count = out.len() / 2;
    if !state.alive.load(Ordering::Acquire) {
        return;
    }
    let mut due = Vec::new();
    {
        let mut audio = state.graph.lock().unwrap();
        let Some(device_state) = audio.devices.get(&device.0) else {
            return;
        };
        if device_state.suspended {
            return;
        }
        let output_rate = device_state.sample_rate.max(1.0);
        let rendered_start = device_state.rendered_frames;
        let source_ids: Vec<i32> = audio
            .sources
            .iter()
            .filter_map(|(id, source)| (source.device == device && source.playing).then_some(*id))
            .collect();
        // Each bus and graph master sums its inputs here before its own stage runs.
        let mut bus_buffers: BTreeMap<i32, Vec<f32>> = BTreeMap::new();
        let mut master_buffers: BTreeMap<i32, Vec<f32>> = BTreeMap::new();
        let mut silent = vec![0.0; frame_count * 2];
        for source_id in source_ids {
            let Some(mut source) = audio.sources.remove(&source_id) else {
                continue;
            };
            let buffer = if source.stream.is_some() {
                None
            } else if let Some(buffer) = audio.buffers.get(&source.buffer.0) {
                Some(buffer)
            } else {
                source.playing = false;
                audio.sources.insert(source_id, source);
                continue;
            };
            let destination = get_audio_mix_destination(&audio, device, source.route);
            let pan = source.pan.clamp(-1.0, 1.0);
            let source_rate = match (&source.stream, buffer) {
                (Some(stream), _) => stream.sample_rate,
                (None, Some(buffer)) => buffer.sample_rate,
                (None, None) => output_rate,
            };
            let step = f64::from(source_rate / output_rate * source.playback_rate);
            let end = buffer.map_or(f64::INFINITY, |buffer| {
                source
                    .duration_frames
                    .unwrap_or(buffer.length as f64)
                    .min(buffer.length as f64)
            });
            let target: &mut [f32] = match destination {
                AudioMixDestination::Bus(bus) => bus_buffers
                    .entry(bus)
                    .or_insert_with(|| vec![0.0; frame_count * 2]),
                AudioMixDestination::Master(graph) => master_buffers
                    .entry(graph)
                    .or_insert_with(|| vec![0.0; frame_count * 2]),
                AudioMixDestination::Output => &mut *out,
                AudioMixDestination::Silent => &mut silent,
            };
            let left_gain = source.gain * if pan > 0.0 { 1.0 - pan } else { 1.0 };
            let right_gain = source.gain * if pan < 0.0 { 1.0 + pan } else { 1.0 };
            // A positioned source is placed after its own gain and pan, from where it stood when this
            // mix began.
            let spatial = source.spatial.map(|(graph, emitter)| {
                let listener = audio
                    .listeners
                    .get(&graph.0)
                    .copied()
                    .unwrap_or_else(get_default_audio_listener_placement);
                compute_audio_spatial_gains(&listener, &emitter)
            });
            // The source's own frames, before its chain, gain and pan.
            let mut frames = vec![0.0; frame_count * 2];
            for frame in 0..frame_count {
                let (left, right) = if let Some(stream) = source.stream.as_ref() {
                    // A dry queue renders silence for the rest of this mix; the cursor waits for the
                    // next queued frame instead of skipping past it.
                    let index = stream.cursor.floor() as usize;
                    if index >= stream.samples.len() / stream.channels {
                        break;
                    }
                    let base = index * stream.channels;
                    let left = stream.samples[base];
                    let right = if stream.channels > 1 {
                        stream.samples[base + 1]
                    } else {
                        left
                    };
                    (left, right)
                } else {
                    let Some(buffer) = buffer else {
                        break;
                    };
                    let index = source.position.floor() as usize;
                    if source.position >= end || index >= buffer.length {
                        source.playing = false;
                        break;
                    }
                    let left = buffer.channels[0][index];
                    let right = buffer
                        .channels
                        .get(1)
                        .map_or(left, |channel| channel[index]);
                    (left, right)
                };
                frames[frame * 2] = left;
                frames[frame * 2 + 1] = right;
                match source.stream.as_mut() {
                    Some(stream) => stream.cursor += step,
                    None => source.position += step,
                }
            }
            for effect in &mut source.effects {
                if let Some(processor) = &mut effect.processor {
                    processor.process(&mut frames);
                }
            }
            for (frame, pair) in frames.chunks_exact_mut(2).enumerate() {
                let (left, right) = (pair[0] * left_gain, pair[1] * right_gain);
                let (left, right) = match spatial {
                    Some(gains) => apply_audio_spatial_gains(gains, left, right),
                    None => (left, right),
                };
                pair[0] = left;
                pair[1] = right;
                target[frame * 2] += left;
                target[frame * 2 + 1] += right;
            }
            // Reuse the post-fader voice and the same bus accumulator as the dry route.
            for (_, bus, gain) in &source.sends {
                let aux = bus_buffers
                    .entry(bus.0)
                    .or_insert_with(|| vec![0.0; frames.len()]);
                for (sum, sample) in aux.iter_mut().zip(&frames) {
                    *sum += *sample * *gain;
                }
            }
            if let Some(stream) = source.stream.as_mut() {
                let queued = stream.samples.len() / stream.channels;
                let played = (stream.cursor.floor() as usize).min(queued);
                stream.samples.drain(..played * stream.channels);
                stream.cursor -= played as f64;
                stream.played = stream.played.saturating_add(played);
                let pending = get_audio_stream_pending_frames(stream);
                if let Some(needs_samples) = stream.needs_samples.as_mut()
                    && needs_samples.armed
                    && pending <= needs_samples.low_water_length
                {
                    needs_samples.armed = false;
                    due.push((source_id, needs_samples.listener.clone()));
                }
            } else if source.position >= end {
                source.playing = false;
            }
            if !source.playing
                && let Some(listener) = source.ended.take()
            {
                due.push((source_id, listener));
            }
            audio.sources.insert(source_id, source);
        }
        mix_audio_buses(
            &mut audio,
            device,
            rendered_start,
            frame_count,
            &mut bus_buffers,
            &mut master_buffers,
        );
        for (graph, buffer) in master_buffers {
            let gain = audio.graphs.get(&graph).map_or(0.0, |(_, gain)| *gain);
            for (sample, master) in out.iter_mut().zip(buffer) {
                *sample += master * gain;
            }
        }
        for sample in out.iter_mut() {
            *sample = sample.clamp(-1.0, 1.0);
        }
        if let Some(device) = audio.devices.get_mut(&device.0) {
            device.rendered_frames = device.rendered_frames.saturating_add(frame_count as u64);
        }
        let rendered_end = rendered_start.saturating_add(frame_count as u64);
        let device_graphs: Vec<_> = audio
            .graphs
            .iter()
            .filter_map(|(handle, (owner, _))| (*owner == device).then_some(*handle))
            .collect();
        for (graph, bus) in audio.buses.values_mut() {
            if device_graphs.contains(&graph.0)
                && let Some(fade) = bus.fade
                && rendered_end >= fade.end_frame
            {
                bus.gain = fade.to;
                bus.fade = None;
            }
        }
        audio.pending_callbacks.extend(due);
    }
}

fn queue_audio_stream_samples(
    state: &SoftwareAudioMixer,
    source: AudioSourceHandle,
    samples: &[f32],
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    let Some(stream) = audio
        .sources
        .get_mut(&source.0)
        .and_then(|source| source.stream.as_mut())
    else {
        return false;
    };
    // Only whole interleaved frames are accepted, so the queue never holds a split frame.
    if samples.len() % stream.channels != 0 {
        return false;
    }
    stream.samples.extend(samples.iter().copied());
    let pending = get_audio_stream_pending_frames(stream);
    if let Some(needs_samples) = stream.needs_samples.as_mut()
        && pending > needs_samples.low_water_length
    {
        needs_samples.armed = true;
    }
    return true;
}

/// Registers `factory` as `state`'s processor for effects of `kind`, replacing any it had, or
/// unregisters the kind with `None`. The registry belongs to this mixer alone. Chains already set keep
/// the processors they were built with; chains set afterwards use the new factory, and leave the kind
/// out when it is unregistered. A vendor kind (for example `"acme.chorus"`) registers the same way.
pub fn register_software_audio_effect_processor(
    state: &SoftwareAudioMixer,
    kind: &str,
    factory: Option<SoftwareAudioEffectProcessorFactory>,
) {
    let mut processors = state.effect_processors.write().unwrap();
    match factory {
        Some(factory) => {
            processors.insert(kind.to_string(), factory);
        }
        None => {
            processors.remove(kind);
        }
    }
}

// The processors are built at the rate of the device the bus's graph plays on; a kind this mixer has no
// handler for is left out of the chain.
fn set_audio_bus_effects(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    effects: &[AudioEffectRef],
) -> bool {
    let Some(sample_rate) = ({
        let audio = state.graph.lock().unwrap();
        audio
            .graphs
            .get(&graph.0)
            .and_then(|(device, _)| audio.devices.get(&device.0))
            .map(|device| device.sample_rate.max(1.0))
    }) else {
        return false;
    };
    return set_software_audio_effect_chain(state, effects, sample_rate, |audio| {
        audio
            .buses
            .get_mut(&bus.0)
            .filter(|(owner, _)| *owner == graph)
            .map(|(_, bus)| &mut bus.effects)
    });
}

fn set_audio_bus_gain(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    gain: f32,
) {
    if let Some((owner, bus)) = state.graph.lock().unwrap().buses.get_mut(&bus.0)
        && *owner == graph
    {
        bus.fade = None;
        bus.gain = gain.max(0.0);
    }
}

fn set_audio_bus_pan(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    pan: f32,
) {
    if let Some((owner, bus)) = state.graph.lock().unwrap().buses.get_mut(&bus.0)
        && *owner == graph
    {
        bus.pan = pan.clamp(-1.0, 1.0);
    }
}

fn set_audio_bus_parent(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    parent: Option<AudioBusNodeHandle>,
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    let in_graph = |id: i32| {
        audio
            .buses
            .get(&id)
            .is_some_and(|(owner, _)| *owner == graph)
    };
    if !in_graph(bus.0) || parent.is_some_and(|parent| !in_graph(parent.0)) {
        return false;
    }
    // Nothing downstream of the new parent may feed `bus`, or the buses would feed each other.
    if parent.is_some_and(|parent| is_audio_bus_feeding(&audio, parent.0, bus.0)) {
        return false;
    }
    if let Some((_, state)) = audio.buses.get_mut(&bus.0) {
        state.parent = parent.map(|parent| parent.0);
    }
    return true;
}

// A gain of 0 or less, or one that is not finite, removes the send. A send to itself, to a bus of
// another graph, or to a bus that already feeds `bus` is refused.
fn set_audio_bus_send(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    target: AudioBusNodeHandle,
    gain: f32,
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    let in_graph = |id: i32| {
        audio
            .buses
            .get(&id)
            .is_some_and(|(owner, _)| *owner == graph)
    };
    if !in_graph(bus.0) || !in_graph(target.0) {
        return false;
    }
    let removing = !gain.is_finite() || gain <= 0.0;
    if !removing && is_audio_bus_feeding(&audio, target.0, bus.0) {
        return false;
    }
    if let Some((_, state)) = audio.buses.get_mut(&bus.0) {
        state.sends.retain(|(send, _)| *send != target.0);
        if !removing {
            state.sends.push((target.0, gain));
        }
    }
    return true;
}

fn set_audio_device_suspended(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    suspended: bool,
) {
    let mut audio = state.graph.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return;
    }
    let Some(device_state) = audio.devices.get_mut(&device.0) else {
        return;
    };
    device_state.suspended = suspended;
    audio.commands.push(if suspended {
        SoftwareAudioCommand::Suspend(device)
    } else {
        SoftwareAudioCommand::Resume(device)
    });
}

fn set_audio_graph_listener(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    listener: &AudioListener,
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    if !audio.graphs.contains_key(&graph.0) {
        return false;
    }
    audio
        .listeners
        .insert(graph.0, create_audio_listener_placement(listener));
    return true;
}

fn set_audio_route(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    source: AudioSourceHandle,
    bus: Option<AudioBusNodeHandle>,
) {
    let mut audio = state.graph.lock().unwrap();
    let Some((device, _)) = audio.graphs.get(&graph.0).copied() else {
        return;
    };
    if bus.is_some_and(|bus| {
        !audio
            .buses
            .get(&bus.0)
            .is_some_and(|(owner, _)| *owner == graph)
    }) {
        return;
    }
    if let Some(source) = audio.sources.get_mut(&source.0)
        && source.device == device
    {
        source.route = Some(match bus {
            Some(bus) => AudioRoute::Bus(graph, bus),
            None => AudioRoute::Default(graph),
        });
    }
}

// The processors are built at the rate of the source's device; a kind this mixer has no handler for is
// left out of the chain.
fn set_audio_source_effects(
    state: &SoftwareAudioMixer,
    source: AudioSourceHandle,
    effects: &[AudioEffectRef],
) -> bool {
    let Some(sample_rate) = ({
        let audio = state.graph.lock().unwrap();
        audio.sources.get(&source.0).map(|source| {
            audio
                .devices
                .get(&source.device.0)
                .map_or(1.0, |device| device.sample_rate.max(1.0))
        })
    }) else {
        return false;
    };
    return set_software_audio_effect_chain(state, effects, sample_rate, |audio| {
        audio
            .sources
            .get_mut(&source.0)
            .map(|source| &mut source.effects)
    });
}

// Only buses on the source device can receive a copy.
fn set_audio_source_send(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    source: AudioSourceHandle,
    target: AudioBusNodeHandle,
    gain: f32,
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    let Some(&(device, _)) = audio.graphs.get(&graph.0) else {
        return false;
    };
    if !audio
        .buses
        .get(&target.0)
        .is_some_and(|(owner, _)| *owner == graph)
    {
        return false;
    }
    let Some(voice) = audio
        .sources
        .get_mut(&source.0)
        .filter(|s| s.device == device)
    else {
        return false;
    };
    voice.sends.retain(|(_, bus, _)| *bus != target);
    if gain.is_finite() && gain > 0.0 {
        voice.sends.push((graph, target, gain));
    }
    return true;
}

fn set_audio_source_emitter(
    state: &SoftwareAudioMixer,
    graph: AudioMixerGraphHandle,
    source: AudioSourceHandle,
    emitter: Option<&AudioEmitter>,
) -> bool {
    let mut audio = state.graph.lock().unwrap();
    let Some(device) = audio.graphs.get(&graph.0).map(|(device, _)| *device) else {
        return false;
    };
    let Some(source) = audio
        .sources
        .get_mut(&source.0)
        .filter(|source| source.device == device)
    else {
        return false;
    };
    source.spatial = emitter.map(|emitter| (graph, create_audio_emitter_placement(emitter)));
    return true;
}

/// Adopts the rate a native stream actually opened at, when it is not the requested one. Call it before
/// the stream starts: the device clock and any fade count frames at this rate.
pub fn set_software_audio_device_sample_rate(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    sample_rate: f32,
) {
    if let Some(device) = state.graph.lock().unwrap().devices.get_mut(&device.0) {
        device.sample_rate = sample_rate;
    }
}

/// Records the outcome of opening or running a device's native stream.
pub fn set_software_audio_device_status(
    state: &SoftwareAudioMixer,
    device: AudioDeviceHandle,
    status: SoftwareAudioDeviceStatus,
) {
    if let Some(device) = state.graph.lock().unwrap().devices.get_mut(&device.0) {
        device.status = status;
    }
}

fn start_audio_source(
    state: &SoftwareAudioMixer,
    source: AudioSourceHandle,
    offset_seconds: f64,
    duration_seconds: f64,
) {
    let mut audio = state.graph.lock().unwrap();
    if let Some(stream_source) = audio.sources.get_mut(&source.0)
        && stream_source.stream.is_some()
    {
        // A stream plays from its queue head; offset and duration name no position in it.
        stream_source.playing = true;
        return;
    }
    let Some(buffer_handle) = audio.sources.get(&source.0).map(|source| source.buffer) else {
        return;
    };
    let Some(sample_rate) = audio
        .buffers
        .get(&buffer_handle.0)
        .map(|buffer| buffer.sample_rate)
    else {
        return;
    };
    if let Some(source) = audio.sources.get_mut(&source.0) {
        source.position = offset_seconds.max(0.0) * f64::from(sample_rate);
        source.duration_frames = (duration_seconds > 0.0)
            .then_some(source.position + duration_seconds * f64::from(sample_rate));
        source.playing = true;
    }
}

/// Takes the pending device work, oldest first.
pub fn take_software_audio_mixer_commands(state: &SoftwareAudioMixer) -> Vec<SoftwareAudioCommand> {
    return std::mem::take(&mut state.graph.lock().unwrap().commands);
}
