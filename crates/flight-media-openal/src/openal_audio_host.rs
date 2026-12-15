//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state) native engine: owns OpenAL devices, contexts and the routing state their sources are mixed by; f64 is host media time

use std::collections::{BTreeMap, VecDeque};
use std::ffi::{CString, c_void};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use flight_audio_effects::{AUDIO_REVERB_EFFECT_KIND, AudioEffectRef, AudioReverbEffect};
use flight_host::{
    AudioBufferHandle, AudioBusNodeHandle, AudioDeviceHandle, AudioMixerGraphHandle,
    AudioSourceHandle, ProviderRef,
};
use flight_media::contract::AudioSourceEndedListener;
use flight_media::{
    AudioDistanceModel, AudioEmitter, AudioListener, AudioStreamNeedsSamplesListener,
    HostAudioCapabilities, HostAudioDeviceCapability, HostAudioMixerCapability,
    HostAudioStreamCapability,
};

use crate::openal_api::*;
use crate::openal_environment_reverb_effect::{
    OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND, OpenAlEnvironmentReverbEffect,
};

/// The OpenAL Soft engine. Its capabilities may be cloned and outlive it; every operation fails
/// closed once it is destroyed. Pump it once per frame on the thread that owns the app loop, so
/// ended and needs-samples listeners run there and fades advance.
pub struct OpenAlAudioHost {
    capabilities: HostAudioCapabilities,
    engine: Arc<OpenAlEngine>,
}

/// Why `explain_openal_audio_device` says `create_device` would return the zero handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenAlAudioDeviceExplanationReason {
    Ready,
    /// The named output, or the default one, could not be opened.
    DeviceUnavailable,
    /// The device opened but refused a context.
    ContextUnavailable,
    /// The context lacks an extension the engine needs: 32-bit float buffers, stereo angles or
    /// per-source distance models.
    ExtensionMissing,
}

struct OpenAlEngine {
    provider: ProviderRef,
    state: Mutex<OpenAlEngineState>,
}

struct OpenAlEngineState {
    api: OpenAlApi,
    buffers: BTreeMap<i32, OpenAlBuffer>,
    destroyed: bool,
    devices: BTreeMap<i32, OpenAlDevice>,
    graphs: BTreeMap<i32, OpenAlGraph>,
    next_handle: i32,
    output_device: Option<CString>,
    sources: BTreeMap<i32, OpenAlSource>,
}

struct OpenAlBuffer {
    device: i32,
    name: u32,
    stereo: bool,
}

struct OpenAlDevice {
    context: AlcPointer,
    device: AlcPointer,
    max_sends: i32,
    resumed_at: Option<Instant>,
    elapsed_before_resume: Duration,
}

struct OpenAlGraph {
    buses: BTreeMap<i32, OpenAlBus>,
    device: i32,
    master_gain: f32,
}

struct OpenAlBus {
    effect: Option<OpenAlBusEffect>,
    fade: Option<OpenAlFade>,
    gain: f32,
    pan: f32,
    parent: Option<i32>,
    sends: BTreeMap<i32, f32>,
}

// One bus's effect: an auxiliary slot holding the effect, fed by every voice that reaches the bus.
// `dry_share` is what remains of the voice's direct path once the effect takes its share.
struct OpenAlBusEffect {
    dry_share: f32,
    effect: u32,
    slot: u32,
    wet_share: f32,
}

struct OpenAlFade {
    duration: f64,
    from: f32,
    start: f64,
    to: f32,
}

struct OpenAlSource {
    device: i32,
    direct_filter: u32,
    emitter: Option<AudioEmitter>,
    end_offset: Option<f64>,
    ended_listener: Option<AudioSourceEndedListener>,
    gain: f32,
    name: u32,
    pan: f32,
    playing: bool,
    route: Option<OpenAlRoute>,
    send_filters: Vec<u32>,
    stereo: bool,
    stream: Option<OpenAlStream>,
}

#[derive(Clone, Copy)]
struct OpenAlRoute {
    bus: Option<i32>,
    graph: i32,
}

struct OpenAlStream {
    armed: bool,
    channel_count: usize,
    low_water: usize,
    needs_samples_listener: Option<AudioStreamNeedsSamplesListener>,
    played_frames: usize,
    queued: VecDeque<(u32, usize)>,
    sample_rate: f32,
}

// The levels one voice reaches the device with: its direct path, and one send per effect bus.
struct OpenAlVoiceMix {
    direct: f32,
    pan: f32,
    sends: Vec<(u32, f32)>,
}

// An ALC device or context pointer, used only under the engine lock.
#[derive(Clone, Copy)]
struct AlcPointer(*mut c_void);

struct OpenAlProvider;

// Four sends let a voice feed four effect buses; OpenAL Soft grants up to its configured maximum.
const OPENAL_REQUESTED_SENDS: i32 = 4;

fn create_openal_audio_capabilities(engine: &Arc<OpenAlEngine>) -> HostAudioCapabilities {
    let e = engine.clone();
    let device = HostAudioDeviceCapability {
        provider: engine.provider.clone(),
        create_buffer: {
            let e = e.clone();
            Arc::new(
                move |device, channel_count, length, sample_rate, channels| {
                    return lock_openal_engine(&e, AudioBufferHandle(0), |state| {
                        create_openal_buffer(
                            state,
                            device,
                            channel_count,
                            length,
                            sample_rate,
                            channels,
                        )
                    });
                },
            )
        },
        create_device: {
            let e = e.clone();
            Arc::new(move |sample_rate| {
                return lock_openal_engine(&e, AudioDeviceHandle(0), |state| {
                    create_openal_device(state, sample_rate)
                });
            })
        },
        create_source: {
            let e = e.clone();
            Arc::new(move |device, buffer| {
                return lock_openal_engine(&e, AudioSourceHandle(0), |state| {
                    create_openal_source(state, device, Some(buffer), None)
                });
            })
        },
        destroy_buffer: {
            let e = e.clone();
            Arc::new(move |buffer| {
                lock_openal_engine(&e, (), |state| destroy_openal_buffer(state, buffer));
            })
        },
        destroy_device: {
            let e = e.clone();
            Arc::new(move |device| {
                lock_openal_engine(&e, (), |state| destroy_openal_device(state, device.0));
            })
        },
        destroy_source: {
            let e = e.clone();
            Arc::new(move |source| {
                lock_openal_engine(&e, (), |state| destroy_openal_source(state, source.0));
            })
        },
        fade_source_gain: None,
        get_device_time: {
            let e = e.clone();
            Arc::new(move |device| {
                return lock_openal_engine(&e, 0.0, |state| {
                    get_openal_device_time(state, device.0)
                });
            })
        },
        on_source_ended: {
            let e = e.clone();
            Arc::new(move |source, listener| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(source) = state.sources.get_mut(&source.0) {
                        source.ended_listener = listener;
                    }
                });
            })
        },
        resume_device: {
            let e = e.clone();
            Arc::new(move |device| {
                lock_openal_engine(&e, (), |state| {
                    set_openal_device_suspended(state, device.0, false)
                });
            })
        },
        set_source_gain: {
            let e = e.clone();
            Arc::new(move |source, gain| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = state.sources.get_mut(&source.0) {
                        entry.gain = gain;
                        apply_openal_source(state, source.0);
                    }
                });
            })
        },
        set_source_pan: {
            let e = e.clone();
            Arc::new(move |source, pan| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = state.sources.get_mut(&source.0) {
                        entry.pan = pan.clamp(-1.0, 1.0);
                        apply_openal_source(state, source.0);
                    }
                });
            })
        },
        set_source_playback_rate: {
            let e = e.clone();
            Arc::new(move |source, rate| {
                lock_openal_engine(&e, (), |state| {
                    set_openal_source_rate(state, source.0, rate)
                });
            })
        },
        start_source: {
            let e = e.clone();
            Arc::new(move |source, offset, duration| {
                lock_openal_engine(&e, (), |state| {
                    start_openal_source(state, source.0, offset, duration);
                });
            })
        },
        stop_source: {
            let e = e.clone();
            Arc::new(move |source| {
                lock_openal_engine(&e, (), |state| stop_openal_source(state, source.0));
            })
        },
        suspend_device: {
            let api = engine.state.lock().unwrap().api;
            if api.alc_device_pause_soft.is_some() && api.alc_device_resume_soft.is_some() {
                let e = e.clone();
                Some(Arc::new(move |device: AudioDeviceHandle| {
                    lock_openal_engine(&e, (), |state| {
                        set_openal_device_suspended(state, device.0, true);
                    });
                })
                    as Arc<dyn Fn(AudioDeviceHandle) + Send + Sync>)
            } else {
                None
            }
        },
        // A voice's effects sit on auxiliary sends, never inline before its gain, so the engine
        // offers no voice chain.
        set_source_effects: None,
        is_source_effect_kind_supported: None,
    };
    let stream = HostAudioStreamCapability {
        provider: engine.provider.clone(),
        create_stream_source: {
            let e = e.clone();
            Arc::new(move |device, channel_count, sample_rate| {
                return lock_openal_engine(&e, AudioSourceHandle(0), |state| {
                    create_openal_stream_source(state, device, channel_count, sample_rate)
                });
            })
        },
        get_stream_pending_length: {
            let e = e.clone();
            Arc::new(move |source| {
                return lock_openal_engine(&e, 0, |state| {
                    get_openal_stream_lengths(state, source.0).0
                });
            })
        },
        get_stream_position: {
            let e = e.clone();
            Arc::new(move |source| {
                return lock_openal_engine(&e, 0, |state| {
                    get_openal_stream_lengths(state, source.0).1
                });
            })
        },
        on_stream_needs_samples: {
            let e = e.clone();
            Some(Arc::new(
                move |source: AudioSourceHandle,
                      low_water: usize,
                      listener: Option<AudioStreamNeedsSamplesListener>| {
                    lock_openal_engine(&e, (), |state| {
                        if let Some(stream) = state
                            .sources
                            .get_mut(&source.0)
                            .and_then(|source| source.stream.as_mut())
                        {
                            stream.low_water = low_water;
                            stream.needs_samples_listener = listener;
                            stream.armed = true;
                        }
                    });
                },
            ))
        },
        queue_stream_samples: {
            let e = e.clone();
            Arc::new(move |source, samples| {
                return lock_openal_engine(&e, false, |state| {
                    queue_openal_stream_samples(state, source.0, samples)
                });
            })
        },
    };
    let efx = has_openal_efx(&engine.state.lock().unwrap().api);
    let mixer = HostAudioMixerCapability {
        provider: engine.provider.clone(),
        create_mixer_graph: {
            let e = e.clone();
            Arc::new(move |device, gain| {
                return lock_openal_engine(&e, AudioMixerGraphHandle(0), |state| {
                    if !state.devices.contains_key(&device.0) {
                        return AudioMixerGraphHandle(0);
                    }
                    let handle = take_openal_handle(state);
                    state.graphs.insert(
                        handle,
                        OpenAlGraph {
                            buses: BTreeMap::new(),
                            device: device.0,
                            master_gain: gain.max(0.0),
                        },
                    );
                    AudioMixerGraphHandle(handle)
                });
            })
        },
        destroy_mixer_graph: {
            let e = e.clone();
            Arc::new(move |graph| {
                lock_openal_engine(&e, (), |state| destroy_openal_graph(state, graph.0));
            })
        },
        create_bus_node: {
            let e = e.clone();
            Arc::new(move |graph, gain, pan| {
                return lock_openal_engine(&e, AudioBusNodeHandle(0), |state| {
                    if !state.graphs.contains_key(&graph.0) {
                        return AudioBusNodeHandle(0);
                    }
                    let handle = take_openal_handle(state);
                    if let Some(entry) = state.graphs.get_mut(&graph.0) {
                        entry.buses.insert(
                            handle,
                            OpenAlBus {
                                effect: None,
                                fade: None,
                                gain: gain.max(0.0),
                                pan: pan.clamp(-1.0, 1.0),
                                parent: None,
                                sends: BTreeMap::new(),
                            },
                        );
                    }
                    AudioBusNodeHandle(handle)
                });
            })
        },
        destroy_bus_node: {
            let e = e.clone();
            Arc::new(move |graph, bus| {
                lock_openal_engine(&e, (), |state| destroy_openal_bus(state, graph.0, bus.0));
            })
        },
        set_bus_node_gain: {
            let e = e.clone();
            Arc::new(move |graph, bus, gain| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = get_openal_bus_mut(state, graph.0, bus.0) {
                        entry.gain = gain.max(0.0);
                        entry.fade = None;
                        apply_openal_graph(state, graph.0);
                    }
                });
            })
        },
        set_bus_node_pan: {
            let e = e.clone();
            Arc::new(move |graph, bus, pan| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = get_openal_bus_mut(state, graph.0, bus.0) {
                        entry.pan = pan.clamp(-1.0, 1.0);
                        apply_openal_graph(state, graph.0);
                    }
                });
            })
        },
        fade_bus_node_gain: {
            let e = e.clone();
            Arc::new(move |graph, bus, gain, duration_ms| {
                lock_openal_engine(&e, (), |state| {
                    fade_openal_bus_gain(state, graph.0, bus.0, gain, duration_ms);
                });
            })
        },
        set_master_gain: {
            let e = e.clone();
            Arc::new(move |graph, gain| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = state.graphs.get_mut(&graph.0) {
                        entry.master_gain = gain.max(0.0);
                        apply_openal_graph(state, graph.0);
                    }
                });
            })
        },
        route_source_to_bus: {
            let e = e.clone();
            Arc::new(move |graph, source, bus| {
                lock_openal_engine(&e, (), |state| {
                    set_openal_source_route(state, graph.0, source.0, Some(bus.0));
                });
            })
        },
        unroute_source: {
            let e = e.clone();
            Arc::new(move |graph, source| {
                lock_openal_engine(&e, (), |state| {
                    if let Some(entry) = state.sources.get_mut(&source.0)
                        && entry.route.is_some_and(|route| route.graph == graph.0)
                    {
                        entry.route = None;
                        apply_openal_source(state, source.0);
                    }
                });
            })
        },
        route_source_to_default: {
            let e = e.clone();
            Arc::new(move |graph, source| {
                lock_openal_engine(&e, (), |state| {
                    set_openal_source_route(state, graph.0, source.0, None);
                });
            })
        },
        set_bus_node_effects: if efx {
            let e = e.clone();
            Some(Arc::new(
                move |graph: AudioMixerGraphHandle,
                      bus: AudioBusNodeHandle,
                      effects: &[AudioEffectRef]| {
                    return lock_openal_engine(&e, false, |state| {
                        set_openal_bus_effects(state, graph.0, bus.0, effects)
                    });
                },
            )
                as Arc<
                    dyn Fn(AudioMixerGraphHandle, AudioBusNodeHandle, &[AudioEffectRef]) -> bool
                        + Send
                        + Sync,
                >)
        } else {
            None
        },
        is_effect_kind_supported: if efx {
            Some(Arc::new(is_openal_effect_kind_supported)
                as Arc<dyn Fn(&str) -> bool + Send + Sync>)
        } else {
            None
        },
        set_bus_node_parent: {
            let e = e.clone();
            Some(Arc::new(move |graph, bus, parent| {
                return lock_openal_engine(&e, false, |state| {
                    set_openal_bus_parent(state, graph.0, bus.0, parent.map(|parent| parent.0))
                });
            }))
        },
        set_bus_node_send: {
            let e = e.clone();
            Some(Arc::new(move |graph, bus, target, gain| {
                return lock_openal_engine(&e, false, |state| {
                    set_openal_bus_send(state, graph.0, bus.0, target.0, gain)
                });
            }))
        },
        set_graph_listener: {
            let e = e.clone();
            Some(Arc::new(move |graph, listener| {
                return lock_openal_engine(&e, false, |state| {
                    set_openal_graph_listener(state, graph.0, listener)
                });
            }))
        },
        set_source_send: None,
        set_source_emitter: {
            let e = e.clone();
            Some(Arc::new(move |graph, source, emitter| {
                return lock_openal_engine(&e, false, |state| {
                    set_openal_source_emitter(state, graph.0, source.0, emitter)
                });
            }))
        },
        update_mixer_graph: {
            let e = e.clone();
            Some(Arc::new(move |graph| {
                let listeners = pump_openal_engine(&e, Some(graph.0));
                for listener in listeners {
                    listener();
                }
            }))
        },
    };
    return HostAudioCapabilities {
        codec: None,
        device: Some(device),
        mixer: Some(mixer),
        stream: Some(stream),
    };
}

/// Creates the engine over `api`, opening devices on `output_device`, or the default output when
/// `None`. No device opens until `create_device` is called, so this succeeds on a machine without
/// audio.
pub fn create_openal_audio_host(api: &OpenAlApi, output_device: Option<&str>) -> OpenAlAudioHost {
    let provider: ProviderRef = Arc::new(OpenAlProvider);
    let engine = Arc::new(OpenAlEngine {
        provider,
        state: Mutex::new(OpenAlEngineState {
            api: *api,
            buffers: BTreeMap::new(),
            destroyed: false,
            devices: BTreeMap::new(),
            graphs: BTreeMap::new(),
            next_handle: 1,
            output_device: output_device.and_then(|name| CString::new(name).ok()),
            sources: BTreeMap::new(),
        }),
    });
    return OpenAlAudioHost {
        capabilities: create_openal_audio_capabilities(&engine),
        engine,
    };
}

fn create_openal_buffer(
    state: &mut OpenAlEngineState,
    device: AudioDeviceHandle,
    channel_count: usize,
    length: usize,
    sample_rate: f32,
    channels: &[flight_entity::Ref<Box<[f32]>>],
) -> AudioBufferHandle {
    let Some(entry) = state.devices.get(&device.0) else {
        return AudioBufferHandle(0);
    };
    if channel_count == 0 || channels.is_empty() || sample_rate.is_nan() || sample_rate <= 0.0 {
        return AudioBufferHandle(0);
    }
    // The first two channels play; a mono buffer stays mono so it can be positioned.
    let stereo = channel_count >= 2 && channels.len() >= 2;
    let left = channels[0].read().unwrap();
    let right = if stereo {
        Some(channels[1].read().unwrap())
    } else {
        None
    };
    let frames = length.min(left.len());
    let mut samples = Vec::with_capacity(frames * if stereo { 2 } else { 1 });
    for frame in 0..frames {
        samples.push(left[frame]);
        if let Some(right) = &right {
            samples.push(right.get(frame).copied().unwrap_or(0.0));
        }
    }
    let api = state.api;
    make_openal_context_current(&api, entry);
    let mut name = 0u32;
    // SAFETY: the samples outlive the call, which copies them into the buffer.
    unsafe {
        (api.al_gen_buffers)(1, &mut name);
        (api.al_buffer_data)(
            name,
            if stereo {
                AL_FORMAT_STEREO_FLOAT32
            } else {
                AL_FORMAT_MONO_FLOAT32
            },
            samples.as_ptr().cast(),
            (samples.len() * std::mem::size_of::<f32>()) as i32,
            sample_rate.round() as i32,
        );
    }
    let handle = take_openal_handle(state);
    state.buffers.insert(
        handle,
        OpenAlBuffer {
            device: device.0,
            name,
            stereo,
        },
    );
    return AudioBufferHandle(handle);
}

fn create_openal_device(state: &mut OpenAlEngineState, sample_rate: f32) -> AudioDeviceHandle {
    let Ok(opened) = open_openal_device(&state.api, state.output_device.as_ref(), sample_rate)
    else {
        return AudioDeviceHandle(0);
    };
    let handle = take_openal_handle(state);
    state.devices.insert(handle, opened);
    return AudioDeviceHandle(handle);
}

fn create_openal_filter(api: &OpenAlApi) -> u32 {
    let (Some(gen_filters), Some(filteri)) = (api.al_gen_filters, api.al_filteri) else {
        return 0;
    };
    let mut filter = 0u32;
    // SAFETY: a fresh filter becomes a low-pass whose gains carry the voice's path levels.
    unsafe {
        gen_filters(1, &mut filter);
        filteri(filter, AL_FILTER_TYPE, AL_FILTER_LOWPASS);
    }
    set_openal_filter_gain(api, filter, 1.0);
    return filter;
}

// Builds the EAX reverb for one supported descriptor and returns its effect name with the voice's
// wet and dry shares, or `None` for a kind the engine leaves out.
fn create_openal_reverb(api: &OpenAlApi, effect: &AudioEffectRef) -> Option<(u32, f32, f32)> {
    let (Some(gen_effects), Some(effecti), Some(effectf)) =
        (api.al_gen_effects, api.al_effecti, api.al_effectf)
    else {
        return None;
    };
    let effect = effect.read().unwrap();
    let any = &*effect as &dyn std::any::Any;
    let mut parameters: Vec<(i32, f32)> = Vec::new();
    let (wet, dry) = if let Some(reverb) = any.downcast_ref::<AudioReverbEffect>() {
        let mix = reverb.mix.clamp(0.0, 1.0);
        parameters.extend([
            (AL_EAXREVERB_DECAY_TIME, reverb.decay_time.clamp(0.1, 20.0)),
            (
                AL_EAXREVERB_REFLECTIONS_DELAY,
                reverb.pre_delay.clamp(0.0, 0.3),
            ),
            // Damping darkens the tail: none decays evenly, full keeps a tenth of the highs' time.
            (
                AL_EAXREVERB_DECAY_HFRATIO,
                (1.0 - 0.9 * reverb.damping.clamp(0.0, 1.0)).clamp(0.1, 2.0),
            ),
            (AL_EAXREVERB_GAIN, 1.0),
        ]);
        (mix, 1.0 - mix)
    } else {
        let room = any.downcast_ref::<OpenAlEnvironmentReverbEffect>()?;
        parameters.extend([
            (AL_EAXREVERB_DENSITY, room.density.clamp(0.0, 1.0)),
            (AL_EAXREVERB_DIFFUSION, room.diffusion.clamp(0.0, 1.0)),
            (AL_EAXREVERB_GAIN, room.gain.clamp(0.0, 1.0)),
            (AL_EAXREVERB_GAINHF, room.gain_hf.clamp(0.0, 1.0)),
            (AL_EAXREVERB_DECAY_TIME, room.decay_time.clamp(0.1, 20.0)),
            (
                AL_EAXREVERB_DECAY_HFRATIO,
                room.decay_hf_ratio.clamp(0.1, 2.0),
            ),
            (
                AL_EAXREVERB_REFLECTIONS_GAIN,
                room.reflections_gain.clamp(0.0, 3.16),
            ),
            (
                AL_EAXREVERB_REFLECTIONS_DELAY,
                room.reflections_delay.clamp(0.0, 0.3),
            ),
            (
                AL_EAXREVERB_LATE_REVERB_GAIN,
                room.late_reverb_gain.clamp(0.0, 10.0),
            ),
            (
                AL_EAXREVERB_LATE_REVERB_DELAY,
                room.late_reverb_delay.clamp(0.0, 0.1),
            ),
            (
                AL_EAXREVERB_ROOM_ROLLOFF_FACTOR,
                room.room_rolloff_factor.clamp(0.0, 10.0),
            ),
        ]);
        // An environment adds its tail and keeps the whole dry signal.
        (1.0, 1.0)
    };
    let mut name = 0u32;
    // SAFETY: a fresh effect on the current context.
    unsafe {
        gen_effects(1, &mut name);
        effecti(name, AL_EFFECT_TYPE, AL_EFFECT_EAXREVERB);
        for (parameter, value) in parameters {
            effectf(name, parameter, value);
        }
    }
    return Some((name, wet, dry));
}

fn create_openal_source(
    state: &mut OpenAlEngineState,
    device: AudioDeviceHandle,
    buffer: Option<AudioBufferHandle>,
    stream: Option<OpenAlStream>,
) -> AudioSourceHandle {
    let Some(entry) = state.devices.get(&device.0) else {
        return AudioSourceHandle(0);
    };
    let stereo = match (buffer, &stream) {
        (Some(buffer), _) => match state.buffers.get(&buffer.0) {
            Some(buffer_entry) if buffer_entry.device == device.0 => buffer_entry.stereo,
            _ => return AudioSourceHandle(0),
        },
        (None, Some(stream)) => stream.channel_count >= 2,
        (None, None) => return AudioSourceHandle(0),
    };
    let api = state.api;
    let max_sends = entry.max_sends.max(0) as usize;
    make_openal_context_current(&api, entry);
    let mut name = 0u32;
    // SAFETY: a fresh source on the current context.
    unsafe {
        (api.al_gen_sources)(1, &mut name);
        if let Some(buffer) = buffer.and_then(|buffer| state.buffers.get(&buffer.0)) {
            (api.al_sourcei)(name, AL_BUFFER, buffer.name as i32);
        }
    }
    let direct_filter = create_openal_filter(&api);
    let send_filters = (0..max_sends)
        .map(|_| create_openal_filter(&api))
        .filter(|filter| *filter != 0)
        .collect();
    let handle = take_openal_handle(state);
    state.sources.insert(
        handle,
        OpenAlSource {
            device: device.0,
            direct_filter,
            emitter: None,
            end_offset: None,
            ended_listener: None,
            gain: 1.0,
            name,
            pan: 0.0,
            playing: false,
            route: None,
            send_filters,
            stereo,
            stream,
        },
    );
    apply_openal_source(state, handle);
    return AudioSourceHandle(handle);
}

fn create_openal_stream_source(
    state: &mut OpenAlEngineState,
    device: AudioDeviceHandle,
    channel_count: usize,
    sample_rate: f32,
) -> AudioSourceHandle {
    if channel_count == 0 || sample_rate.is_nan() || sample_rate <= 0.0 {
        return AudioSourceHandle(0);
    }
    return create_openal_source(
        state,
        device,
        None,
        Some(OpenAlStream {
            armed: true,
            channel_count,
            low_water: 0,
            needs_samples_listener: None,
            played_frames: 0,
            queued: VecDeque::new(),
            sample_rate,
        }),
    );
}

// Every way of reaching `bus_id` from the voice's bus, summed: `reached` is the gain of the buses
// already passed before this one.
fn accumulate_openal_bus_upstream_gain(
    graph: &OpenAlGraph,
    bus_id: i32,
    reached: f32,
    out: &mut BTreeMap<i32, f32>,
) {
    *out.entry(bus_id).or_insert(0.0) += reached;
    let Some(bus) = graph.buses.get(&bus_id) else {
        return;
    };
    let gain = bus.gain;
    if let Some(parent) = bus.parent {
        accumulate_openal_bus_upstream_gain(graph, parent, reached * gain, out);
    }
    for (target, send) in &bus.sends {
        accumulate_openal_bus_upstream_gain(graph, *target, reached * gain * send, out);
    }
}

// The shared distance laws mapped onto OpenAL's clamped laws. The inverse and exponential laws stop
// clamping only at an unreachable distance, since the shared tier bounds only the linear law.
fn apply_openal_emitter(api: &OpenAlApi, name: u32, stereo: bool, emitter: &AudioEmitter) {
    let (model, max_distance) = match emitter.distance_model {
        AudioDistanceModel::Inverse => (AL_INVERSE_DISTANCE_CLAMPED, f32::MAX),
        AudioDistanceModel::Linear => (AL_LINEAR_DISTANCE_CLAMPED, emitter.max_distance),
        AudioDistanceModel::Exponential => (AL_EXPONENT_DISTANCE_CLAMPED, f32::MAX),
    };
    // The linear law's rolloff stops at 1 in the shared tier, as in the browser.
    let rolloff = match emitter.distance_model {
        AudioDistanceModel::Linear => emitter.rolloff.clamp(0.0, 1.0),
        _ => emitter.rolloff.max(0.0),
    };
    // SAFETY: every call names a live source on the current context.
    unsafe {
        (api.al_sourcei)(name, AL_SOURCE_RELATIVE, 0);
        if stereo {
            (api.al_sourcei)(name, AL_SOURCE_SPATIALIZE_SOFT, 1);
        }
        (api.al_source3f)(name, AL_POSITION, emitter.x, emitter.y, emitter.z);
        (api.al_source3f)(
            name,
            AL_DIRECTION,
            emitter.direction_x,
            emitter.direction_y,
            emitter.direction_z,
        );
        (api.al_sourcei)(name, AL_SOURCE_DISTANCE_MODEL, model);
        (api.al_sourcef)(
            name,
            AL_REFERENCE_DISTANCE,
            emitter.reference_distance.max(0.0),
        );
        (api.al_sourcef)(name, AL_MAX_DISTANCE, max_distance);
        (api.al_sourcef)(name, AL_ROLLOFF_FACTOR, rolloff);
        (api.al_sourcef)(name, AL_CONE_INNER_ANGLE, emitter.cone_inner_angle);
        (api.al_sourcef)(name, AL_CONE_OUTER_ANGLE, emitter.cone_outer_angle);
        (api.al_sourcef)(
            name,
            AL_CONE_OUTER_GAIN,
            emitter.cone_outer_gain.clamp(0.0, 1.0),
        );
    }
}

fn apply_openal_graph(state: &mut OpenAlEngineState, graph_id: i32) {
    let sources: Vec<i32> = state
        .sources
        .iter()
        .filter(|(_, source)| source.route.is_some_and(|route| route.graph == graph_id))
        .map(|(handle, _)| *handle)
        .collect();
    for source in sources {
        apply_openal_source(state, source);
    }
}

// An unpositioned voice sits around the listener at its pan: a mono voice on the unit circle, a stereo
// voice by turning and narrowing its pair of speaker angles. Distance does not attenuate it.
fn apply_openal_pan(api: &OpenAlApi, name: u32, stereo: bool, pan: f32) {
    let pan = pan.clamp(-1.0, 1.0);
    let azimuth = pan * std::f32::consts::FRAC_PI_2;
    // SAFETY: every call names a live source on the current context.
    unsafe {
        (api.al_sourcei)(name, AL_SOURCE_RELATIVE, 1);
        (api.al_sourcef)(name, AL_ROLLOFF_FACTOR, 0.0);
        if stereo {
            (api.al_sourcei)(name, AL_SOURCE_SPATIALIZE_SOFT, 0);
            (api.al_source3f)(name, AL_POSITION, 0.0, 0.0, 0.0);
            // Angles turn counter-clockwise, so a pan to the right is a negative turn.
            let spread = std::f32::consts::FRAC_PI_6 * (1.0 - pan.abs());
            let angles = [-azimuth + spread, -azimuth - spread];
            (api.al_sourcefv)(name, AL_STEREO_ANGLES, angles.as_ptr());
        } else {
            (api.al_source3f)(name, AL_POSITION, azimuth.sin(), 0.0, -azimuth.cos());
        }
    }
}

// Pushes a voice's gains, pan or position, and sends to OpenAL from the routing state.
fn apply_openal_source(state: &mut OpenAlEngineState, source_id: i32) {
    let Some(source) = state.sources.get(&source_id) else {
        return;
    };
    let mix = compute_openal_voice_mix(state, source_id);
    let api = state.api;
    let Some(device) = state.devices.get(&source.device) else {
        return;
    };
    make_openal_context_current(&api, device);
    let name = source.name;
    let stereo = source.stereo;
    let gain = source.gain.max(0.0);
    // SAFETY: the source is live on the current context.
    unsafe {
        (api.al_sourcef)(name, AL_GAIN, gain);
    }
    match &source.emitter {
        Some(emitter) => apply_openal_emitter(&api, name, stereo, emitter),
        None => apply_openal_pan(&api, name, stereo, mix.pan),
    }
    let direct_filter = source.direct_filter;
    let send_filters = source.send_filters.clone();
    set_openal_filter_gain(&api, direct_filter, mix.direct);
    // SAFETY: the source and filter are live on the current context.
    unsafe {
        (api.al_sourcei)(name, AL_DIRECT_FILTER, direct_filter as i32);
    }
    for (index, filter) in send_filters.iter().enumerate() {
        let (slot, level) = mix.sends.get(index).copied().unwrap_or((0, 0.0));
        set_openal_filter_gain(&api, *filter, level);
        // SAFETY: as above; a zero slot detaches the send.
        unsafe {
            (api.al_source3i)(
                name,
                AL_AUXILIARY_SEND_FILTER,
                slot as i32,
                index as i32,
                *filter as i32,
            );
        }
    }
}

fn close_openal_device(api: &OpenAlApi, device: &OpenAlDevice) {
    // SAFETY: the context and device were created by this engine and are released once.
    unsafe {
        (api.alc_make_context_current)(std::ptr::null_mut());
        (api.alc_destroy_context)(device.context.0);
        (api.alc_close_device)(device.device.0);
    }
}

// The gain from a bus's input to the device: its own gain, then its parent's path (or the master),
// plus each send's path.
fn compute_openal_bus_downstream_gain(
    graph: &OpenAlGraph,
    bus_id: i32,
    memo: &mut BTreeMap<i32, f32>,
) -> f32 {
    if let Some(gain) = memo.get(&bus_id) {
        return *gain;
    }
    let Some(bus) = graph.buses.get(&bus_id) else {
        return 0.0;
    };
    let gain = bus.gain;
    let mut onward = match bus.parent {
        Some(parent) => compute_openal_bus_downstream_gain(graph, parent, memo),
        None => graph.master_gain,
    };
    for (target, send) in &bus.sends {
        onward += send * compute_openal_bus_downstream_gain(graph, *target, memo);
    }
    let total = gain * onward;
    memo.insert(bus_id, total);
    return total;
}

// The direct level, the pan and the send levels of one voice. A voice reaches the device along every
// path from its bus to the master: up through parents and across sends, each scaled by the buses it
// passes. A bus effect takes `wet_share` of what reaches its bus into the effect's slot and leaves
// `dry_share` on the direct path; at most one effect lies on any path, so the shares are exact.
fn compute_openal_voice_mix(state: &OpenAlEngineState, source_id: i32) -> OpenAlVoiceMix {
    let mut mix = OpenAlVoiceMix {
        direct: 1.0,
        pan: 0.0,
        sends: Vec::new(),
    };
    let Some(source) = state.sources.get(&source_id) else {
        return mix;
    };
    mix.pan = source.pan;
    let Some(route) = source.route else {
        return mix;
    };
    let Some(graph) = state.graphs.get(&route.graph) else {
        return mix;
    };
    let Some(entry) = route.bus else {
        mix.direct = graph.master_gain;
        return mix;
    };
    let mut downstream = BTreeMap::new();
    let total = compute_openal_bus_downstream_gain(graph, entry, &mut downstream);
    let mut upstream = BTreeMap::new();
    accumulate_openal_bus_upstream_gain(graph, entry, 1.0, &mut upstream);
    let mut direct = total;
    for (bus_id, reached) in &upstream {
        let Some(bus) = graph.buses.get(bus_id) else {
            continue;
        };
        let Some(effect) = &bus.effect else {
            continue;
        };
        let through = reached * downstream.get(bus_id).copied().unwrap_or(0.0);
        direct -= through * (1.0 - effect.dry_share);
        mix.sends.push((effect.slot, through * effect.wet_share));
    }
    mix.direct = direct.max(0.0);
    // The pan of an unpositioned voice adds the pans of the buses it is routed up through.
    let mut cursor = Some(entry);
    let mut pan = source.pan;
    while let Some(bus_id) = cursor {
        let Some(bus) = graph.buses.get(&bus_id) else {
            break;
        };
        pan += bus.pan;
        cursor = bus.parent;
    }
    mix.pan = pan.clamp(-1.0, 1.0);
    return mix;
}

/// Releases every source, buffer, effect and device the engine holds. Capabilities kept past this
/// fail closed.
pub fn destroy_openal_audio_host(host: &OpenAlAudioHost) {
    let mut state = host.engine.state.lock().unwrap();
    let devices: Vec<i32> = state.devices.keys().copied().collect();
    for device in devices {
        destroy_openal_device(&mut state, device);
    }
    state.destroyed = true;
}

fn destroy_openal_buffer(state: &mut OpenAlEngineState, buffer: AudioBufferHandle) {
    let Some(entry) = state.buffers.remove(&buffer.0) else {
        return;
    };
    let api = state.api;
    if let Some(device) = state.devices.get(&entry.device) {
        make_openal_context_current(&api, device);
        // SAFETY: the buffer was created by this engine and is released once.
        unsafe {
            (api.al_delete_buffers)(1, &entry.name);
        }
    }
}

fn destroy_openal_bus(state: &mut OpenAlEngineState, graph_id: i32, bus_id: i32) {
    let Some(graph) = state.graphs.get_mut(&graph_id) else {
        return;
    };
    let Some(bus) = graph.buses.remove(&bus_id) else {
        return;
    };
    for other in graph.buses.values_mut() {
        if other.parent == Some(bus_id) {
            other.parent = None;
        }
        other.sends.remove(&bus_id);
    }
    let device = graph.device;
    for source in state.sources.values_mut() {
        if let Some(route) = &mut source.route
            && route.graph == graph_id
            && route.bus == Some(bus_id)
        {
            route.bus = None;
        }
    }
    if let Some(effect) = bus.effect {
        release_openal_bus_effect(state, device, &effect);
    }
    apply_openal_graph(state, graph_id);
}

fn destroy_openal_device(state: &mut OpenAlEngineState, device_id: i32) {
    let sources: Vec<i32> = state
        .sources
        .iter()
        .filter(|(_, source)| source.device == device_id)
        .map(|(handle, _)| *handle)
        .collect();
    for source in sources {
        destroy_openal_source(state, source);
    }
    let graphs: Vec<i32> = state
        .graphs
        .iter()
        .filter(|(_, graph)| graph.device == device_id)
        .map(|(handle, _)| *handle)
        .collect();
    for graph in graphs {
        destroy_openal_graph(state, graph);
    }
    let buffers: Vec<i32> = state
        .buffers
        .iter()
        .filter(|(_, buffer)| buffer.device == device_id)
        .map(|(handle, _)| *handle)
        .collect();
    for buffer in buffers {
        destroy_openal_buffer(state, AudioBufferHandle(buffer));
    }
    if let Some(device) = state.devices.remove(&device_id) {
        close_openal_device(&state.api, &device);
    }
}

fn destroy_openal_graph(state: &mut OpenAlEngineState, graph_id: i32) {
    let Some(graph) = state.graphs.remove(&graph_id) else {
        return;
    };
    let mut touched = Vec::new();
    for (handle, source) in state.sources.iter_mut() {
        if source.route.is_some_and(|route| route.graph == graph_id) {
            source.route = None;
            touched.push(*handle);
        }
    }
    for bus in graph.buses.values() {
        if let Some(effect) = &bus.effect {
            release_openal_bus_effect(state, graph.device, effect);
        }
    }
    for source in touched {
        apply_openal_source(state, source);
    }
}

fn destroy_openal_source(state: &mut OpenAlEngineState, source_id: i32) {
    let Some(source) = state.sources.remove(&source_id) else {
        return;
    };
    let api = state.api;
    let Some(device) = state.devices.get(&source.device) else {
        return;
    };
    make_openal_context_current(&api, device);
    // SAFETY: the source, its queued buffers and its filters were created by this engine.
    unsafe {
        (api.al_source_stop)(source.name);
        (api.al_sourcei)(source.name, AL_BUFFER, 0);
        if let Some(stream) = &source.stream {
            for (buffer, _) in &stream.queued {
                (api.al_delete_buffers)(1, buffer);
            }
        }
        (api.al_delete_sources)(1, &source.name);
        if let Some(delete_filters) = api.al_delete_filters {
            if source.direct_filter != 0 {
                delete_filters(1, &source.direct_filter);
            }
            for filter in &source.send_filters {
                delete_filters(1, filter);
            }
        }
    }
}

/// Why `create_device` on an engine over `api` and `output_device` would return the zero handle, or
/// `Ready`. It opens and closes the device to find out.
pub fn explain_openal_audio_device(
    api: &OpenAlApi,
    output_device: Option<&str>,
) -> OpenAlAudioDeviceExplanationReason {
    let name = output_device.and_then(|name| CString::new(name).ok());
    return match open_openal_device(api, name.as_ref(), 0.0) {
        Ok(opened) => {
            close_openal_device(api, &opened);
            OpenAlAudioDeviceExplanationReason::Ready
        }
        Err(reason) => reason,
    };
}

fn fade_openal_bus_gain(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    bus_id: i32,
    gain: f32,
    duration_ms: f32,
) {
    let Some(device) = state.graphs.get(&graph_id).map(|graph| graph.device) else {
        return;
    };
    let now = get_openal_device_time(state, device);
    let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) else {
        return;
    };
    let target = gain.max(0.0);
    if !(duration_ms.is_finite() && duration_ms > 0.0) {
        bus.gain = target;
        bus.fade = None;
    } else {
        bus.fade = Some(OpenAlFade {
            duration: f64::from(duration_ms) / 1_000.0,
            from: bus.gain,
            start: now,
            to: target,
        });
    }
    apply_openal_graph(state, graph_id);
}

pub fn get_openal_audio_host_capabilities(host: &OpenAlAudioHost) -> &HostAudioCapabilities {
    return &host.capabilities;
}

fn get_openal_bus_mut(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    bus_id: i32,
) -> Option<&mut OpenAlBus> {
    return state.graphs.get_mut(&graph_id)?.buses.get_mut(&bus_id);
}

// The device's playback clock in seconds: OpenAL Soft's own when it reports one, else wall time that
// holds while the device is suspended.
fn get_openal_device_time(state: &OpenAlEngineState, device_id: i32) -> f64 {
    let Some(device) = state.devices.get(&device_id) else {
        return 0.0;
    };
    if let Some(get_integer64v) = state.api.alc_get_integer64v_soft {
        let mut nanoseconds = 0i64;
        // SAFETY: the device is live and the clock query writes one value.
        unsafe {
            get_integer64v(device.device.0, ALC_DEVICE_CLOCK_SOFT, 1, &mut nanoseconds);
        }
        return nanoseconds as f64 / 1.0e9;
    }
    let running = device
        .resumed_at
        .map(|resumed| resumed.elapsed())
        .unwrap_or_default();
    return (device.elapsed_before_resume + running).as_secs_f64();
}

// The frames a stream has queued and not played, and the frames it has played.
fn get_openal_stream_lengths(state: &OpenAlEngineState, source_id: i32) -> (usize, usize) {
    let Some(source) = state.sources.get(&source_id) else {
        return (0, 0);
    };
    let Some(stream) = &source.stream else {
        return (0, 0);
    };
    let queued: usize = stream.queued.iter().map(|(_, frames)| frames).sum();
    let mut current = 0usize;
    if let Some(device) = state.devices.get(&source.device)
        && !stream.queued.is_empty()
    {
        make_openal_context_current(&state.api, device);
        let mut seconds = 0.0f32;
        // SAFETY: the source is live on the current context.
        unsafe {
            (state.api.al_get_sourcef)(source.name, AL_SEC_OFFSET, &mut seconds);
        }
        current = ((f64::from(seconds) * f64::from(stream.sample_rate)).floor() as usize).min(
            stream
                .queued
                .front()
                .map(|(_, frames)| *frames)
                .unwrap_or(0),
        );
    }
    return (queued - current, stream.played_frames + current);
}

fn has_openal_efx(api: &OpenAlApi) -> bool {
    return api.al_gen_effects.is_some()
        && api.al_delete_effects.is_some()
        && api.al_effecti.is_some()
        && api.al_effectf.is_some()
        && api.al_gen_auxiliary_effect_slots.is_some()
        && api.al_delete_auxiliary_effect_slots.is_some()
        && api.al_auxiliary_effect_sloti.is_some()
        && api.al_auxiliary_effect_slotf.is_some()
        && api.al_gen_filters.is_some()
        && api.al_delete_filters.is_some()
        && api.al_filteri.is_some()
        && api.al_filterf.is_some();
}

// Whether a bus `bus_id` feeds `target` through parents and sends, which would close a cycle.
fn is_openal_bus_feeding(graph: &OpenAlGraph, bus_id: i32, target: i32) -> bool {
    if bus_id == target {
        return true;
    }
    let Some(bus) = graph.buses.get(&bus_id) else {
        return false;
    };
    if bus
        .parent
        .is_some_and(|parent| is_openal_bus_feeding(graph, parent, target))
    {
        return true;
    }
    return bus
        .sends
        .keys()
        .any(|send| is_openal_bus_feeding(graph, *send, target));
}

/// The effect kinds the engine applies on a bus: the shared reverb, and its own environmental reverb.
/// Filters, delays and compressors are left out, as is any custom kind.
fn is_openal_effect_kind_supported(kind: &str) -> bool {
    return kind == AUDIO_REVERB_EFFECT_KIND || kind == OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND;
}

// Whether every path through the graph meets at most one effect bus, and the graph's effect buses fit
// the device's auxiliary sends.
fn is_openal_graph_routable(graph: &OpenAlGraph, max_sends: i32) -> bool {
    let effect_buses = graph
        .buses
        .values()
        .filter(|bus| bus.effect.is_some())
        .count();
    if effect_buses > max_sends.max(0) as usize {
        return false;
    }
    for (bus_id, bus) in &graph.buses {
        if bus.effect.is_some() && reaches_openal_effect_bus(graph, *bus_id, true) {
            return false;
        }
    }
    return true;
}

/// The output devices `create_openal_audio_host` may name, as OpenAL Soft lists them.
pub fn list_openal_output_devices(api: &OpenAlApi) -> Vec<String> {
    // SAFETY: a null device asks for the library-wide enumeration, whose strings OpenAL owns.
    let enumerate_all = unsafe {
        (api.alc_is_extension_present)(std::ptr::null_mut(), c"ALC_ENUMERATE_ALL_EXT".as_ptr())
    } != 0;
    let specifier = if enumerate_all {
        ALC_ALL_DEVICES_SPECIFIER
    } else {
        ALC_DEVICE_SPECIFIER
    };
    // SAFETY: as above.
    let list = unsafe { (api.alc_get_string)(std::ptr::null_mut(), specifier) };
    return read_openal_string_list(list);
}

fn lock_openal_engine<T>(
    engine: &Arc<OpenAlEngine>,
    closed: T,
    action: impl FnOnce(&mut OpenAlEngineState) -> T,
) -> T {
    let mut state = engine.state.lock().unwrap();
    if state.destroyed {
        return closed;
    }
    return action(&mut state);
}

fn make_openal_context_current(api: &OpenAlApi, device: &OpenAlDevice) {
    // SAFETY: the context is live while its device is in the engine.
    unsafe {
        (api.alc_make_context_current)(device.context.0);
    }
}

fn open_openal_device(
    api: &OpenAlApi,
    name: Option<&CString>,
    sample_rate: f32,
) -> Result<OpenAlDevice, OpenAlAudioDeviceExplanationReason> {
    // SAFETY: a null name opens the default output.
    let device =
        unsafe { (api.alc_open_device)(name.map_or(std::ptr::null(), |name| name.as_ptr())) };
    if device.is_null() {
        return Err(OpenAlAudioDeviceExplanationReason::DeviceUnavailable);
    }
    let mut attributes = vec![ALC_MAX_AUXILIARY_SENDS, OPENAL_REQUESTED_SENDS];
    if sample_rate > 0.0 {
        attributes.extend([ALC_FREQUENCY, sample_rate.round() as i32]);
    }
    attributes.push(0);
    // SAFETY: the attribute list is zero-terminated.
    let context = unsafe { (api.alc_create_context)(device, attributes.as_ptr()) };
    if context.is_null() {
        // SAFETY: the device opened above and is closed once.
        unsafe {
            (api.alc_close_device)(device);
        }
        return Err(OpenAlAudioDeviceExplanationReason::ContextUnavailable);
    }
    let opened = OpenAlDevice {
        context: AlcPointer(context),
        device: AlcPointer(device),
        max_sends: 0,
        resumed_at: Some(Instant::now()),
        elapsed_before_resume: Duration::ZERO,
    };
    make_openal_context_current(api, &opened);
    let required = [
        c"AL_EXT_FLOAT32",
        c"AL_EXT_STEREO_ANGLES",
        c"AL_EXT_source_distance_model",
    ];
    // SAFETY: the context is current.
    let missing = required
        .iter()
        .any(|extension| unsafe { (api.al_is_extension_present)(extension.as_ptr()) } == 0);
    if missing {
        close_openal_device(api, &opened);
        return Err(OpenAlAudioDeviceExplanationReason::ExtensionMissing);
    }
    let mut max_sends = 0i32;
    // SAFETY: the device is live; the query writes one value.
    unsafe {
        (api.al_enable)(AL_SOURCE_DISTANCE_MODEL);
        if (api.alc_is_extension_present)(device, c"ALC_EXT_EFX".as_ptr()) != 0 {
            (api.alc_get_integerv)(device, ALC_MAX_AUXILIARY_SENDS, 1, &mut max_sends);
        }
    }
    return Ok(OpenAlDevice {
        max_sends: if has_openal_efx(api) { max_sends } else { 0 },
        ..opened
    });
}

/// Runs the engine's per-frame work on the calling thread: advances bus fades, refills and reports
/// streams, and runs the listeners of voices that finished. Listeners run after the engine lock is
/// released, so they may call back into the capabilities.
pub fn pump_openal_audio_host(host: &OpenAlAudioHost) {
    let listeners = pump_openal_engine(&host.engine, None);
    for listener in listeners {
        listener();
    }
}

// Advances fades, drains streams and finishes voices, then hands back the listeners to run once the
// lock is released. `graph` limits the fade step to one graph; `None` steps every graph.
fn pump_openal_engine(
    engine: &Arc<OpenAlEngine>,
    graph: Option<i32>,
) -> Vec<Arc<dyn Fn() + Send + Sync>> {
    let mut state = engine.state.lock().unwrap();
    if state.destroyed {
        return Vec::new();
    }
    step_openal_fades(&mut state, graph);
    if graph.is_some() {
        return Vec::new();
    }
    let mut listeners: Vec<Arc<dyn Fn() + Send + Sync>> = Vec::new();
    let api = state.api;
    let handles: Vec<i32> = state.sources.keys().copied().collect();
    for handle in handles {
        let Some(device) = state
            .sources
            .get(&handle)
            .and_then(|source| state.devices.get(&source.device))
        else {
            continue;
        };
        make_openal_context_current(&api, device);
        let device_suspended = device.resumed_at.is_none();
        let Some(source) = state.sources.get_mut(&handle) else {
            continue;
        };
        if !source.playing || device_suspended {
            continue;
        }
        let mut al_state = 0i32;
        // SAFETY: the source is live on the current context.
        unsafe {
            (api.al_get_sourcei)(source.name, AL_SOURCE_STATE, &mut al_state);
        }
        if let Some(stream) = &mut source.stream {
            let mut processed = 0i32;
            // SAFETY: as above.
            unsafe {
                (api.al_get_sourcei)(source.name, AL_BUFFERS_PROCESSED, &mut processed);
            }
            for _ in 0..processed.max(0) {
                let Some((buffer, frames)) = stream.queued.pop_front() else {
                    break;
                };
                let mut released = buffer;
                // SAFETY: the processed buffer is unqueued and then released once.
                unsafe {
                    (api.al_source_unqueue_buffers)(source.name, 1, &mut released);
                    (api.al_delete_buffers)(1, &released);
                }
                stream.played_frames += frames;
            }
            // A stream that ran dry stops in OpenAL; it plays again as soon as frames arrive.
            if al_state != AL_PLAYING && !stream.queued.is_empty() {
                // SAFETY: as above.
                unsafe {
                    (api.al_source_play)(source.name);
                }
            }
            let pending: usize = stream.queued.iter().map(|(_, frames)| frames).sum();
            if pending <= stream.low_water {
                if stream.armed
                    && let Some(listener) = &stream.needs_samples_listener
                {
                    listeners.push(listener.clone());
                    stream.armed = false;
                }
            } else {
                stream.armed = true;
            }
            continue;
        }
        let mut finished = al_state != AL_PLAYING;
        if !finished && let Some(end) = source.end_offset {
            let mut seconds = 0.0f32;
            // SAFETY: as above.
            unsafe {
                (api.al_get_sourcef)(source.name, AL_SEC_OFFSET, &mut seconds);
            }
            if f64::from(seconds) >= end {
                // SAFETY: as above.
                unsafe {
                    (api.al_source_stop)(source.name);
                }
                finished = true;
            }
        }
        if finished {
            source.playing = false;
            if let Some(listener) = &source.ended_listener {
                listeners.push(listener.clone());
            }
        }
    }
    return listeners;
}

fn queue_openal_stream_samples(
    state: &mut OpenAlEngineState,
    source_id: i32,
    samples: &[f32],
) -> bool {
    let api = state.api;
    let Some(source) = state.sources.get(&source_id) else {
        return false;
    };
    let Some(stream) = &source.stream else {
        return false;
    };
    let channel_count = stream.channel_count;
    if !samples.len().is_multiple_of(channel_count) {
        return false;
    }
    let frames = samples.len() / channel_count;
    if frames == 0 {
        return true;
    }
    let Some(device) = state.devices.get(&source.device) else {
        return false;
    };
    make_openal_context_current(&api, device);
    // The first two channels play; a mono stream stays mono.
    let stereo = channel_count >= 2;
    let mut converted = Vec::with_capacity(frames * if stereo { 2 } else { 1 });
    for frame in samples.chunks_exact(channel_count) {
        converted.push(frame[0]);
        if stereo {
            converted.push(frame[1]);
        }
    }
    let name = source.name;
    let sample_rate = stream.sample_rate;
    let playing = source.playing;
    let mut buffer = 0u32;
    // SAFETY: the converted samples outlive the copy into the new buffer.
    unsafe {
        (api.al_gen_buffers)(1, &mut buffer);
        (api.al_buffer_data)(
            buffer,
            if stereo {
                AL_FORMAT_STEREO_FLOAT32
            } else {
                AL_FORMAT_MONO_FLOAT32
            },
            converted.as_ptr().cast(),
            (converted.len() * std::mem::size_of::<f32>()) as i32,
            sample_rate.round() as i32,
        );
        (api.al_source_queue_buffers)(name, 1, &buffer);
    }
    if let Some(stream) = state
        .sources
        .get_mut(&source_id)
        .and_then(|source| source.stream.as_mut())
    {
        stream.queued.push_back((buffer, frames));
    }
    if playing {
        let mut al_state = 0i32;
        // SAFETY: the source is live on the current context.
        unsafe {
            (api.al_get_sourcei)(name, AL_SOURCE_STATE, &mut al_state);
            if al_state != AL_PLAYING {
                (api.al_source_play)(name);
            }
        }
    }
    return true;
}

// Whether a bus below `bus_id` (through parents and sends) carries an effect. With `skip_self` the
// bus's own effect does not count.
fn reaches_openal_effect_bus(graph: &OpenAlGraph, bus_id: i32, skip_self: bool) -> bool {
    let Some(bus) = graph.buses.get(&bus_id) else {
        return false;
    };
    if !skip_self && bus.effect.is_some() {
        return true;
    }
    if bus
        .parent
        .is_some_and(|parent| reaches_openal_effect_bus(graph, parent, false))
    {
        return true;
    }
    return bus
        .sends
        .keys()
        .any(|send| reaches_openal_effect_bus(graph, *send, false));
}

fn release_openal_bus_effect(state: &OpenAlEngineState, device_id: i32, effect: &OpenAlBusEffect) {
    let api = state.api;
    let Some(device) = state.devices.get(&device_id) else {
        return;
    };
    make_openal_context_current(&api, device);
    // SAFETY: the slot and effect were created by this engine and are released once.
    unsafe {
        if let Some(delete_slots) = api.al_delete_auxiliary_effect_slots {
            delete_slots(1, &effect.slot);
        }
        if let Some(delete_effects) = api.al_delete_effects {
            delete_effects(1, &effect.effect);
        }
    }
}

fn set_openal_bus_effects(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    bus_id: i32,
    effects: &[AudioEffectRef],
) -> bool {
    let supported: Vec<&AudioEffectRef> = effects
        .iter()
        .filter(|effect| {
            is_openal_effect_kind_supported(
                effect.read().unwrap().audio_effect_fields().kind.as_str(),
            )
        })
        .collect();
    // Effects run in slots beside the dry path, so a bus holds at most one.
    if supported.len() > 1 {
        return false;
    }
    let Some(graph) = state.graphs.get(&graph_id) else {
        return false;
    };
    if !graph.buses.contains_key(&bus_id) {
        return false;
    }
    let device_id = graph.device;
    let Some(max_sends) = state.devices.get(&device_id).map(|device| device.max_sends) else {
        return false;
    };
    let api = state.api;
    let previous = get_openal_bus_mut(state, graph_id, bus_id).and_then(|bus| bus.effect.take());
    let mut created = None;
    if let Some(effect) = supported.first() {
        if let Some(device) = state.devices.get(&device_id) {
            make_openal_context_current(&api, device);
        }
        if let (Some((name, wet, dry)), Some(gen_slots), Some(sloti)) = (
            create_openal_reverb(&api, effect),
            api.al_gen_auxiliary_effect_slots,
            api.al_auxiliary_effect_sloti,
        ) {
            let mut slot = 0u32;
            // SAFETY: a fresh slot holding the new effect on the current context.
            unsafe {
                gen_slots(1, &mut slot);
                sloti(slot, AL_EFFECTSLOT_EFFECT, name as i32);
            }
            created = Some(OpenAlBusEffect {
                dry_share: dry,
                effect: name,
                slot,
                wet_share: wet,
            });
        }
    }
    let had_created = created.is_some();
    if let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) {
        bus.effect = created;
    }
    let routable = state
        .graphs
        .get(&graph_id)
        .is_some_and(|graph| is_openal_graph_routable(graph, max_sends));
    if !routable {
        // Refused: put the previous effect back and release the new one.
        let refused = get_openal_bus_mut(state, graph_id, bus_id).and_then(|bus| bus.effect.take());
        if let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) {
            bus.effect = previous;
        }
        if let Some(refused) = refused {
            release_openal_bus_effect(state, device_id, &refused);
        }
        return false;
    }
    if let Some(previous) = previous {
        release_openal_bus_effect(state, device_id, &previous);
    }
    apply_openal_graph(state, graph_id);
    return supported.is_empty() || had_created;
}

fn set_openal_bus_parent(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    bus_id: i32,
    parent: Option<i32>,
) -> bool {
    let Some(graph) = state.graphs.get(&graph_id) else {
        return false;
    };
    let Some(max_sends) = state
        .devices
        .get(&graph.device)
        .map(|device| device.max_sends)
    else {
        return false;
    };
    if !graph.buses.contains_key(&bus_id) {
        return false;
    }
    if let Some(parent) = parent
        && (!graph.buses.contains_key(&parent) || is_openal_bus_feeding(graph, parent, bus_id))
    {
        return false;
    }
    let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) else {
        return false;
    };
    let previous = std::mem::replace(&mut bus.parent, parent);
    if !state
        .graphs
        .get(&graph_id)
        .is_some_and(|graph| is_openal_graph_routable(graph, max_sends))
    {
        if let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) {
            bus.parent = previous;
        }
        return false;
    }
    apply_openal_graph(state, graph_id);
    return true;
}

fn set_openal_bus_send(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    bus_id: i32,
    target: i32,
    gain: f32,
) -> bool {
    let Some(graph) = state.graphs.get(&graph_id) else {
        return false;
    };
    let Some(max_sends) = state
        .devices
        .get(&graph.device)
        .map(|device| device.max_sends)
    else {
        return false;
    };
    if bus_id == target || !graph.buses.contains_key(&bus_id) || !graph.buses.contains_key(&target)
    {
        return false;
    }
    let level = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
    if level > 0.0 && is_openal_bus_feeding(graph, target, bus_id) {
        return false;
    }
    let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) else {
        return false;
    };
    let previous = if level > 0.0 {
        bus.sends.insert(target, level)
    } else {
        bus.sends.remove(&target)
    };
    if !state
        .graphs
        .get(&graph_id)
        .is_some_and(|graph| is_openal_graph_routable(graph, max_sends))
    {
        if let Some(bus) = get_openal_bus_mut(state, graph_id, bus_id) {
            match previous {
                Some(previous) => {
                    bus.sends.insert(target, previous);
                }
                None => {
                    bus.sends.remove(&target);
                }
            }
        }
        return false;
    }
    apply_openal_graph(state, graph_id);
    return true;
}

fn set_openal_device_suspended(state: &mut OpenAlEngineState, device_id: i32, suspended: bool) {
    let api = state.api;
    let Some(device) = state.devices.get_mut(&device_id) else {
        return;
    };
    if suspended {
        if let Some(resumed) = device.resumed_at.take() {
            device.elapsed_before_resume += resumed.elapsed();
        }
        if let Some(pause) = api.alc_device_pause_soft {
            // SAFETY: the device is live.
            unsafe { pause(device.device.0) };
        }
    } else {
        if device.resumed_at.is_none() {
            device.resumed_at = Some(Instant::now());
        }
        if let Some(resume) = api.alc_device_resume_soft {
            // SAFETY: the device is live.
            unsafe { resume(device.device.0) };
        }
    }
}

fn set_openal_filter_gain(api: &OpenAlApi, filter: u32, gain: f32) {
    let Some(filterf) = api.al_filterf else {
        return;
    };
    if filter == 0 {
        return;
    }
    // SAFETY: the filter is live on the current context. OpenAL holds filter gains to [0, 1].
    unsafe {
        filterf(filter, AL_LOWPASS_GAIN, gain.clamp(0.0, 1.0));
        filterf(filter, AL_LOWPASS_GAINHF, 1.0);
    }
}

// One listener per OpenAL context: graphs on the same device share it.
fn set_openal_graph_listener(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    listener: &AudioListener,
) -> bool {
    let Some(device) = state
        .graphs
        .get(&graph_id)
        .and_then(|graph| state.devices.get(&graph.device))
    else {
        return false;
    };
    let api = state.api;
    make_openal_context_current(&api, device);
    let orientation = [
        listener.forward_x,
        listener.forward_y,
        listener.forward_z,
        listener.up_x,
        listener.up_y,
        listener.up_z,
    ];
    // SAFETY: the context is current and the orientation outlives the call.
    unsafe {
        (api.al_listener3f)(AL_POSITION, listener.x, listener.y, listener.z);
        (api.al_listenerfv)(AL_ORIENTATION, orientation.as_ptr());
    }
    return true;
}

fn set_openal_source_emitter(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    source_id: i32,
    emitter: Option<&AudioEmitter>,
) -> bool {
    let Some(graph_device) = state.graphs.get(&graph_id).map(|graph| graph.device) else {
        return false;
    };
    let Some(source) = state.sources.get_mut(&source_id) else {
        return false;
    };
    if source.device != graph_device {
        return false;
    }
    source.emitter = emitter.cloned();
    apply_openal_source(state, source_id);
    return true;
}

fn set_openal_source_rate(state: &mut OpenAlEngineState, source_id: i32, rate: f32) {
    let Some(source) = state.sources.get(&source_id) else {
        return;
    };
    let Some(device) = state.devices.get(&source.device) else {
        return;
    };
    let api = state.api;
    make_openal_context_current(&api, device);
    let pitch = if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        1.0
    };
    // SAFETY: the source is live on the current context.
    unsafe {
        (api.al_sourcef)(source.name, AL_PITCH, pitch);
    }
}

fn set_openal_source_route(
    state: &mut OpenAlEngineState,
    graph_id: i32,
    source_id: i32,
    bus: Option<i32>,
) {
    let Some(graph) = state.graphs.get(&graph_id) else {
        return;
    };
    if bus.is_some_and(|bus| !graph.buses.contains_key(&bus)) {
        return;
    }
    let device = graph.device;
    let Some(source) = state.sources.get_mut(&source_id) else {
        return;
    };
    if source.device != device {
        return;
    }
    source.route = Some(OpenAlRoute {
        bus,
        graph: graph_id,
    });
    apply_openal_source(state, source_id);
}

fn start_openal_source(state: &mut OpenAlEngineState, source_id: i32, offset: f64, duration: f64) {
    let api = state.api;
    let Some(source) = state.sources.get_mut(&source_id) else {
        return;
    };
    let Some(device) = state.devices.get(&source.device) else {
        return;
    };
    make_openal_context_current(&api, device);
    source.playing = true;
    if source.stream.is_some() {
        // A stream plays from its queue head; offset and duration name no position in it.
        // SAFETY: the source is live on the current context.
        unsafe {
            (api.al_source_play)(source.name);
        }
        return;
    }
    let offset = offset.max(0.0);
    source.end_offset = (duration > 0.0).then_some(offset + duration);
    // SAFETY: as above.
    unsafe {
        (api.al_source_stop)(source.name);
        (api.al_sourcef)(source.name, AL_SEC_OFFSET, offset as f32);
        (api.al_source_play)(source.name);
    }
}

fn step_openal_fades(state: &mut OpenAlEngineState, only: Option<i32>) {
    let graphs: Vec<(i32, i32)> = state
        .graphs
        .iter()
        .filter(|(handle, _)| only.is_none_or(|only| only == **handle))
        .map(|(handle, graph)| (*handle, graph.device))
        .collect();
    for (graph_id, device) in graphs {
        let now = get_openal_device_time(state, device);
        let mut moved = false;
        if let Some(graph) = state.graphs.get_mut(&graph_id) {
            for bus in graph.buses.values_mut() {
                let Some(fade) = &bus.fade else {
                    continue;
                };
                let progress = ((now - fade.start) / fade.duration).clamp(0.0, 1.0) as f32;
                bus.gain = fade.from + (fade.to - fade.from) * progress;
                if progress >= 1.0 {
                    bus.fade = None;
                }
                moved = true;
            }
        }
        if moved {
            apply_openal_graph(state, graph_id);
        }
    }
}

fn stop_openal_source(state: &mut OpenAlEngineState, source_id: i32) {
    let api = state.api;
    let Some(source) = state.sources.get_mut(&source_id) else {
        return;
    };
    let Some(device) = state.devices.get(&source.device) else {
        return;
    };
    make_openal_context_current(&api, device);
    source.playing = false;
    // SAFETY: the source is live on the current context. A stream keeps its queue, so it pauses.
    unsafe {
        if source.stream.is_some() {
            (api.al_source_pause)(source.name);
        } else {
            (api.al_source_stop)(source.name);
        }
    }
}

fn take_openal_handle(state: &mut OpenAlEngineState) -> i32 {
    let handle = state.next_handle;
    state.next_handle += 1;
    return handle;
}

// SAFETY: OpenAL Soft's devices and contexts may be used from any thread; the engine serialises every
// call that names one behind its state lock.
unsafe impl Send for AlcPointer {}

// SAFETY: as above.
unsafe impl Sync for AlcPointer {}
