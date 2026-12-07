//! SDL core-backed native services with an explicit owner and pump.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state, sugar-delegates) Native services own opaque SDL values, a monotonic millisecond clock, capability closure state, and explicit native teardown

#[cfg(any(
    feature = "audio",
    feature = "clipboard",
    all(unix, feature = "preferences"),
    feature = "timers"
))]
use std::collections::BTreeMap;
use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
#[cfg(all(unix, feature = "filesystem"))]
use std::io::{Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;
#[cfg(all(unix, feature = "filesystem"))]
use std::os::unix::fs::PermissionsExt;
#[cfg(all(unix, feature = "filesystem"))]
use std::path::Path;
use std::path::PathBuf;
use std::pin::Pin;
use std::rc::Rc;
#[cfg(any(
    feature = "clipboard",
    all(unix, feature = "preferences"),
    feature = "timers"
))]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Wake, Waker};
use std::thread::ThreadId;
#[cfg(feature = "timers")]
use std::time::Instant;
#[cfg(feature = "timers")]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(feature = "audio")]
use flight_host::AudioDeviceHandle;
use flight_host::{HostSpawnCapability, ProviderRef};
#[cfg(feature = "timers")]
use flight_host::{HostTimerCapability, TimerHandle};

#[cfg(feature = "dialogs")]
use crate::service_dialogs::{
    ServiceDialogs, create_service_dialog_capabilities, create_service_dialogs,
    pump_service_dialogs, shutdown_service_dialogs,
};
#[cfg(feature = "clipboard")]
use flight_clipboard::{
    HostClipboardCapabilities, HostClipboardChangeCapability, HostClipboardTextCapability,
};
#[cfg(feature = "dialogs")]
use flight_dialog::HostDialogCapabilities;
#[cfg(any(feature = "clipboard", all(unix, feature = "filesystem")))]
use flight_entity::{FlightError, FlightErrorKind};
#[cfg(feature = "filesystem")]
use flight_filesystem::HostFileSystemCapabilities;
#[cfg(all(unix, feature = "filesystem"))]
use flight_filesystem::{
    FileAccessMode, FileAtomicWriteData, FileEntry, FileStat, FileSystemProviderFuture,
    FileWalkOptions, HostFileSystemCapability,
};
#[cfg(feature = "audio")]
use flight_host_audio_mixer::{
    SoftwareAudioCommand, SoftwareAudioDeviceStatus, SoftwareAudioMixer,
    create_software_audio_mixer, create_software_audio_mixer_capabilities,
    dispatch_software_audio_mixer_callbacks, dispose_software_audio_mixer,
    get_software_audio_device_status, mix_software_audio_frames, set_software_audio_device_status,
    take_software_audio_mixer_commands,
};
#[cfg(feature = "audio")]
use flight_media::HostAudioCapabilities;
use flight_media::{
    HostAudioCapabilities, HostAudioDeviceCapability, HostAudioMixerCapability,
    HostAudioStreamCapability,
};
#[cfg(feature = "preferences")]
use flight_preferences::HostPreferencesCapabilities;
#[cfg(all(unix, feature = "preferences"))]
use flight_preferences::{
    HostPreferencesCapability, HostPreferencesChangeCapability, StorageChange,
    StorageClearFailureReason, StorageGetItemFailureReason, StorageMutationErr,
    StorageMutationOutcome, StorageRemoveItemFailureReason, StorageSetItemFailureReason,
    StorageValueErr, StorageValueOk, StorageValueOutcome,
};
#[cfg(feature = "audio")]
use sdl3::sys::audio as sdl_audio;

#[cfg(all(unix, feature = "filesystem"))]
use flight_stream::{AbortSignal, is_abort_signal_aborted};
#[cfg(all(unix, feature = "filesystem"))]
use rustix::fs::{FileType, OFlags};

#[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
use crate::service_storage::{ServiceStorage, open_service_storage};
#[cfg(all(unix, feature = "filesystem"))]
use crate::service_storage::{
    relative_path, service_storage_file, service_storage_metadata,
    service_storage_remove_directory, service_storage_rename,
};
#[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
use crate::service_storage::{
    service_storage_directory, service_storage_entries, service_storage_read_text,
    service_storage_remove_file, service_storage_write_atomic,
};

/// Options for one isolated native-service owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdlServiceHostOptions {
    /// Absolute sandbox root used by filesystem and preferences capabilities.
    pub storage_root: PathBuf,
    /// One logical preferences namespace below `storage_root`.
    pub preferences_namespace: String,
}

/// Stable creation, pump, or teardown failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdlServiceFailure {
    pub kind: SdlServiceFailureKind,
    pub message: String,
}

/// The service stage that refused an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdlServiceFailureKind {
    Audio,
    Disposed,
    Initialization,
    Namespace,
    StorageRoot,
    Thread,
}

/// Native readiness of one logical Flight audio device.
#[cfg(feature = "audio")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SdlAudioDeviceStatus {
    Failed(String),
    Invalid,
    Pending,
    Ready,
}

struct ServiceProviderIdentity;

type ServiceFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

struct ServiceExecutor {
    // Workers can enqueue, but only the service owner can poll. None closes the queue.
    incoming: Arc<Mutex<Option<Vec<ServiceFuture>>>>,
    tasks: VecDeque<ServiceTask>,
}

struct ServiceTask {
    future: ServiceFuture,
    ready: Arc<ServiceTaskWake>,
}

struct ServiceTaskWake(AtomicBool);

#[cfg(feature = "timers")]
struct ScheduledTimer {
    callback: Arc<dyn Fn() + Send + Sync>,
    cancelled: Arc<AtomicBool>,
    deadline: Instant,
    interval: Option<Duration>,
}

struct ServiceState {
    alive: AtomicBool,
    provider: ProviderRef,
    #[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
    storage: ServiceStorage,
    #[cfg(all(unix, feature = "preferences"))]
    preferences_namespace: String,
    #[cfg(feature = "audio")]
    audio: Arc<SoftwareAudioMixer>,
    #[cfg(feature = "clipboard")]
    clipboard_commands: Mutex<Vec<ClipboardCommand>>,
    #[cfg(feature = "clipboard")]
    clipboard_changed: AtomicBool,
    #[cfg(feature = "clipboard")]
    clipboard_subscribers: Mutex<BTreeMap<u64, Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(feature = "clipboard")]
    next_clipboard_subscriber: AtomicU64,
    #[cfg(all(unix, feature = "preferences"))]
    next_preferences_subscription: AtomicU64,
    #[cfg(all(unix, feature = "preferences"))]
    preferences_change_alive: AtomicBool,
    #[cfg(all(unix, feature = "preferences"))]
    preferences_subscribers: Mutex<BTreeMap<u64, Arc<dyn Fn(&StorageChange) + Send + Sync>>>,
    #[cfg(feature = "timers")]
    next_timer: AtomicU64,
    #[cfg(feature = "timers")]
    timers: Mutex<BTreeMap<u64, ScheduledTimer>>,
}

struct SdlServiceNativeState {
    sdl: Option<sdl3::Sdl>,
    #[cfg(feature = "dialogs")]
    dialogs: Arc<ServiceDialogs>,
    #[cfg(feature = "audio")]
    audio: Option<sdl3::AudioSubsystem>,
    #[cfg(feature = "audio")]
    audio_streams: BTreeMap<i32, SdlPlaybackStream>,
    #[cfg(feature = "clipboard")]
    clipboard_watch: Option<sdl3::event::EventWatch<ClipboardWatch>>,
    #[cfg(feature = "clipboard")]
    _clipboard_events: Option<sdl3::EventSubsystem>,
    #[cfg(any(feature = "clipboard", feature = "dialogs"))]
    video: Option<sdl3::VideoSubsystem>,
}

#[cfg(feature = "audio")]
enum AudioCommand {
    Destroy(AudioDeviceHandle),
    Open(AudioDeviceHandle, f32),
    Resume(AudioDeviceHandle),
}

#[cfg(feature = "audio")]
struct AudioBufferState {
    channels: Vec<Vec<f32>>,
    device: AudioDeviceHandle,
    length: usize,
    sample_rate: f32,
}

#[cfg(feature = "audio")]
struct AudioBusState {
    fade: Option<AudioFade>,
    gain: f32,
    pan: f32,
}

#[cfg(feature = "audio")]
#[derive(Clone, Copy)]
struct AudioFade {
    end_frame: u64,
    from: f32,
    start_frame: u64,
    to: f32,
}

#[cfg(feature = "audio")]
struct AudioDeviceState {
    rendered_frames: u64,
    sample_rate: f32,
    status: SdlAudioDeviceStatus,
}

#[cfg(feature = "audio")]
struct AudioGraphState {
    buffers: BTreeMap<i32, AudioBufferState>,
    buses: BTreeMap<i32, (AudioMixerGraphHandle, AudioBusState)>,
    commands: Vec<AudioCommand>,
    devices: BTreeMap<i32, AudioDeviceState>,
    graphs: BTreeMap<i32, (AudioDeviceHandle, f32)>,
    pending_callbacks: Vec<(i32, Arc<dyn Fn() + Send + Sync>)>,
    sources: BTreeMap<i32, AudioSourceState>,
}

#[cfg(feature = "audio")]
#[derive(Clone, Copy)]
enum AudioRoute {
    Bus(AudioMixerGraphHandle, AudioBusNodeHandle),
    Default(AudioMixerGraphHandle),
}

#[cfg(feature = "audio")]
struct AudioSourceState {
    buffer: AudioBufferHandle,
    device: AudioDeviceHandle,
    duration_frames: Option<f64>,
    ended: Option<Arc<dyn Fn() + Send + Sync>>,
    gain: f32,
    pan: f32,
    playback_rate: f32,
    playing: bool,
    position: f64,
    route: Option<AudioRoute>,
    stream: Option<AudioStreamQueue>,
}

/// Queued interleaved PCM behind a stream source. `cursor` is the fractional frame within the
/// queue the next output frame reads; frames behind it are drained after each mix and counted in
/// `played`.
#[cfg(feature = "audio")]
struct AudioStreamQueue {
    channels: usize,
    cursor: f64,
    played: usize,
    sample_rate: f32,
    samples: std::collections::VecDeque<f32>,
}

#[cfg(feature = "audio")]
struct SdlMixerCallback {
    device: AudioDeviceHandle,
    mixer: Arc<SoftwareAudioMixer>,
}

#[cfg(feature = "audio")]
struct SdlPlaybackStream {
    stream: std::ptr::NonNull<sdl_audio::SDL_AudioStream>,
    _callback: Box<SdlMixerCallback>,
}

#[cfg(feature = "clipboard")]
struct ClipboardWatch(Arc<ServiceState>);

#[cfg(feature = "clipboard")]
enum ClipboardCommand {
    Get(futures::channel::oneshot::Sender<Result<String, FlightError>>),
    Has(futures::channel::oneshot::Sender<Result<bool, FlightError>>),
    Set(
        String,
        futures::channel::oneshot::Sender<Result<bool, FlightError>>,
    ),
}

/// Owns SDL core service state. Capability borrows remain valid only until destruction.
pub struct SdlServiceHost {
    created_thread: ThreadId,
    native: SdlServiceNativeState,
    state: Arc<ServiceState>,
    #[cfg(feature = "audio")]
    audio_capabilities: HostAudioCapabilities,
    #[cfg(feature = "clipboard")]
    clipboard_capabilities: HostClipboardCapabilities,
    #[cfg(feature = "dialogs")]
    dialog_capabilities: HostDialogCapabilities,
    #[cfg(feature = "filesystem")]
    file_system_capabilities: HostFileSystemCapabilities,
    #[cfg(feature = "preferences")]
    preferences_capabilities: HostPreferencesCapabilities,
    executor: ServiceExecutor,
    spawn_capability: HostSpawnCapability,
    #[cfg(feature = "timers")]
    timer_capability: HostTimerCapability,
    _not_send: PhantomData<Rc<()>>,
}

#[cfg(feature = "audio")]
fn create_audio_buffer(
    state: &ServiceState,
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
    let mut audio = state.audio.lock().unwrap();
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

#[cfg(feature = "audio")]
fn create_audio_bus(
    state: &ServiceState,
    graph: AudioMixerGraphHandle,
    gain: f32,
    pan: f32,
) -> AudioBusNodeHandle {
    let handle = AudioBusNodeHandle(allocate_audio_handle(state));
    let mut audio = state.audio.lock().unwrap();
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
            },
        ),
    );
    return handle;
}

#[cfg(feature = "audio")]
fn create_audio_capabilities(
    state: &Arc<ServiceState>,
    audio_available: bool,
) -> HostAudioCapabilities {
    if !audio_available {
        return HostAudioCapabilities::default();
    }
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
    let create_stream_state = state.clone();
    let pending_state = state.clone();
    let position_state = state.clone();
    let queue_state = state.clone();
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
                    .audio
                    .lock()
                    .unwrap()
                    .buffers
                    .remove(&buffer.0);
            }),
            destroy_device: Arc::new(move |device| {
                destroy_audio_device(&destroy_device_state, device);
            }),
            destroy_source: Arc::new(move |source| {
                let mut audio = destroy_source_state.audio.lock().unwrap();
                audio.sources.remove(&source.0);
                audio.pending_callbacks.retain(|(id, _)| *id != source.0);
            }),
            fade_source_gain: None,
            get_device_time: Arc::new(move |device| audio_device_time(&time_state, device)),
            on_source_ended: Arc::new(move |source, listener| {
                if let Some(source) = ended_state.audio.lock().unwrap().sources.get_mut(&source.0) {
                    source.ended = listener;
                }
            }),
            resume_device: Arc::new(move |device| {
                let mut audio = resume_state.audio.lock().unwrap();
                if resume_state.alive.load(Ordering::Acquire)
                    && audio.devices.contains_key(&device.0)
                {
                    audio.commands.push(AudioCommand::Resume(device));
                }
            }),
            set_source_gain: Arc::new(move |source, gain| {
                if let Some(source) = gain_state.audio.lock().unwrap().sources.get_mut(&source.0) {
                    source.gain = gain.max(0.0);
                }
            }),
            set_source_pan: Arc::new(move |source, pan| {
                if let Some(source) = pan_state.audio.lock().unwrap().sources.get_mut(&source.0) {
                    source.pan = pan.clamp(-1.0, 1.0);
                }
            }),
            set_source_playback_rate: Arc::new(move |source, rate| {
                if let Some(source) = rate_state.audio.lock().unwrap().sources.get_mut(&source.0) {
                    source.playback_rate = rate.max(0.0);
                }
            }),
            start_source: Arc::new(move |source, offset, duration| {
                start_audio_source(&start_state, source, offset, duration);
            }),
            stop_source: Arc::new(move |source| {
                if let Some(source) = stop_state.audio.lock().unwrap().sources.get_mut(&source.0) {
                    source.playing = false;
                }
            }),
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
                    master_state.audio.lock().unwrap().graphs.get_mut(&graph.0)
                {
                    *master = gain.max(0.0);
                }
            }),
            route_source_to_bus: Arc::new(move |graph, source, bus| {
                set_audio_route(&route_bus_state, graph, source, Some(bus));
            }),
            unroute_source: Arc::new(move |graph, source| {
                let mut audio = unroute_state.audio.lock().unwrap();
                if let Some(source) = audio.sources.get_mut(&source.0)
                    && matches!(source.route, Some(AudioRoute::Bus(route, _) | AudioRoute::Default(route)) if route == graph)
                {
                    source.route = None;
                }
            }),
            route_source_to_default: Arc::new(move |graph, source| {
                set_audio_route(&route_default_state, graph, source, None);
            }),
        }),
        stream: Some(HostAudioStreamCapability {
            provider: state.provider.clone(),
            create_stream_source: Arc::new(move |device, channels, sample_rate| {
                create_audio_stream_source(&create_stream_state, device, channels, sample_rate)
            }),
            get_stream_pending_length: Arc::new(move |source| {
                let audio = pending_state.audio.lock().unwrap();
                audio
                    .sources
                    .get(&source.0)
                    .and_then(|source| source.stream.as_ref())
                    .map_or(0, |stream| {
                        (stream.samples.len() / stream.channels)
                            .saturating_sub(stream.cursor.floor() as usize)
                    })
            }),
            get_stream_position: Arc::new(move |source| {
                let audio = position_state.audio.lock().unwrap();
                audio
                    .sources
                    .get(&source.0)
                    .and_then(|source| source.stream.as_ref())
                    .map_or(0, |stream| stream.played)
            }),
            queue_stream_samples: Arc::new(move |source, samples| {
                let mut audio = queue_state.audio.lock().unwrap();
                let Some(stream) = audio
                    .sources
                    .get_mut(&source.0)
                    .and_then(|source| source.stream.as_mut())
                else {
                    return false;
                };
                if samples.len() % stream.channels != 0 {
                    return false;
                }
                stream.samples.extend(samples.iter().copied());
                return true;
            }),
        }),
    };
}

#[cfg(feature = "audio")]
fn create_audio_device(state: &ServiceState, sample_rate: f32) -> AudioDeviceHandle {
    if !sample_rate.is_finite() || sample_rate <= 0.0 {
        return AudioDeviceHandle(0);
    }
    let handle = AudioDeviceHandle(allocate_audio_handle(state));
    if handle.0 == 0 {
        return handle;
    }
    let mut audio = state.audio.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return AudioDeviceHandle(0);
    }
    audio.devices.insert(
        handle.0,
        AudioDeviceState {
            rendered_frames: 0,
            sample_rate,
            status: SdlAudioDeviceStatus::Pending,
        },
    );
    audio.commands.push(AudioCommand::Open(handle, sample_rate));
    return handle;
}

#[cfg(feature = "audio")]
fn create_audio_graph(
    state: &ServiceState,
    device: AudioDeviceHandle,
    gain: f32,
) -> AudioMixerGraphHandle {
    let handle = AudioMixerGraphHandle(allocate_audio_handle(state));
    let mut audio = state.audio.lock().unwrap();
    if handle.0 == 0 || !audio.devices.contains_key(&device.0) {
        return AudioMixerGraphHandle(0);
    }
    audio.graphs.insert(handle.0, (device, gain.max(0.0)));
    return handle;
}

#[cfg(feature = "audio")]
fn create_audio_source(
    state: &ServiceState,
    device: AudioDeviceHandle,
    buffer: AudioBufferHandle,
) -> AudioSourceHandle {
    let handle = AudioSourceHandle(allocate_audio_handle(state));
    let mut audio = state.audio.lock().unwrap();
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
            gain: 1.0,
            pan: 0.0,
            playback_rate: 1.0,
            playing: false,
            position: 0.0,
            route: None,
            stream: None,
        },
    );
    return handle;
}

#[cfg(feature = "audio")]
fn create_audio_stream_source(
    state: &ServiceState,
    device: AudioDeviceHandle,
    channels: usize,
    sample_rate: f32,
) -> AudioSourceHandle {
    if channels == 0 || !(sample_rate > 0.0 && sample_rate.is_finite()) {
        return AudioSourceHandle(0);
    }
    let handle = AudioSourceHandle(allocate_audio_handle(state));
    let mut audio = state.audio.lock().unwrap();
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
            gain: 1.0,
            pan: 0.0,
            playback_rate: 1.0,
            playing: false,
            position: 0.0,
            route: None,
            stream: Some(AudioStreamQueue {
                channels,
                cursor: 0.0,
                played: 0,
                sample_rate,
                samples: std::collections::VecDeque::new(),
            }),
        },
    );
    return handle;
}

#[cfg(feature = "clipboard")]
fn create_clipboard_capabilities(
    state: &Arc<ServiceState>,
    video_available: bool,
    watch_available: bool,
) -> HostClipboardCapabilities {
    if !video_available {
        return HostClipboardCapabilities::default();
    }
    let clear_state = state.clone();
    let has_state = state.clone();
    let read_state = state.clone();
    let write_state = state.clone();
    let subscribe_state = state.clone();
    return HostClipboardCapabilities {
        change: watch_available.then(|| HostClipboardChangeCapability {
            subscribe: Some(Arc::new(move |callback| {
                let mut subscribers = subscribe_state.clipboard_subscribers.lock().unwrap();
                if !subscribe_state.alive.load(Ordering::Acquire) {
                    return Arc::new(|| {});
                }
                let id = subscribe_state
                    .next_clipboard_subscriber
                    .fetch_add(1, Ordering::Relaxed);
                subscribers.insert(id, callback);
                let release_state = Arc::downgrade(&subscribe_state);
                Arc::new(move || {
                    if let Some(state) = release_state.upgrade() {
                        let removed = state.clipboard_subscribers.lock().unwrap().remove(&id);
                        drop(removed);
                    }
                })
            })),
        }),
        text: Some(HostClipboardTextCapability {
            clear: Arc::new(move || clipboard_set_future(&clear_state, String::new())),
            has_text: Arc::new(move || clipboard_has_future(&has_state)),
            read_text: Arc::new(move || clipboard_get_future(&read_state)),
            write_text: Arc::new(move |text| clipboard_set_future(&write_state, text)),
        }),
        ..HostClipboardCapabilities::default()
    };
}

#[cfg(all(unix, feature = "filesystem"))]
fn create_file_system_capabilities(state: &Arc<ServiceState>) -> HostFileSystemCapabilities {
    let append_state = state.clone();
    let access_state = state.clone();
    let copy_state = state.clone();
    let directory_exists_state = state.clone();
    let file_exists_state = state.clone();
    let make_directory_state = state.clone();
    let read_binary_state = state.clone();
    let read_range_state = state.clone();
    let read_directory_state = state.clone();
    let read_recursive_state = state.clone();
    let read_text_state = state.clone();
    let remove_directory_state = state.clone();
    let remove_file_state = state.clone();
    let rename_state = state.clone();
    let stat_state = state.clone();
    let write_binary_state = state.clone();
    let write_atomic_state = state.clone();
    let write_text_state = state.clone();
    return HostFileSystemCapabilities {
        access: Some(HostFileSystemCapability {
            provider: state.provider.clone(),
            append_text_file: Some(Arc::new(move |path, text, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| append_sandboxed_text(&append_state, path, text));
                provider_future(result)
            })),
            can_access_file: Some(Arc::new(move |path, mode| {
                let result = can_access_sandboxed(&access_state, path, mode);
                provider_future(result)
            })),
            copy: Some(Arc::new(move |from, to| {
                let result = copy_sandboxed(&copy_state, from, to);
                provider_future(result)
            })),
            directory_exists: Some(Arc::new(move |path| {
                let result = resolve_sandbox_path(&directory_exists_state, path)
                    .and_then(|path| storage_exists(&directory_exists_state, &path, true));
                provider_future(result)
            })),
            file_exists: Some(Arc::new(move |path| {
                let result = resolve_sandbox_path(&file_exists_state, path)
                    .and_then(|path| storage_exists(&file_exists_state, &path, false));
                provider_future(result)
            })),
            get_file_system_usage: None,
            make_directory: Some(Arc::new(move |path| {
                let result = resolve_sandbox_path(&make_directory_state, path)
                    .and_then(|path| {
                        service_storage_directory(&make_directory_state.storage, &path, true)
                            .map_err(file_system_error)
                    })
                    .map(|_| true);
                provider_future(result)
            })),
            open_file_read_stream: None,
            open_file_write_stream: None,
            read_binary_file: Some(Arc::new(move |path, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| read_sandboxed_binary(&read_binary_state, path));
                provider_future(result)
            })),
            read_binary_file_range: Some(Arc::new(move |path, offset, length, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| read_sandboxed_range(&read_range_state, path, offset, length));
                provider_future(result)
            })),
            read_directory: Some(Arc::new(move |path, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| read_sandboxed_directory(&read_directory_state, path));
                provider_future(result)
            })),
            read_directory_recursive: Some(Arc::new(move |path, options| {
                let result = read_sandboxed_recursive(&read_recursive_state, path, options);
                provider_future(result)
            })),
            read_text_file: Some(Arc::new(move |path, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| read_sandboxed_text(&read_text_state, path));
                provider_future(result)
            })),
            remove_directory: Some(Arc::new(move |path, recursive| {
                let result = remove_sandboxed_directory(
                    &remove_directory_state,
                    path,
                    recursive.unwrap_or(false),
                );
                provider_future(result)
            })),
            remove_file: Some(Arc::new(move |path| {
                let result = remove_sandboxed_file(&remove_file_state, path);
                provider_future(result)
            })),
            rename: Some(Arc::new(move |from, to| {
                let result = rename_sandboxed(&rename_state, from, to);
                provider_future(result)
            })),
            stat_file: Some(Arc::new(move |path| {
                let result = stat_sandboxed(&stat_state, path);
                provider_future(result)
            })),
            write_binary_file: Some(Arc::new(move |path, data, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| write_sandboxed(&write_binary_state, path, data));
                provider_future(result)
            })),
            write_file_atomic: Some(Arc::new(move |path, data, signal| {
                let bytes = match data {
                    FileAtomicWriteData::Bytes(value) => value.data,
                    FileAtomicWriteData::Text(value) => value.data.as_bytes(),
                };
                let result = check_file_signal(signal)
                    .and_then(|()| write_sandboxed_atomic(&write_atomic_state, path, bytes));
                provider_future(result)
            })),
            write_text_file: Some(Arc::new(move |path, text, signal| {
                let result = check_file_signal(signal)
                    .and_then(|()| write_sandboxed(&write_text_state, path, text.as_bytes()));
                provider_future(result)
            })),
        }),
    };
}

#[cfg(all(unix, feature = "preferences"))]
fn create_preferences_capabilities(
    state: &Arc<ServiceState>,
) -> Result<HostPreferencesCapabilities, SdlServiceFailure> {
    service_storage_directory(&state.storage, &preferences_root(state), true)
        .map_err(|error| service_failure(SdlServiceFailureKind::StorageRoot, error))?;
    let clear_state = state.clone();
    let get_state = state.clone();
    let keys_state = state.clone();
    let remove_state = state.clone();
    let set_state = state.clone();
    let destroy_state = state.clone();
    let subscribe_state = state.clone();
    return Ok(HostPreferencesCapabilities {
        change: Some(HostPreferencesChangeCapability {
            provider: state.provider.clone(),
            destroy: Arc::new(move || {
                let mut subscribers = destroy_state.preferences_subscribers.lock().unwrap();
                destroy_state
                    .preferences_change_alive
                    .store(false, Ordering::Release);
                let removed = std::mem::take(&mut *subscribers);
                drop(subscribers);
                drop(removed);
            }),
            subscribe: Arc::new(move |callback| {
                let mut subscribers = subscribe_state.preferences_subscribers.lock().unwrap();
                if !subscribe_state.alive.load(Ordering::Acquire)
                    || !subscribe_state
                        .preferences_change_alive
                        .load(Ordering::Acquire)
                {
                    return None;
                }
                let id = subscribe_state
                    .next_preferences_subscription
                    .fetch_add(1, Ordering::AcqRel);
                subscribers.insert(id, callback);
                let release_state = subscribe_state.clone();
                return Some(Arc::new(move || {
                    release_state
                        .preferences_subscribers
                        .lock()
                        .unwrap()
                        .remove(&id);
                }));
            }),
        }),
        local: Some(HostPreferencesCapability {
            clear: Arc::new(move || clear_preferences(&clear_state)),
            get_item: Arc::new(move |key| get_preference(&get_state, key)),
            keys: Arc::new(move || list_preference_keys(&keys_state)),
            provider: state.provider.clone(),
            remove_item: Arc::new(move |key| remove_preference(&remove_state, key)),
            set_item: Arc::new(move |key, value| set_preference(&set_state, key, value)),
        }),
        persistence_query: None,
        persistence_request: None,
    });
}

/// Creates an isolated native-service owner on the calling thread.
pub fn create_sdl_service_host(
    options: &SdlServiceHostOptions,
) -> Result<SdlServiceHost, SdlServiceFailure> {
    validate_service_options(options)?;
    #[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
    let storage = open_service_storage(&options.storage_root)
        .map_err(|error| service_failure(SdlServiceFailureKind::StorageRoot, error))?;
    let sdl = sdl3::init()
        .map_err(|error| service_failure(SdlServiceFailureKind::Initialization, error))?;
    #[cfg(feature = "audio")]
    let audio = sdl.audio().ok();
    #[cfg(any(feature = "clipboard", feature = "dialogs"))]
    let video = sdl.video().ok();
    let provider: ProviderRef = Arc::new(ServiceProviderIdentity);
    let state = Arc::new(ServiceState {
        alive: AtomicBool::new(true),
        provider: provider.clone(),
        #[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
        storage,
        #[cfg(all(unix, feature = "preferences"))]
        preferences_namespace: options.preferences_namespace.clone(),
        #[cfg(feature = "audio")]
        audio: create_software_audio_mixer(&provider),
        #[cfg(feature = "clipboard")]
        clipboard_commands: Mutex::new(Vec::new()),
        #[cfg(feature = "clipboard")]
        clipboard_changed: AtomicBool::new(false),
        #[cfg(feature = "clipboard")]
        clipboard_subscribers: Mutex::new(BTreeMap::new()),
        #[cfg(feature = "clipboard")]
        next_clipboard_subscriber: AtomicU64::new(1),
        #[cfg(all(unix, feature = "preferences"))]
        next_preferences_subscription: AtomicU64::new(1),
        #[cfg(all(unix, feature = "preferences"))]
        preferences_change_alive: AtomicBool::new(true),
        #[cfg(all(unix, feature = "preferences"))]
        preferences_subscribers: Mutex::new(BTreeMap::new()),
        #[cfg(feature = "timers")]
        next_timer: AtomicU64::new(1),
        #[cfg(feature = "timers")]
        timers: Mutex::new(BTreeMap::new()),
    });
    let executor = ServiceExecutor::new();
    let spawn_capability = executor.spawn_capability(&state.provider);
    #[cfg(feature = "timers")]
    let timer_capability = create_timer_capability(&state);
    #[cfg(all(unix, feature = "filesystem"))]
    let file_system_capabilities = create_file_system_capabilities(&state);
    #[cfg(all(not(unix), feature = "filesystem"))]
    let file_system_capabilities = HostFileSystemCapabilities::default();
    #[cfg(feature = "clipboard")]
    let clipboard_events = video.as_ref().and_then(|_| sdl.event().ok());
    #[cfg(feature = "clipboard")]
    let clipboard_watch = clipboard_events
        .as_ref()
        .map(|events| events.add_event_watch(ClipboardWatch(state.clone())));
    #[cfg(feature = "clipboard")]
    let clipboard_capabilities =
        create_clipboard_capabilities(&state, video.is_some(), clipboard_watch.is_some());
    #[cfg(feature = "audio")]
    let audio_capabilities = if audio.is_some() {
        create_software_audio_mixer_capabilities(&state.audio)
    } else {
        HostAudioCapabilities::default()
    };
    #[cfg(all(unix, feature = "preferences"))]
    let preferences_capabilities = create_preferences_capabilities(&state)?;
    #[cfg(all(not(unix), feature = "preferences"))]
    let preferences_capabilities = HostPreferencesCapabilities::default();
    #[cfg(feature = "dialogs")]
    let dialogs = Arc::new(create_service_dialogs());
    #[cfg(feature = "dialogs")]
    let dialog_capabilities = if video.is_some() {
        create_service_dialog_capabilities(&dialogs, &state.provider)
    } else {
        HostDialogCapabilities::default()
    };
    return Ok(SdlServiceHost {
        created_thread: std::thread::current().id(),
        native: SdlServiceNativeState {
            sdl: Some(sdl),
            #[cfg(feature = "dialogs")]
            dialogs,
            #[cfg(feature = "audio")]
            audio,
            #[cfg(feature = "audio")]
            audio_streams: BTreeMap::new(),
            #[cfg(feature = "clipboard")]
            clipboard_watch,
            #[cfg(feature = "clipboard")]
            _clipboard_events: clipboard_events,
            #[cfg(any(feature = "clipboard", feature = "dialogs"))]
            video,
        },
        state,
        #[cfg(feature = "audio")]
        audio_capabilities,
        #[cfg(feature = "clipboard")]
        clipboard_capabilities,
        #[cfg(feature = "dialogs")]
        dialog_capabilities,
        #[cfg(feature = "filesystem")]
        file_system_capabilities,
        #[cfg(feature = "preferences")]
        preferences_capabilities,
        executor,
        spawn_capability,
        #[cfg(feature = "timers")]
        timer_capability,
        _not_send: PhantomData,
    });
}

/// Builds the plain options record consumed by [`create_sdl_service_host`].
pub fn create_sdl_service_host_options(
    storage_root: PathBuf,
    preferences_namespace: &str,
) -> SdlServiceHostOptions {
    return SdlServiceHostOptions {
        storage_root,
        preferences_namespace: preferences_namespace.to_string(),
    };
}

#[cfg(feature = "timers")]
fn create_timer_capability(state: &Arc<ServiceState>) -> HostTimerCapability {
    let interval_state = state.clone();
    let timeout_state = state.clone();
    return HostTimerCapability {
        provider: state.provider.clone(),
        now_ms: Arc::new(|| match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_secs_f64() * 1_000.0,
            Err(before_epoch) => -before_epoch.duration().as_secs_f64() * 1_000.0,
        }),
        set_interval: Arc::new(move |delay, callback| {
            schedule_timer(
                &interval_state,
                delay.max(1.0),
                Some(delay.max(1.0)),
                callback,
            )
        }),
        set_timeout: Arc::new(move |delay, callback| {
            schedule_timer(&timeout_state, delay.max(0.0), None, callback)
        }),
    };
}

#[cfg(all(unix, feature = "filesystem"))]
fn append_sandboxed_text(
    state: &ServiceState,
    path: &str,
    text: &str,
) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    let mut file = service_storage_file(
        &state.storage,
        &path,
        OFlags::WRONLY | OFlags::CREATE | OFlags::APPEND,
    )
    .map_err(file_system_error)?;
    file.write_all(text.as_bytes()).map_err(file_system_error)?;
    Ok(true)
}

#[cfg(all(unix, feature = "filesystem"))]
fn can_access_sandboxed(
    state: &ServiceState,
    path: &str,
    mode: FileAccessMode,
) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    Ok(match mode {
        FileAccessMode::Readable => {
            service_storage_file(&state.storage, &path, OFlags::RDONLY).is_ok()
        }
        FileAccessMode::Writable => {
            service_storage_file(&state.storage, &path, OFlags::WRONLY).is_ok()
        }
        FileAccessMode::Executable => service_storage_metadata(&state.storage, &path)
            .is_ok_and(|metadata| metadata.permissions().mode() & 0o111 != 0),
    })
}

#[cfg(feature = "audio")]
/// Renders interleaved stereo samples through the same Flight mixer used by SDL's callback.
pub fn capture_sdl_service_audio(
    host: &SdlServiceHost,
    device: AudioDeviceHandle,
    frame_count: usize,
) -> Result<Vec<f32>, SdlServiceFailure> {
    require_service_thread(host)?;
    if !host.state.alive.load(Ordering::Acquire) {
        return Err(service_failure(
            SdlServiceFailureKind::Disposed,
            "the service owner is no longer live",
        ));
    }
    if get_software_audio_device_status(&host.state.audio, device)
        == SoftwareAudioDeviceStatus::Invalid
    {
        return Err(service_failure(
            SdlServiceFailureKind::Audio,
            "the audio device handle is invalid or stale",
        ));
    }
    let mut samples = vec![0.0; frame_count.saturating_mul(2)];
    mix_software_audio_frames(&mut samples, &host.state.audio, device);
    return Ok(samples);
}

#[cfg(all(unix, feature = "filesystem"))]
fn check_file_signal(signal: Option<&AbortSignal>) -> Result<(), FlightError> {
    if let Some(signal) = signal
        && is_abort_signal_aborted(signal)
    {
        return Err(FlightError {
            kind: FlightErrorKind::Error,
            message: "filesystem operation cancelled".to_string(),
        });
    }
    Ok(())
}

#[cfg(all(unix, feature = "preferences"))]
fn clear_preferences(state: &ServiceState) -> flight_preferences::StorageClearResult {
    if !state.alive.load(Ordering::Acquire) {
        return StorageMutationOutcome::Err(StorageMutationErr {
            reason: StorageClearFailureReason::RuntimeUnavailable,
        });
    }
    let keys = match preference_key_paths(state) {
        Ok(keys) => keys,
        Err(_) => {
            return StorageMutationOutcome::Err(StorageMutationErr {
                reason: StorageClearFailureReason::ClearFailed,
            });
        }
    };
    for (_, path) in &keys {
        if service_storage_remove_file(&state.storage, path).is_err() {
            return StorageMutationOutcome::Err(StorageMutationErr {
                reason: StorageClearFailureReason::ClearFailed,
            });
        }
    }
    for (key, _) in keys {
        state.notify_preference_change(StorageChange {
            key: Some(key),
            new_value: None,
            old_value: None,
        });
    }
    return StorageMutationOutcome::Ok;
}

#[cfg(feature = "clipboard")]
fn clipboard_get_future(state: &ServiceState) -> flight_clipboard::ClipboardStringFuture {
    let mut commands = state.clipboard_commands.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return Box::pin(async { Err(clipboard_refusal("the service owner is disposed")) });
    }
    let (sender, receiver) = futures::channel::oneshot::channel();
    commands.push(ClipboardCommand::Get(sender));
    return Box::pin(async move {
        receiver
            .await
            .unwrap_or_else(|_| Err(clipboard_refusal("clipboard request was disposed")))
    });
}

#[cfg(feature = "clipboard")]
fn clipboard_has_future(state: &ServiceState) -> flight_clipboard::ClipboardBoolFuture {
    let mut commands = state.clipboard_commands.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return Box::pin(async { Err(clipboard_refusal("the service owner is disposed")) });
    }
    let (sender, receiver) = futures::channel::oneshot::channel();
    commands.push(ClipboardCommand::Has(sender));
    return Box::pin(async move {
        receiver
            .await
            .unwrap_or_else(|_| Err(clipboard_refusal("clipboard request was disposed")))
    });
}

#[cfg(feature = "clipboard")]
fn clipboard_refusal(message: &str) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::NotSupportedError,
        message: message.to_string(),
    };
}

#[cfg(feature = "clipboard")]
fn clipboard_set_future(
    state: &ServiceState,
    text: String,
) -> flight_clipboard::ClipboardBoolFuture {
    let mut commands = state.clipboard_commands.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return Box::pin(async { Err(clipboard_refusal("the service owner is disposed")) });
    }
    let (sender, receiver) = futures::channel::oneshot::channel();
    commands.push(ClipboardCommand::Set(text, sender));
    return Box::pin(async move {
        receiver
            .await
            .unwrap_or_else(|_| Err(clipboard_refusal("clipboard request was disposed")))
    });
}

#[cfg(feature = "clipboard")]
fn complete_clipboard_command_unavailable(command: ClipboardCommand) {
    match command {
        ClipboardCommand::Get(sender) => {
            let _ = sender.send(Err(clipboard_refusal(
                "SDL video clipboard support is unavailable",
            )));
        }
        ClipboardCommand::Has(sender) | ClipboardCommand::Set(_, sender) => {
            let _ = sender.send(Err(clipboard_refusal(
                "SDL video clipboard support is unavailable",
            )));
        }
    }
}

#[cfg(all(unix, feature = "filesystem"))]
fn copy_sandboxed(state: &ServiceState, from: &str, to: &str) -> Result<bool, FlightError> {
    let from = resolve_sandbox_path(state, from)?;
    let to = resolve_sandbox_path(state, to)?;
    if from == to {
        return Err(file_system_refusal(
            "copy requires different source and destination paths",
        ));
    }
    let mut input =
        service_storage_file(&state.storage, &from, OFlags::RDONLY).map_err(file_system_error)?;
    let mut output = service_storage_file(&state.storage, &to, OFlags::WRONLY | OFlags::CREATE)
        .map_err(file_system_error)?;
    let source_metadata = input.metadata().map_err(file_system_error)?;
    let target_metadata = output.metadata().map_err(file_system_error)?;
    use std::os::unix::fs::MetadataExt;
    if (source_metadata.dev(), source_metadata.ino())
        == (target_metadata.dev(), target_metadata.ino())
    {
        return Err(file_system_refusal(
            "copy requires different source and destination files",
        ));
    }
    output.set_len(0).map_err(file_system_error)?;
    std::io::copy(&mut input, &mut output).map_err(file_system_error)?;
    Ok(true)
}

/// Destroys a service owner on its creating thread. Repeated capability calls then fail closed.
pub fn destroy_sdl_service_host(mut host: SdlServiceHost) -> Result<(), SdlServiceFailure> {
    require_service_thread(&host)?;
    host.shutdown();
    return Ok(());
}

#[cfg(feature = "timers")]
fn duration_from_millis(value: f64) -> Duration {
    // Keep the duration representable even for an infinite caller delay.
    const MAX_DELAY_MS: f64 = 365.0 * 24.0 * 60.0 * 60.0 * 1_000.0;
    return Duration::from_secs_f64(value.max(0.0).min(MAX_DELAY_MS) / 1_000.0);
}

#[cfg(feature = "audio")]
/// Explains Flight's zero invalid-handle sentinel for SDL audio operations.
pub fn explain_sdl_audio_handle(handle: i32) -> &'static str {
    return if handle == 0 {
        "zero is the invalid audio handle: the owner was disposed or the referenced owner/shape was stale"
    } else {
        "nonzero audio handles are provider-owned and valid only until their matching destroy call"
    };
}

/// Returns a stable diagnostic without consulting SDL's ambient error buffer.
pub fn explain_sdl_service_failure(failure: &SdlServiceFailure) -> String {
    let stage = match failure.kind {
        SdlServiceFailureKind::Audio => "SDL audio service",
        SdlServiceFailureKind::Disposed => "disposed service owner",
        SdlServiceFailureKind::Initialization => "SDL initialization",
        SdlServiceFailureKind::Namespace => "preferences namespace",
        SdlServiceFailureKind::StorageRoot => "isolated storage root",
        SdlServiceFailureKind::Thread => "service host thread contract",
    };
    return format!("flight-host-sdl {stage} failed: {}", failure.message);
}

#[cfg(all(unix, feature = "filesystem"))]
fn file_system_error(error: impl ToString) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: error.to_string(),
    };
}

#[cfg(all(unix, feature = "filesystem"))]
fn file_system_refusal(message: &str) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::NotSupportedError,
        message: message.to_string(),
    };
}

#[cfg(all(unix, feature = "preferences"))]
fn get_preference(state: &ServiceState, key: &str) -> flight_preferences::StorageGetItemResult {
    if !state.alive.load(Ordering::Acquire) {
        return StorageValueOutcome::Err(StorageValueErr {
            reason: StorageGetItemFailureReason::RuntimeUnavailable,
        });
    }
    let path = preference_path(state, key);
    return match service_storage_read_text(&state.storage, &path) {
        Ok(value) => StorageValueOutcome::Ok(StorageValueOk { value: Some(value) }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            StorageValueOutcome::Ok(StorageValueOk { value: None })
        }
        Err(_) => StorageValueOutcome::Err(StorageValueErr {
            reason: StorageGetItemFailureReason::ReadFailed,
        }),
    };
}

#[cfg(feature = "audio")]
/// Borrows the audio capability group.
pub fn get_sdl_service_audio_capabilities(host: &SdlServiceHost) -> &HostAudioCapabilities {
    return &host.audio_capabilities;
}

#[cfg(feature = "audio")]
/// Returns native readiness without exposing SDL stream types.
pub fn get_sdl_service_audio_device_status(
    host: &SdlServiceHost,
    device: AudioDeviceHandle,
) -> SdlAudioDeviceStatus {
    return match get_software_audio_device_status(&host.state.audio, device) {
        SoftwareAudioDeviceStatus::Failed(message) => SdlAudioDeviceStatus::Failed(message),
        SoftwareAudioDeviceStatus::Invalid => SdlAudioDeviceStatus::Invalid,
        SoftwareAudioDeviceStatus::Pending => SdlAudioDeviceStatus::Pending,
        SoftwareAudioDeviceStatus::Ready => SdlAudioDeviceStatus::Ready,
    };
}

#[cfg(feature = "clipboard")]
/// Borrows the clipboard capability group.
pub fn get_sdl_service_clipboard_capabilities(host: &SdlServiceHost) -> &HostClipboardCapabilities {
    return &host.clipboard_capabilities;
}

#[cfg(feature = "dialogs")]
/// Borrows the dialog capability group. SDL-inexpressible groups remain absent.
pub fn get_sdl_service_dialog_capabilities(host: &SdlServiceHost) -> &HostDialogCapabilities {
    return &host.dialog_capabilities;
}

#[cfg(feature = "filesystem")]
/// Borrows the sandboxed filesystem capability group.
pub fn get_sdl_service_file_system_capabilities(
    host: &SdlServiceHost,
) -> &HostFileSystemCapabilities {
    return &host.file_system_capabilities;
}

#[cfg(feature = "preferences")]
/// Borrows the isolated preferences capability group.
pub fn get_sdl_service_preferences_capabilities(
    host: &SdlServiceHost,
) -> &HostPreferencesCapabilities {
    return &host.preferences_capabilities;
}

/// Borrows the service executor capability. Submissions may come from any thread, but only
/// the creator-thread pump polls them. Destroying the host drops unfinished work.
pub fn get_sdl_service_spawn_capability(host: &SdlServiceHost) -> &HostSpawnCapability {
    return &host.spawn_capability;
}

#[cfg(feature = "timers")]
/// Borrows the wall-clock and monotonic scheduling capability.
pub fn get_sdl_service_timer_capability(host: &SdlServiceHost) -> &HostTimerCapability {
    return &host.timer_capability;
}

#[cfg(all(unix, feature = "preferences"))]
fn hex_decode(value: &str) -> Option<String> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    let bytes: Option<Vec<u8>> = (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16).ok())
        .collect();
    return String::from_utf8(bytes?).ok();
}

#[cfg(all(unix, feature = "preferences"))]
fn hex_encode(value: &str) -> String {
    return value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
}

#[cfg(all(unix, feature = "preferences"))]
fn list_preference_keys(state: &ServiceState) -> flight_preferences::StorageKeysResult {
    if !state.alive.load(Ordering::Acquire) {
        return StorageValueOutcome::Err(StorageValueErr {
            reason: StorageGetItemFailureReason::RuntimeUnavailable,
        });
    }
    return match preference_key_paths(state) {
        Ok(paths) => StorageValueOutcome::Ok(StorageValueOk {
            value: paths.into_iter().map(|(key, _)| key).collect(),
        }),
        Err(_) => StorageValueOutcome::Err(StorageValueErr {
            reason: StorageGetItemFailureReason::ReadFailed,
        }),
    };
}

<<<<<<< HEAD
=======
#[cfg(feature = "audio")]
fn mix_audio_frames(
    state: &ServiceState,
    device: AudioDeviceHandle,
    frame_count: usize,
) -> Vec<f32> {
    let mut output = vec![0.0; frame_count.saturating_mul(2)];
    if !state.alive.load(Ordering::Acquire) {
        return output;
    }
    let mut ended = Vec::new();
    {
        let mut audio = state.audio.lock().unwrap();
        let Some(device_state) = audio.devices.get(&device.0) else {
            return output;
        };
        let output_rate = device_state.sample_rate.max(1.0);
        let rendered_start = device_state.rendered_frames;
        let source_ids: Vec<i32> = audio
            .sources
            .iter()
            .filter_map(|(id, source)| (source.device == device && source.playing).then_some(*id))
            .collect();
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
            let (route_master, route_bus, route_pan) = match source.route {
                None => (1.0, None, 0.0),
                Some(AudioRoute::Default(graph)) => audio
                    .graphs
                    .get(&graph.0)
                    .filter(|(owner, _)| *owner == device)
                    .map(|(_, gain)| (*gain, None, 0.0))
                    .unwrap_or((0.0, None, 0.0)),
                Some(AudioRoute::Bus(graph, bus)) => {
                    match (audio.graphs.get(&graph.0), audio.buses.get(&bus.0)) {
                        (Some((owner, master)), Some((bus_owner, bus)))
                            if *owner == device && *bus_owner == graph =>
                        {
                            (*master, Some((bus.gain, bus.fade)), bus.pan)
                        }
                        _ => (0.0, None, 0.0),
                    }
                }
            };
            let pan = (source.pan + route_pan).clamp(-1.0, 1.0);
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
            for frame in 0..frame_count {
                let (left, right) = if let Some(stream) = source.stream.as_ref() {
                    // A dry queue renders silence for the rest of this mix; the cursor waits for
                    // the next queued frame instead of skipping past it.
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
                let bus_gain = route_bus.map_or(1.0, |(gain, fade)| {
                    fade.map_or(gain, |fade| {
                        audio_fade_gain(fade, rendered_start.saturating_add(frame as u64))
                    })
                });
                let route_gain = route_master * bus_gain;
                let left_gain = source.gain * route_gain * if pan > 0.0 { 1.0 - pan } else { 1.0 };
                let right_gain = source.gain * route_gain * if pan < 0.0 { 1.0 + pan } else { 1.0 };
                output[frame * 2] += left * left_gain;
                output[frame * 2 + 1] += right * right_gain;
                match source.stream.as_mut() {
                    Some(stream) => stream.cursor += step,
                    None => source.position += step,
                }
            }
            if let Some(stream) = source.stream.as_mut() {
                let queued = stream.samples.len() / stream.channels;
                let played = (stream.cursor.floor() as usize).min(queued);
                stream.samples.drain(..played * stream.channels);
                stream.cursor -= played as f64;
                stream.played = stream.played.saturating_add(played);
            } else if source.position >= end {
                source.playing = false;
            }
            if !source.playing
                && let Some(listener) = source.ended.take()
            {
                ended.push((source_id, listener));
            }
            audio.sources.insert(source_id, source);
        }
        for sample in &mut output {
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
        audio.pending_callbacks.extend(ended);
    }
    return output;
}

>>>>>>> 6128e3187 (feat(media): stream queued PCM through a host stream source with SDL mixing and C authoring)
#[cfg(all(unix, feature = "preferences"))]
fn preference_key_paths(state: &ServiceState) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut keys = Vec::new();
    let root = preferences_root(state);
    for (name, _) in service_storage_entries(&state.storage, &root)? {
        let Some(name) = name.to_str() else {
            continue;
        };
        let Some(encoded) = name.strip_prefix("value-") else {
            continue;
        };
        let Some(key) = hex_decode(encoded) else {
            continue;
        };
        keys.push((key, root.join(name)));
    }
    keys.sort_by(|left, right| left.0.cmp(&right.0));
    return Ok(keys);
}

#[cfg(all(unix, feature = "preferences"))]
fn preference_path(state: &ServiceState, key: &str) -> PathBuf {
    return preferences_root(state).join(format!("value-{}", hex_encode(key)));
}

#[cfg(all(unix, feature = "preferences"))]
fn preferences_root(state: &ServiceState) -> PathBuf {
    return PathBuf::from("preferences").join(hex_encode(&state.preferences_namespace));
}

#[cfg(all(unix, feature = "filesystem"))]
fn provider_future<T: Send + 'static>(
    result: Result<T, FlightError>,
) -> FileSystemProviderFuture<T> {
    return Box::pin(async move { result });
}

/// Runs pending service work on the creator thread. Spawned tasks are polled at most once per pump.
pub fn pump_sdl_service_host(host: &mut SdlServiceHost) -> Result<(), SdlServiceFailure> {
    require_service_thread(host)?;
    if !host.state.alive.load(Ordering::Acquire) {
        return Err(service_failure(
            SdlServiceFailureKind::Disposed,
            "the service owner is no longer live",
        ));
    }
    #[cfg(feature = "audio")]
    host.native.process_audio_commands(&host.state);
    #[cfg(feature = "clipboard")]
    host.native.process_clipboard_commands(&host.state);
    #[cfg(feature = "dialogs")]
    if host.native.video.is_some() {
        pump_service_dialogs(&host.native.dialogs);
    }
    #[cfg(any(feature = "clipboard", feature = "dialogs"))]
    if host.native.video.is_some() {
        // SAFETY: The owner pumps SDL video events on its creator thread.
        unsafe { sdl3::sys::events::SDL_PumpEvents() };
    }
    #[cfg(feature = "clipboard")]
    host.state.notify_clipboard_change();
    #[cfg(feature = "timers")]
    host.state.fire_due_timers();
    #[cfg(feature = "audio")]
    dispatch_software_audio_mixer_callbacks(&host.state.audio);
    host.executor.pump();
    return Ok(());
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_sandboxed_binary(
    state: &ServiceState,
    path: &str,
) -> Result<Option<Box<[u8]>>, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    let mut file = match service_storage_file(&state.storage, &path, OFlags::RDONLY) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(file_system_error(error)),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(file_system_error)?;
    Ok(Some(bytes.into_boxed_slice()))
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_sandboxed_directory(
    state: &ServiceState,
    path: &str,
) -> Result<Vec<FileEntry>, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    read_storage_directory(state, &path)
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_sandboxed_range(
    state: &ServiceState,
    path: &str,
    offset: usize,
    length: usize,
) -> Result<Option<Box<[u8]>>, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    let mut file = match service_storage_file(&state.storage, &path, OFlags::RDONLY) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(file_system_error(error)),
    };
    file.seek(SeekFrom::Start(offset as u64))
        .map_err(file_system_error)?;
    let mut bytes = Vec::new();
    file.take(length as u64)
        .read_to_end(&mut bytes)
        .map_err(file_system_error)?;
    return Ok(Some(bytes.into_boxed_slice()));
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_sandboxed_recursive(
    state: &ServiceState,
    path: &str,
    options: Option<&FileWalkOptions>,
) -> Result<Vec<FileEntry>, FlightError> {
    let root = resolve_sandbox_path(state, path)?;
    let max_depth = options
        .and_then(|options| options.max_depth)
        .filter(|value| value.is_finite())
        .map(|value| value.max(0.0) as usize)
        .unwrap_or(usize::MAX);
    let mut output = Vec::new();
    let mut pending = vec![(root, 0_usize)];
    while let Some((directory, depth)) = pending.pop() {
        check_file_signal(options.and_then(|options| options.signal.as_ref()))?;
        for entry in read_storage_directory(state, &directory)? {
            if entry.is_directory && depth < max_depth {
                pending.push((PathBuf::from(&entry.path), depth + 1));
            }
            output.push(entry);
        }
    }
    output.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(output)
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_sandboxed_text(state: &ServiceState, path: &str) -> Result<Option<String>, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    return match service_storage_read_text(&state.storage, &path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(file_system_error(error)),
    };
}

#[cfg(all(unix, feature = "filesystem"))]
fn read_storage_directory(
    state: &ServiceState,
    path: &Path,
) -> Result<Vec<FileEntry>, FlightError> {
    let mut entries = Vec::new();
    for (name, kind) in service_storage_entries(&state.storage, path).map_err(file_system_error)? {
        if kind == FileType::Symlink {
            return Err(file_system_refusal(
                "symbolic links are refused by the isolated filesystem",
            ));
        }
        let name = name
            .into_string()
            .map_err(|_| file_system_refusal("file name is not UTF-8"))?;
        let relative = path.join(&name);
        entries.push(FileEntry {
            name,
            path: relative
                .to_str()
                .ok_or_else(|| file_system_refusal("path is not UTF-8"))?
                .to_string(),
            is_directory: kind == FileType::Directory,
        });
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(entries)
}

#[cfg(all(unix, feature = "preferences"))]
fn remove_preference(
    state: &ServiceState,
    key: &str,
) -> flight_preferences::StorageRemoveItemResult {
    if !state.alive.load(Ordering::Acquire) {
        return StorageMutationOutcome::Err(StorageMutationErr {
            reason: StorageRemoveItemFailureReason::RuntimeUnavailable,
        });
    }
    let old_value = match service_storage_read_text(&state.storage, &preference_path(state, key)) {
        Ok(value) => Some(value),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => {
            return StorageMutationOutcome::Err(StorageMutationErr {
                reason: StorageRemoveItemFailureReason::ReadFailed,
            });
        }
    };
    if old_value.is_some()
        && service_storage_remove_file(&state.storage, &preference_path(state, key)).is_err()
    {
        return StorageMutationOutcome::Err(StorageMutationErr {
            reason: StorageRemoveItemFailureReason::RemoveFailed,
        });
    }
    if old_value.is_some() {
        state.notify_preference_change(StorageChange {
            key: Some(key.to_string()),
            new_value: None,
            old_value,
        });
    }
    return StorageMutationOutcome::Ok;
}

#[cfg(all(unix, feature = "filesystem"))]
fn remove_sandboxed_directory(
    state: &ServiceState,
    path: &str,
    recursive: bool,
) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    service_storage_remove_directory(&state.storage, &path, recursive)
        .map_err(file_system_error)?;
    Ok(true)
}

#[cfg(all(unix, feature = "filesystem"))]
fn remove_sandboxed_file(state: &ServiceState, path: &str) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    service_storage_remove_file(&state.storage, &path).map_err(file_system_error)?;
    Ok(true)
}

#[cfg(all(unix, feature = "filesystem"))]
fn rename_sandboxed(state: &ServiceState, from: &str, to: &str) -> Result<bool, FlightError> {
    let from = resolve_sandbox_path(state, from)?;
    let to = resolve_sandbox_path(state, to)?;
    service_storage_rename(&state.storage, &from, &to).map_err(file_system_error)?;
    Ok(true)
}

fn require_service_thread(host: &SdlServiceHost) -> Result<(), SdlServiceFailure> {
    if host.created_thread != std::thread::current().id() {
        return Err(service_failure(
            SdlServiceFailureKind::Thread,
            "create, pump, and destroy must execute on the creating thread",
        ));
    }
    return Ok(());
}

#[cfg(all(unix, feature = "filesystem"))]
fn resolve_sandbox_path(state: &ServiceState, value: &str) -> Result<PathBuf, FlightError> {
    if !state.alive.load(Ordering::Acquire) {
        return Err(file_system_refusal("the service owner is disposed"));
    }
    relative_path(value).map_err(file_system_error)
}

#[cfg(feature = "timers")]
fn schedule_timer(
    state: &Arc<ServiceState>,
    delay_ms: f64,
    interval_ms: Option<f64>,
    callback: Arc<dyn Fn() + Send + Sync>,
) -> TimerHandle {
    let cancelled = Arc::new(AtomicBool::new(false));
    let mut timers = state.timers.lock().unwrap();
    if state.alive.load(Ordering::Acquire)
        && let Some(deadline) = Instant::now().checked_add(duration_from_millis(delay_ms))
    {
        let id = state.next_timer.fetch_add(1, Ordering::AcqRel);
        timers.insert(
            id,
            ScheduledTimer {
                callback,
                cancelled: cancelled.clone(),
                deadline,
                interval: interval_ms.map(duration_from_millis),
            },
        );
    } else {
        cancelled.store(true, Ordering::Release);
    }
    return TimerHandle {
        cancel: Arc::new(move || {
            cancelled.store(true, Ordering::Release);
        }),
    };
}

#[cfg(feature = "audio")]
unsafe extern "C" fn sdl_audio_callback(
    userdata: *mut std::ffi::c_void,
    stream: *mut sdl_audio::SDL_AudioStream,
    additional_amount: i32,
    _: i32,
) {
    if additional_amount <= 0 {
        return;
    }
    // SAFETY: SDL invokes this only while it owns the callback registration.
    let callback = unsafe { &*userdata.cast::<SdlMixerCallback>() };
    let sample_size = size_of::<f32>();
    let sample_count = (additional_amount as usize) / sample_size;
    let frames = sample_count.div_ceil(2);
    let samples = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut samples = vec![0.0; frames.saturating_mul(2)];
        mix_software_audio_frames(&mut samples, &callback.mixer, callback.device);
        return samples;
    }))
    .unwrap_or_else(|_| vec![0.0; sample_count]);
    // SAFETY: SDL provides a live stream and copies exactly this readable sample slice.
    unsafe {
        sdl_audio::SDL_PutAudioStreamData(
            stream,
            samples.as_ptr().cast(),
            (sample_count * sample_size) as i32,
        )
    };
}

fn service_failure(kind: SdlServiceFailureKind, message: impl ToString) -> SdlServiceFailure {
    return SdlServiceFailure {
        kind,
        message: message.to_string(),
    };
}

#[cfg(all(unix, feature = "preferences"))]
fn set_preference(
    state: &ServiceState,
    key: &str,
    value: &str,
) -> flight_preferences::StorageSetItemResult {
    if !state.alive.load(Ordering::Acquire) {
        return StorageMutationOutcome::Err(StorageMutationErr {
            reason: StorageSetItemFailureReason::RuntimeUnavailable,
        });
    }
    let path = preference_path(state, key);
    let old_value = service_storage_read_text(&state.storage, &path).ok();
    if service_storage_write_atomic(&state.storage, &path, value.as_bytes()).is_err() {
        return StorageMutationOutcome::Err(StorageMutationErr {
            reason: StorageSetItemFailureReason::WriteFailed,
        });
    }
    state.notify_preference_change(StorageChange {
        key: Some(key.to_string()),
        new_value: Some(value.to_string()),
        old_value,
    });
    return StorageMutationOutcome::Ok;
}

<<<<<<< HEAD
=======
#[cfg(feature = "audio")]
fn start_audio_source(
    state: &ServiceState,
    source: AudioSourceHandle,
    offset_seconds: f64,
    duration_seconds: f64,
) {
    let mut audio = state.audio.lock().unwrap();
    if let Some(stream_source) = audio.sources.get_mut(&source.0)
        && stream_source.stream.is_some()
    {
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

>>>>>>> 6128e3187 (feat(media): stream queued PCM through a host stream source with SDL mixing and C authoring)
#[cfg(all(unix, feature = "filesystem"))]
fn stat_sandboxed(state: &ServiceState, path: &str) -> Result<Option<FileStat>, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    // A path under a regular file names nothing, the same absence the web and Capacitor hosts report.
    let metadata = match service_storage_metadata(&state.storage, &path) {
        Ok(metadata) => metadata,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(file_system_error(error)),
    };
    let modified_time = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs_f64() * 1_000.0)
        .unwrap_or(0.0);
    let created_time = metadata
        .created()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs_f64() * 1_000.0)
        .unwrap_or(0.0);
    return Ok(Some(FileStat {
        size: metadata.len() as usize,
        is_directory: metadata.is_dir(),
        modified_time,
        created_time,
        is_symlink: false,
    }));
}

#[cfg(all(unix, feature = "filesystem"))]
fn storage_exists(state: &ServiceState, path: &Path, directory: bool) -> Result<bool, FlightError> {
    match service_storage_metadata(&state.storage, path) {
        Ok(metadata) => Ok(if directory {
            metadata.is_dir()
        } else {
            metadata.is_file()
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(file_system_error(error)),
    }
}

fn validate_service_options(options: &SdlServiceHostOptions) -> Result<(), SdlServiceFailure> {
    if !options.storage_root.is_absolute() {
        return Err(service_failure(
            SdlServiceFailureKind::StorageRoot,
            "storage_root must be absolute",
        ));
    }
    if options.preferences_namespace.is_empty()
        || options.preferences_namespace == "."
        || options.preferences_namespace == ".."
        || options.preferences_namespace.contains(['/', '\\'])
    {
        return Err(service_failure(
            SdlServiceFailureKind::Namespace,
            "preferences_namespace must be one non-empty path component",
        ));
    }
    return Ok(());
}

#[cfg(all(unix, feature = "filesystem"))]
fn write_sandboxed(state: &ServiceState, path: &str, bytes: &[u8]) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    let mut file = service_storage_file(
        &state.storage,
        &path,
        OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC,
    )
    .map_err(file_system_error)?;
    file.write_all(bytes).map_err(file_system_error)?;
    Ok(true)
}

#[cfg(all(unix, feature = "filesystem"))]
fn write_sandboxed_atomic(
    state: &ServiceState,
    path: &str,
    bytes: &[u8],
) -> Result<bool, FlightError> {
    let path = resolve_sandbox_path(state, path)?;
    service_storage_write_atomic(&state.storage, &path, bytes).map_err(file_system_error)?;
    Ok(true)
}

impl fmt::Display for SdlServiceFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(&explain_sdl_service_failure(self));
    }
}

impl std::error::Error for SdlServiceFailure {}

impl ServiceState {
    #[cfg(feature = "timers")]
    fn fire_due_timers(&self) {
        let now = Instant::now();
        let due = {
            let mut timers = self.timers.lock().unwrap();
            let ids: Vec<u64> = timers
                .iter()
                .filter_map(|(id, timer)| {
                    (timer.deadline <= now || timer.cancelled.load(Ordering::Acquire))
                        .then_some(*id)
                })
                .collect();
            let mut due = Vec::with_capacity(ids.len());
            for id in ids {
                let Some(mut timer) = timers.remove(&id) else {
                    continue;
                };
                if timer.cancelled.load(Ordering::Acquire) {
                    continue;
                }
                due.push((timer.callback.clone(), timer.cancelled.clone()));
                if let Some(deadline) = timer
                    .interval
                    .and_then(|interval| now.checked_add(interval))
                {
                    timer.deadline = deadline;
                    timers.insert(id, timer);
                }
            }
            due
        };
        for (callback, cancelled) in due {
            if !cancelled.load(Ordering::Acquire) {
                callback();
            }
        }
    }

    #[cfg(feature = "clipboard")]
    fn notify_clipboard_change(&self) {
        if !self.clipboard_changed.swap(false, Ordering::AcqRel) {
            return;
        }
        let callbacks: Vec<_> = self
            .clipboard_subscribers
            .lock()
            .unwrap()
            .keys()
            .copied()
            .collect();
        for id in callbacks {
            let callback = self.clipboard_subscribers.lock().unwrap().get(&id).cloned();
            if let Some(callback) = callback {
                callback();
            }
        }
    }

    #[cfg(all(unix, feature = "preferences"))]
    fn notify_preference_change(&self, change: StorageChange) {
        if !self.preferences_change_alive.load(Ordering::Acquire) {
            return;
        }
        let callbacks: Vec<_> = self
            .preferences_subscribers
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect();
        for callback in callbacks {
            callback(&change);
        }
    }

    fn shutdown(&self) {
        if !self.alive.swap(false, Ordering::AcqRel) {
            return;
        }
        #[cfg(feature = "timers")]
        {
            let timers = std::mem::take(&mut *self.timers.lock().unwrap());
            for timer in timers.values() {
                timer.cancelled.store(true, Ordering::Release);
            }
        }
        #[cfg(all(unix, feature = "preferences"))]
        {
            self.preferences_change_alive
                .store(false, Ordering::Release);
            self.preferences_subscribers.lock().unwrap().clear();
        }
        #[cfg(feature = "clipboard")]
        {
            let commands = std::mem::take(&mut *self.clipboard_commands.lock().unwrap());
            drop(commands);
            let removed = std::mem::take(&mut *self.clipboard_subscribers.lock().unwrap());
            drop(removed);
        }
        #[cfg(feature = "audio")]
        dispose_software_audio_mixer(&self.audio);
    }
}

impl ServiceExecutor {
    fn new() -> Self {
        return Self {
            incoming: Arc::new(Mutex::new(Some(Vec::new()))),
            tasks: VecDeque::new(),
        };
    }

    fn pump(&mut self) {
        let incoming = {
            let mut queue = self.incoming.lock().unwrap();
            queue.as_mut().map(std::mem::take)
        };
        for future in incoming.into_iter().flatten() {
            self.tasks.push_back(ServiceTask {
                future,
                ready: Arc::new(ServiceTaskWake(AtomicBool::new(true))),
            });
        }

        // Process a snapshot so self-wakes and tasks spawned during a poll wait for the next pump.
        for _ in 0..self.tasks.len() {
            let mut task = self.tasks.pop_front().expect("queued task");
            if task.ready.0.swap(false, Ordering::AcqRel) {
                let waker = Waker::from(task.ready.clone());
                if task
                    .future
                    .as_mut()
                    .poll(&mut Context::from_waker(&waker))
                    .is_ready()
                {
                    continue;
                }
            }
            self.tasks.push_back(task);
        }
    }

    fn shutdown(&mut self) {
        let queued = self.incoming.lock().unwrap().take();
        // Neither dropping futures nor polling them may hold the queue lock.
        drop(queued);
        self.tasks.clear();
    }

    fn spawn_capability(&self, provider: &ProviderRef) -> HostSpawnCapability {
        let incoming = Arc::downgrade(&self.incoming);
        return HostSpawnCapability {
            provider: provider.clone(),
            spawn: Arc::new(move |future| {
                let Some(incoming) = incoming.upgrade() else {
                    return;
                };
                let mut queue = incoming.lock().unwrap();
                if let Some(queue) = queue.as_mut() {
                    queue.push(future);
                    return;
                }
                drop(queue);
                drop(future);
            }),
        };
    }
}

impl Wake for ServiceTaskWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }
}

impl SdlServiceHost {
    fn shutdown(&mut self) {
        self.state.shutdown();
        self.executor.shutdown();
        #[cfg(feature = "dialogs")]
        shutdown_service_dialogs(&self.native.dialogs);
        #[cfg(feature = "clipboard")]
        {
            self.native.clipboard_watch.take();
        }
        #[cfg(any(feature = "clipboard", feature = "dialogs"))]
        {
            self.native.video.take();
        }
        #[cfg(feature = "audio")]
        {
            self.native.audio_streams.clear();
            self.native.audio.take();
        }
        self.native.sdl.take();
    }
}

impl SdlServiceNativeState {
    #[cfg(feature = "audio")]
    fn process_audio_commands(&mut self, state: &ServiceState) {
        let mixer = &state.audio;
        for command in take_software_audio_mixer_commands(mixer) {
            match command {
                SoftwareAudioCommand::Destroy(device) => {
                    self.audio_streams.remove(&device.0);
                }
                SoftwareAudioCommand::Open(device, sample_rate) => {
                    if get_software_audio_device_status(mixer, device)
                        == SoftwareAudioDeviceStatus::Invalid
                    {
                        continue;
                    }
                    let result = self
                        .audio
                        .as_ref()
                        .ok_or_else(|| "SDL audio subsystem is unavailable".to_string())
                        .and_then(|_| {
                            SdlPlaybackStream::open(
                                SdlMixerCallback {
                                    device,
                                    mixer: mixer.clone(),
                                },
                                sample_rate,
                            )
                        });
                    let status = match result {
                        Ok(stream) => {
                            self.audio_streams.insert(device.0, stream);
                            SoftwareAudioDeviceStatus::Ready
                        }
                        Err(message) => SoftwareAudioDeviceStatus::Failed(message),
                    };
                    set_software_audio_device_status(mixer, device, status);
                }
                SoftwareAudioCommand::Resume(device) => {
                    let Some(stream) = self.audio_streams.get(&device.0) else {
                        continue;
                    };
                    // SAFETY: The creator thread owns this live SDL stream.
                    if !unsafe { sdl_audio::SDL_ResumeAudioStreamDevice(stream.stream.as_ptr()) } {
                        set_software_audio_device_status(
                            mixer,
                            device,
                            SoftwareAudioDeviceStatus::Failed(sdl3::get_error().to_string()),
                        );
                    }
                }
            }
        }
    }

    #[cfg(feature = "clipboard")]
    fn process_clipboard_commands(&self, state: &ServiceState) {
        let commands = std::mem::take(&mut *state.clipboard_commands.lock().unwrap());
        let Some(video) = &self.video else {
            for command in commands {
                complete_clipboard_command_unavailable(command);
            }
            return;
        };
        let clipboard = video.clipboard();
        for command in commands {
            match command {
                ClipboardCommand::Get(sender) => {
                    let result = clipboard.clipboard_text().map_err(|error| FlightError {
                        kind: FlightErrorKind::NotReadableError,
                        message: error.to_string(),
                    });
                    let _ = sender.send(result);
                }
                ClipboardCommand::Has(sender) => {
                    let _ = sender.send(Ok(clipboard.has_clipboard_text()));
                }
                ClipboardCommand::Set(text, sender) => {
                    if text.contains('\0') {
                        let _ = sender.send(Err(clipboard_refusal(
                            "SDL clipboard text contains a NUL character",
                        )));
                        continue;
                    }
                    let result =
                        clipboard
                            .set_clipboard_text(&text)
                            .map(|()| true)
                            .map_err(|error| FlightError {
                                kind: FlightErrorKind::NotReadableError,
                                message: error.to_string(),
                            });
                    let _ = sender.send(result);
                }
            }
        }
    }
}

#[cfg(feature = "clipboard")]
impl sdl3::event::EventWatchCallback for ClipboardWatch {
    fn callback(&mut self, event: sdl3::event::Event) {
        if matches!(event, sdl3::event::Event::ClipboardUpdate { .. }) {
            self.0.clipboard_changed.store(true, Ordering::Release);
        }
    }
}

#[cfg(feature = "audio")]
impl SdlPlaybackStream {
    fn open(callback: SdlMixerCallback, sample_rate: f32) -> Result<Self, String> {
        let callback = Box::new(callback);
        let spec = sdl_audio::SDL_AudioSpec {
            format: sdl_audio::SDL_AUDIO_F32,
            channels: 2,
            freq: sample_rate.max(1.0) as i32,
        };
        // SAFETY: The callback allocation is stable and remains live until SDL destroys the stream.
        let stream = unsafe {
            sdl_audio::SDL_OpenAudioDeviceStream(
                sdl_audio::SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK,
                &spec,
                Some(sdl_audio_callback),
                std::ptr::from_ref(callback.as_ref()).cast_mut().cast(),
            )
        };
        let stream = std::ptr::NonNull::new(stream).ok_or_else(|| sdl3::get_error().to_string())?;
        return Ok(Self {
            stream,
            _callback: callback,
        });
    }
}

#[cfg(feature = "audio")]
impl Drop for SdlPlaybackStream {
    fn drop(&mut self) {
        // SAFETY: This is the sole stream owner. SDL destroys the stream before the callback
        // allocation is released, synchronizing with any callback currently using it.
        unsafe { sdl_audio::SDL_DestroyAudioStream(self.stream.as_ptr()) };
    }
}

impl Drop for SdlServiceHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
