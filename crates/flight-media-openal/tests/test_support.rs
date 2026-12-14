// A recording stand-in for OpenAL Soft: every entry point updates per-thread state the tests read
// back. Pointers it hands out are tokens and are never dereferenced.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::{CStr, c_char, c_void};

use flight_media_openal::OpenAlApi;
use std::sync::{Arc, RwLock};

use flight_audio_effects::AudioEffectRef;
use flight_entity::Ref;
use flight_host::{
    AudioBusNodeHandle, AudioDeviceHandle, AudioMixerGraphHandle, AudioSourceHandle,
};
use flight_media::{
    HostAudioDeviceCapability, HostAudioMixerCapability, HostAudioStreamCapability,
};
use flight_media_openal::{
    OpenAlAudioHost, create_openal_audio_host, get_openal_audio_host_capabilities,
};

#[derive(Default)]
pub struct MockSource {
    pub aux: BTreeMap<i32, (i32, i32)>,
    pub f: BTreeMap<i32, f32>,
    pub f3: BTreeMap<i32, [f32; 3]>,
    pub fv: BTreeMap<i32, Vec<f32>>,
    pub i: BTreeMap<i32, i32>,
    pub plays: usize,
    pub processed: i32,
    pub queue: VecDeque<u32>,
    pub state: i32,
}

#[derive(Default)]
pub struct MockAl {
    pub al_extensions: BTreeSet<String>,
    pub buffers: BTreeMap<u32, (i32, Vec<f32>, i32)>,
    pub clock_ns: i64,
    pub closed_devices: usize,
    pub context_attributes: Vec<i32>,
    pub current_context: usize,
    pub deleted_slots: Vec<u32>,
    pub effects: BTreeMap<u32, BTreeMap<i32, f32>>,
    pub effect_types: BTreeMap<u32, i32>,
    pub enabled: Vec<i32>,
    pub filters: BTreeMap<u32, (f32, f32)>,
    pub listener_f3: BTreeMap<i32, [f32; 3]>,
    pub listener_fv: BTreeMap<i32, Vec<f32>>,
    pub max_sends: i32,
    pub next_name: u32,
    pub open_fails: bool,
    pub opened_names: Vec<Option<String>>,
    pub pauses: usize,
    pub resumes: usize,
    pub slots: BTreeMap<u32, i32>,
    pub sources: BTreeMap<u32, MockSource>,
}

thread_local! {
    pub static MOCK: RefCell<MockAl> = RefCell::new(MockAl::default());
}

pub struct Engine {
    pub device: HostAudioDeviceCapability,
    pub handle: AudioDeviceHandle,
    pub host: OpenAlAudioHost,
    pub mixer: HostAudioMixerCapability,
    pub stream: HostAudioStreamCapability,
}

pub fn create_engine() -> Engine {
    let api = create_mock_openal_api();
    let host = create_openal_audio_host(&api, None);
    let capabilities = get_openal_audio_host_capabilities(&host);
    let device = capabilities.device.clone().unwrap();
    let mixer = capabilities.mixer.clone().unwrap();
    let stream = capabilities.stream.clone().unwrap();
    let handle = (device.create_device)(48_000.0);
    return Engine {
        device,
        handle,
        host,
        mixer,
        stream,
    };
}

pub fn create_mono_source(engine: &Engine) -> (AudioSourceHandle, u32) {
    let samples: Ref<Box<[f32]>> = Arc::new(RwLock::new(vec![0.5f32; 480].into_boxed_slice()));
    let buffer = (engine.device.create_buffer)(engine.handle, 1, 480, 48_000.0, &[samples]);
    let source = (engine.device.create_source)(engine.handle, buffer);
    return (source, get_newest_mock_source());
}

pub fn create_graph(engine: &Engine, master: f32) -> AudioMixerGraphHandle {
    return (engine.mixer.create_mixer_graph)(engine.handle, master);
}

pub fn create_bus(engine: &Engine, graph: AudioMixerGraphHandle, gain: f32) -> AudioBusNodeHandle {
    return (engine.mixer.create_bus_node)(graph, gain, 0.0);
}

pub fn get_direct_gain(name: u32) -> f32 {
    let (_, _, ints) = get_mock_source(name);
    return get_mock_filter_gain(ints[&AL_DIRECT_FILTER]);
}

pub fn get_send(name: u32, send: i32) -> (i32, f32) {
    let (slot, filter) = with_mock(|mock| mock.sources[&name].aux[&send]);
    return (slot, get_mock_filter_gain(filter));
}

pub fn set_effects(
    engine: &Engine,
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    effects: &[AudioEffectRef],
) -> bool {
    return (engine.mixer.set_bus_node_effects.as_ref().unwrap())(graph, bus, effects);
}

/// Resets this thread's mock to a working OpenAL Soft with every extension and four sends.
pub fn reset_mock_openal() {
    MOCK.with(|mock| {
        let mut mock = mock.borrow_mut();
        *mock = MockAl::default();
        mock.max_sends = 4;
        mock.next_name = 1;
        for extension in [
            "AL_EXT_FLOAT32",
            "AL_EXT_STEREO_ANGLES",
            "AL_EXT_source_distance_model",
        ] {
            mock.al_extensions.insert(extension.to_string());
        }
    });
}

pub fn with_mock<T>(action: impl FnOnce(&mut MockAl) -> T) -> T {
    return MOCK.with(|mock| action(&mut mock.borrow_mut()));
}

pub fn create_mock_openal_api() -> OpenAlApi {
    reset_mock_openal();
    return OpenAlApi {
        al_auxiliary_effect_slotf: Some(mock_slotf),
        al_auxiliary_effect_sloti: Some(mock_sloti),
        al_buffer_data: mock_buffer_data,
        al_delete_auxiliary_effect_slots: Some(mock_delete_slots),
        al_delete_buffers: mock_delete_names,
        al_delete_effects: Some(mock_delete_names),
        al_delete_filters: Some(mock_delete_names),
        al_delete_sources: mock_delete_sources,
        al_effectf: Some(mock_effectf),
        al_effecti: Some(mock_effecti),
        al_enable: mock_enable,
        al_filterf: Some(mock_filterf),
        al_filteri: Some(mock_filteri),
        al_gen_auxiliary_effect_slots: Some(mock_gen_slots),
        al_gen_buffers: mock_gen_names,
        al_gen_effects: Some(mock_gen_names),
        al_gen_filters: Some(mock_gen_filters),
        al_gen_sources: mock_gen_sources,
        al_get_error: mock_get_error,
        al_get_sourcef: mock_get_sourcef,
        al_get_sourcei: mock_get_sourcei,
        al_is_extension_present: mock_al_is_extension_present,
        al_listener3f: mock_listener3f,
        al_listenerf: mock_listenerf,
        al_listenerfv: mock_listenerfv,
        al_source3f: mock_source3f,
        al_source3i: mock_source3i,
        al_sourcef: mock_sourcef,
        al_sourcefv: mock_sourcefv,
        al_sourcei: mock_sourcei,
        al_source_pause: mock_source_pause,
        al_source_play: mock_source_play,
        al_source_queue_buffers: mock_queue_buffers,
        al_source_rewind: mock_source_stop,
        al_source_stop: mock_source_stop,
        al_source_unqueue_buffers: mock_unqueue_buffers,
        alc_close_device: mock_close_device,
        alc_create_context: mock_create_context,
        alc_destroy_context: mock_destroy_context,
        alc_device_pause_soft: Some(mock_pause_device),
        alc_device_resume_soft: Some(mock_resume_device),
        alc_get_integer64v_soft: Some(mock_get_integer64v),
        alc_get_integerv: mock_get_integerv,
        alc_get_string: mock_get_string,
        alc_is_extension_present: mock_alc_is_extension_present,
        alc_make_context_current: mock_make_context_current,
        alc_open_device: mock_open_device,
    };
}

pub fn get_mock_source(
    name: u32,
) -> (
    BTreeMap<i32, f32>,
    BTreeMap<i32, [f32; 3]>,
    BTreeMap<i32, i32>,
) {
    return with_mock(|mock| {
        let source = &mock.sources[&name];
        (source.f.clone(), source.f3.clone(), source.i.clone())
    });
}

// The OpenAL name of the newest source the mock made.
pub fn get_newest_mock_source() -> u32 {
    return with_mock(|mock| *mock.sources.keys().last().unwrap());
}

pub fn get_mock_filter_gain(filter: i32) -> f32 {
    return with_mock(|mock| mock.filters[&(filter as u32)].0);
}

unsafe extern "C" fn mock_al_is_extension_present(name: *const c_char) -> i8 {
    let name = unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned();
    return with_mock(|mock| mock.al_extensions.contains(&name)) as i8;
}

unsafe extern "C" fn mock_alc_is_extension_present(
    _device: *mut c_void,
    name: *const c_char,
) -> i8 {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    return (name == "ALC_EXT_EFX" || name == "ALC_ENUMERATE_ALL_EXT") as i8;
}

unsafe extern "C" fn mock_buffer_data(
    name: u32,
    format: i32,
    data: *const c_void,
    size: i32,
    frequency: i32,
) {
    let count = size as usize / std::mem::size_of::<f32>();
    let samples = unsafe { std::slice::from_raw_parts(data.cast::<f32>(), count) }.to_vec();
    with_mock(|mock| {
        mock.buffers.insert(name, (format, samples, frequency));
    });
}

unsafe extern "C" fn mock_close_device(_device: *mut c_void) -> i8 {
    with_mock(|mock| mock.closed_devices += 1);
    return 1;
}

unsafe extern "C" fn mock_create_context(
    _device: *mut c_void,
    attributes: *const i32,
) -> *mut c_void {
    let mut list = Vec::new();
    let mut cursor = attributes;
    loop {
        let value = unsafe { *cursor };
        if value == 0 {
            break;
        }
        list.push(value);
        cursor = unsafe { cursor.add(1) };
    }
    with_mock(|mock| mock.context_attributes = list);
    return 0x2000 as *mut c_void;
}

unsafe extern "C" fn mock_delete_names(count: i32, names: *const u32) {
    let names = unsafe { std::slice::from_raw_parts(names, count as usize) };
    with_mock(|mock| {
        for name in names {
            mock.buffers.remove(name);
            mock.effects.remove(name);
            mock.filters.remove(name);
        }
    });
}

unsafe extern "C" fn mock_delete_slots(count: i32, names: *const u32) {
    let names = unsafe { std::slice::from_raw_parts(names, count as usize) };
    with_mock(|mock| {
        for name in names {
            mock.slots.remove(name);
            mock.deleted_slots.push(*name);
        }
    });
}

unsafe extern "C" fn mock_delete_sources(count: i32, names: *const u32) {
    let names = unsafe { std::slice::from_raw_parts(names, count as usize) };
    with_mock(|mock| {
        for name in names {
            mock.sources.remove(name);
        }
    });
}

unsafe extern "C" fn mock_destroy_context(_context: *mut c_void) {}

unsafe extern "C" fn mock_effectf(name: u32, parameter: i32, value: f32) {
    with_mock(|mock| {
        mock.effects
            .entry(name)
            .or_default()
            .insert(parameter, value);
    });
}

unsafe extern "C" fn mock_effecti(name: u32, _parameter: i32, value: i32) {
    with_mock(|mock| {
        mock.effect_types.insert(name, value);
    });
}

unsafe extern "C" fn mock_enable(capability: i32) {
    with_mock(|mock| mock.enabled.push(capability));
}

unsafe extern "C" fn mock_filterf(name: u32, parameter: i32, value: f32) {
    with_mock(|mock| {
        let filter = mock.filters.entry(name).or_insert((1.0, 1.0));
        if parameter == 1 {
            filter.0 = value;
        } else {
            filter.1 = value;
        }
    });
}

unsafe extern "C" fn mock_filteri(_name: u32, _parameter: i32, _value: i32) {}

unsafe extern "C" fn mock_gen_filters(count: i32, out: *mut u32) {
    for index in 0..count as usize {
        let name = take_mock_name();
        with_mock(|mock| {
            mock.filters.insert(name, (1.0, 1.0));
        });
        unsafe { *out.add(index) = name };
    }
}

unsafe extern "C" fn mock_gen_names(count: i32, out: *mut u32) {
    for index in 0..count as usize {
        unsafe { *out.add(index) = take_mock_name() };
    }
}

unsafe extern "C" fn mock_gen_slots(count: i32, out: *mut u32) {
    for index in 0..count as usize {
        let name = take_mock_name();
        with_mock(|mock| {
            mock.slots.insert(name, 0);
        });
        unsafe { *out.add(index) = name };
    }
}

unsafe extern "C" fn mock_gen_sources(count: i32, out: *mut u32) {
    for index in 0..count as usize {
        let name = take_mock_name();
        with_mock(|mock| {
            mock.sources.insert(
                name,
                MockSource {
                    state: 0x1011,
                    ..MockSource::default()
                },
            );
        });
        unsafe { *out.add(index) = name };
    }
}

unsafe extern "C" fn mock_get_error() -> i32 {
    return 0;
}

unsafe extern "C" fn mock_get_integer64v(
    _device: *mut c_void,
    _parameter: i32,
    _count: i32,
    out: *mut i64,
) {
    let value = with_mock(|mock| mock.clock_ns);
    unsafe { *out = value };
}

unsafe extern "C" fn mock_get_integerv(
    _device: *mut c_void,
    _parameter: i32,
    _count: i32,
    out: *mut i32,
) {
    let value = with_mock(|mock| mock.max_sends);
    unsafe { *out = value };
}

unsafe extern "C" fn mock_get_sourcef(name: u32, parameter: i32, out: *mut f32) {
    let value = with_mock(|mock| {
        mock.sources
            .get(&name)
            .and_then(|source| source.f.get(&parameter).copied())
            .unwrap_or(0.0)
    });
    unsafe { *out = value };
}

unsafe extern "C" fn mock_get_sourcei(name: u32, parameter: i32, out: *mut i32) {
    let value = with_mock(|mock| {
        let Some(source) = mock.sources.get(&name) else {
            return 0;
        };
        match parameter {
            0x1010 => source.state,
            0x1016 => source.processed,
            _ => source.i.get(&parameter).copied().unwrap_or(0),
        }
    });
    unsafe { *out = value };
}

// The ALC list holds NUL-separated names, which a `c""` literal cannot spell.
#[allow(clippy::manual_c_str_literals)]
unsafe extern "C" fn mock_get_string(_device: *mut c_void, _parameter: i32) -> *const c_char {
    return b"Speakers\0Headphones\0\0".as_ptr().cast();
}

unsafe extern "C" fn mock_listener3f(parameter: i32, x: f32, y: f32, z: f32) {
    with_mock(|mock| {
        mock.listener_f3.insert(parameter, [x, y, z]);
    });
}

unsafe extern "C" fn mock_listenerf(_parameter: i32, _value: f32) {}

unsafe extern "C" fn mock_listenerfv(parameter: i32, values: *const f32) {
    let values = unsafe { std::slice::from_raw_parts(values, 6) }.to_vec();
    with_mock(|mock| {
        mock.listener_fv.insert(parameter, values);
    });
}

unsafe extern "C" fn mock_make_context_current(context: *mut c_void) -> i8 {
    with_mock(|mock| mock.current_context = context as usize);
    return 1;
}

unsafe extern "C" fn mock_open_device(name: *const c_char) -> *mut c_void {
    let name = (!name.is_null()).then(|| {
        unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned()
    });
    return with_mock(|mock| {
        mock.opened_names.push(name);
        if mock.open_fails {
            std::ptr::null_mut()
        } else {
            0x1000 as *mut c_void
        }
    });
}

unsafe extern "C" fn mock_pause_device(_device: *mut c_void) {
    with_mock(|mock| mock.pauses += 1);
}

unsafe extern "C" fn mock_queue_buffers(name: u32, count: i32, buffers: *const u32) {
    let buffers = unsafe { std::slice::from_raw_parts(buffers, count as usize) }.to_vec();
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.queue.extend(buffers);
        }
    });
}

unsafe extern "C" fn mock_resume_device(_device: *mut c_void) {
    with_mock(|mock| mock.resumes += 1);
}

unsafe extern "C" fn mock_slotf(_name: u32, _parameter: i32, _value: f32) {}

unsafe extern "C" fn mock_sloti(name: u32, _parameter: i32, value: i32) {
    with_mock(|mock| {
        mock.slots.insert(name, value);
    });
}

unsafe extern "C" fn mock_source3f(name: u32, parameter: i32, x: f32, y: f32, z: f32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.f3.insert(parameter, [x, y, z]);
        }
    });
}

unsafe extern "C" fn mock_source3i(name: u32, _parameter: i32, slot: i32, send: i32, filter: i32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.aux.insert(send, (slot, filter));
        }
    });
}

unsafe extern "C" fn mock_sourcef(name: u32, parameter: i32, value: f32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.f.insert(parameter, value);
        }
    });
}

unsafe extern "C" fn mock_sourcefv(name: u32, parameter: i32, values: *const f32) {
    let values = unsafe { std::slice::from_raw_parts(values, 2) }.to_vec();
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.fv.insert(parameter, values);
        }
    });
}

unsafe extern "C" fn mock_sourcei(name: u32, parameter: i32, value: i32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.i.insert(parameter, value);
        }
    });
}

unsafe extern "C" fn mock_source_pause(name: u32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.state = 0x1013;
        }
    });
}

unsafe extern "C" fn mock_source_play(name: u32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.state = 0x1012;
            source.plays += 1;
        }
    });
}

unsafe extern "C" fn mock_source_stop(name: u32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            source.state = 0x1014;
        }
    });
}

unsafe extern "C" fn mock_unqueue_buffers(name: u32, count: i32, out: *mut u32) {
    with_mock(|mock| {
        if let Some(source) = mock.sources.get_mut(&name) {
            for index in 0..count as usize {
                let buffer = source.queue.pop_front().unwrap_or(0);
                unsafe { *out.add(index) = buffer };
            }
            source.processed -= count;
        }
    });
}

fn take_mock_name() -> u32 {
    return with_mock(|mock| {
        let name = mock.next_name;
        mock.next_name += 1;
        name
    });
}

const AL_DIRECT_FILTER: i32 = 0x20005;
