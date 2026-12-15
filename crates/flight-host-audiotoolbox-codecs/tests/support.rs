//! A scripted stand-in for AudioToolbox: the same C signatures the real table holds, over
//! per-thread state. Opening reads the whole input back through the decoder's callbacks in 7-byte
//! steps (and once past the end); reading yields `total_frames` interleaved frames, at most
//! `frames_per_read` per call, whose samples follow `get_fake_sample`.

use std::cell::RefCell;
use std::ffi::c_void;
use std::future::Future;
use std::task::{Poll, Waker};

use flight_host_audiotoolbox_codecs::*;

/// The stream one test scripts.
#[derive(Clone)]
pub(crate) struct FakeScenario {
    pub(crate) channels: u32,
    pub(crate) frames_per_read: usize,
    pub(crate) has_stream: bool,
    pub(crate) sample_rate: f64,
    pub(crate) total_frames: usize,
}

/// What the decoder did to the fake framework.
#[derive(Clone, Default)]
pub(crate) struct FakeLog {
    pub(crate) client_format: Option<AudioToolboxStreamDescription>,
    pub(crate) closed: usize,
    pub(crate) disposed: usize,
    pub(crate) hint: u32,
    pub(crate) opened: usize,
    pub(crate) read_back: Vec<u8>,
    pub(crate) reads: usize,
}

pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

/// A table over the fake framework, with `scenario` scripted for this thread.
pub(crate) fn create_fake_audiotoolbox_api(scenario: FakeScenario) -> AudioToolboxApi {
    FAKE.with(|fake| {
        *fake.borrow_mut() = Some(FakeState {
            log: FakeLog::default(),
            position: 0,
            scenario,
        });
    });
    return AudioToolboxApi {
        audio_file_close: fake_audio_file_close,
        audio_file_open_with_callbacks: fake_audio_file_open,
        ext_audio_file_dispose: fake_ext_audio_file_dispose,
        ext_audio_file_get_property: fake_ext_audio_file_get_property,
        ext_audio_file_read: fake_ext_audio_file_read,
        ext_audio_file_set_property: fake_ext_audio_file_set_property,
        ext_audio_file_wrap_audio_file_id: fake_ext_audio_file_wrap,
    };
}

pub(crate) fn create_scenario() -> FakeScenario {
    return FakeScenario {
        channels: 2,
        frames_per_read: 1000,
        has_stream: true,
        sample_rate: 44_100.0,
        total_frames: 2_500,
    };
}

/// What the fake framework recorded on this thread.
pub(crate) fn get_fake_log() -> FakeLog {
    return FAKE.with(|fake| fake.borrow().as_ref().unwrap().log.clone());
}

/// The decoded sample of `frame` on `channel`.
pub(crate) fn get_fake_sample(frame: usize, channel: usize) -> f32 {
    return (frame as f32) / 4096.0 - (channel as f32) * 0.25;
}

struct FakeState {
    log: FakeLog,
    position: usize,
    scenario: FakeScenario,
}

fn with_state<T>(visit: impl FnOnce(&mut FakeState) -> T) -> T {
    return FAKE.with(|fake| visit(fake.borrow_mut().as_mut().unwrap()));
}

extern "C" fn fake_audio_file_close(_file: *mut c_void) -> i32 {
    with_state(|state| state.log.closed += 1);
    return 0;
}

extern "C" fn fake_audio_file_open(
    client: *mut c_void,
    read: AudioToolboxReadCallback,
    write: *const c_void,
    get_size: AudioToolboxGetSizeCallback,
    set_size: *const c_void,
    hint: u32,
    out: *mut *mut c_void,
) -> i32 {
    assert!(write.is_null() && set_size.is_null());
    // SAFETY: the callbacks and client data are the decoder's own.
    let size = unsafe { get_size(client) } as usize;
    let mut bytes = Vec::new();
    let mut position = 0;
    loop {
        let mut chunk = [0u8; 7];
        let mut actual = 0;
        // SAFETY: as above; the chunk holds the 7 bytes requested.
        let status = unsafe {
            read(
                client,
                position as i64,
                7,
                chunk.as_mut_ptr().cast(),
                &mut actual,
            )
        };
        assert_eq!(status, 0);
        bytes.extend_from_slice(&chunk[..actual as usize]);
        position += actual as usize;
        if actual == 0 {
            break;
        }
    }
    assert_eq!(bytes.len(), size);
    with_state(|state| {
        state.log.hint = hint;
        state.log.read_back = bytes.clone();
    });
    if bytes.starts_with(b"BAD") {
        return 0x6474_613f;
    }
    with_state(|state| state.log.opened += 1);
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = std::ptr::NonNull::<u8>::dangling().as_ptr().cast() };
    return 0;
}

extern "C" fn fake_ext_audio_file_dispose(_file: *mut c_void) -> i32 {
    with_state(|state| state.log.disposed += 1);
    return 0;
}

extern "C" fn fake_ext_audio_file_get_property(
    _file: *mut c_void,
    property: u32,
    size: *mut u32,
    value: *mut c_void,
) -> i32 {
    assert_eq!(property, u32::from_be_bytes(*b"ffmt"));
    // SAFETY: the decoder passes a stream description of the stated size.
    unsafe {
        assert_eq!(*size as usize, size_of::<AudioToolboxStreamDescription>());
        let (rate, channels) =
            with_state(|state| (state.scenario.sample_rate, state.scenario.channels));
        *(value as *mut AudioToolboxStreamDescription) = AudioToolboxStreamDescription {
            sample_rate: rate,
            format_id: u32::from_be_bytes(*b"aac "),
            channels_per_frame: channels,
            frames_per_packet: 1024,
            ..Default::default()
        };
    }
    return 0;
}

extern "C" fn fake_ext_audio_file_read(
    _file: *mut c_void,
    frames: *mut u32,
    list: *mut AudioToolboxBufferList,
) -> i32 {
    with_state(|state| {
        state.log.reads += 1;
        let channels = state.scenario.channels as usize;
        // SAFETY: the decoder passes a frame count and a one-buffer list sized for it.
        unsafe {
            let buffer = (*list).buffers[0];
            assert_eq!((*list).number_buffers, 1);
            assert_eq!(buffer.number_channels as usize, channels);
            let capacity = buffer.data_byte_size as usize / (4 * channels);
            let count = (*frames as usize)
                .min(capacity)
                .min(state.scenario.frames_per_read)
                .min(state.scenario.total_frames - state.position);
            let samples = std::slice::from_raw_parts_mut(buffer.data as *mut f32, count * channels);
            for frame in 0..count {
                for channel in 0..channels {
                    samples[frame * channels + channel] =
                        get_fake_sample(state.position + frame, channel);
                }
            }
            state.position += count;
            *frames = count as u32;
        }
    });
    return 0;
}

extern "C" fn fake_ext_audio_file_set_property(
    _file: *mut c_void,
    property: u32,
    size: u32,
    value: *const c_void,
) -> i32 {
    assert_eq!(property, u32::from_be_bytes(*b"cfmt"));
    assert_eq!(size as usize, size_of::<AudioToolboxStreamDescription>());
    // SAFETY: the decoder passes a stream description of the stated size.
    let format = unsafe { *(value as *const AudioToolboxStreamDescription) };
    with_state(|state| state.log.client_format = Some(format));
    return 0;
}

extern "C" fn fake_ext_audio_file_wrap(
    _file: *mut c_void,
    for_writing: u8,
    out: *mut *mut c_void,
) -> i32 {
    assert_eq!(for_writing, 0);
    if !with_state(|state| state.scenario.has_stream) {
        return 0x7479_703f;
    }
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = std::ptr::NonNull::<u16>::dangling().as_ptr().cast() };
    return 0;
}

thread_local! {
    static FAKE: RefCell<Option<FakeState>> = const { RefCell::new(None) };
}
