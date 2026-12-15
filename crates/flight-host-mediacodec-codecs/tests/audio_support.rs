//! A scripted stand-in for the NDK extractor, custom data source and an AAC MediaCodec: the same
//! C signatures the real audio table holds, over per-thread state. Attaching the source reads the
//! whole input back through the decoder's callbacks in 5-byte steps; each queued sample decodes to
//! `frames_per_sample` frames in the scenario's output layout, whose samples follow
//! `get_fake_audio_sample`.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_void};

use flight_host_mediacodec_codecs::*;

/// The container and decoder one test scripts.
#[derive(Clone)]
pub(crate) struct FakeAudioScenario {
    pub(crate) busy_inputs: usize,
    pub(crate) frames_per_sample: usize,
    pub(crate) has_decoder: bool,
    pub(crate) output_channels: i32,
    pub(crate) output_encoding: Option<i32>,
    pub(crate) output_rate: i32,
    pub(crate) samples: usize,
    pub(crate) tracks: Vec<(&'static str, i32, i32)>,
}

/// What the decoder did to the fake NDK.
#[derive(Clone, Default)]
pub(crate) struct FakeAudioLog {
    pub(crate) codec_deleted: usize,
    pub(crate) configured_encoding: Option<i32>,
    pub(crate) data_sources_deleted: usize,
    pub(crate) extractors_deleted: usize,
    pub(crate) inputs: Vec<(Vec<u8>, u64, u32)>,
    pub(crate) live_formats: i32,
    pub(crate) read_back: Vec<u8>,
    pub(crate) released: usize,
    pub(crate) selected: Option<usize>,
    pub(crate) stopped: usize,
}

pub(crate) fn create_audio_scenario() -> FakeAudioScenario {
    return FakeAudioScenario {
        busy_inputs: 0,
        frames_per_sample: 1024,
        has_decoder: true,
        output_channels: 2,
        output_encoding: Some(4),
        output_rate: 44_100,
        samples: 3,
        tracks: vec![("video/avc", 0, 0), ("audio/mp4a-latm", 2, 22_050)],
    };
}

/// A table over the fake NDK, with `scenario` scripted for this thread.
pub(crate) fn create_fake_mediacodec_audio_api(scenario: FakeAudioScenario) -> MediaCodecAudioApi {
    FAKE_AUDIO.with(|fake| {
        *fake.borrow_mut() = Some(FakeAudio {
            announced: false,
            busy_remaining: 0,
            callbacks: None,
            input: vec![0; 1 << 12],
            lent: HashMap::new(),
            log: FakeAudioLog::default(),
            next_index: 0,
            next_sample: 0,
            outputs: VecDeque::new(),
            scenario,
            produced_frames: 0,
        });
    });
    return MediaCodecAudioApi {
        codec: MediaCodecApi {
            codec_configure: fake_codec_configure,
            codec_create_decoder_by_type: fake_codec_create,
            codec_delete: fake_codec_delete,
            codec_dequeue_input_buffer: fake_codec_dequeue_input,
            codec_dequeue_output_buffer: fake_codec_dequeue_output,
            codec_get_input_buffer: fake_codec_get_input_buffer,
            codec_get_output_buffer: fake_codec_get_output_buffer,
            codec_get_output_format: fake_codec_get_output_format,
            codec_queue_input_buffer: fake_codec_queue_input,
            codec_release_output_buffer: fake_codec_release_output,
            codec_start: fake_codec_start,
            codec_stop: fake_codec_stop,
            format_delete: fake_format_delete,
            format_get_int32: fake_format_get_int32,
            format_new: fake_format_new,
            format_set_int32: fake_format_set_int32,
            format_set_string: fake_format_set_string,
        },
        data_source_delete: fake_data_source_delete,
        data_source_new: fake_data_source_new,
        data_source_set_close: fake_data_source_set_close,
        data_source_set_get_size: fake_data_source_set_get_size,
        data_source_set_read_at: fake_data_source_set_read_at,
        data_source_set_userdata: fake_data_source_set_userdata,
        extractor_advance: fake_extractor_advance,
        extractor_delete: fake_extractor_delete,
        extractor_get_sample_time: fake_extractor_get_sample_time,
        extractor_get_track_count: fake_extractor_get_track_count,
        extractor_get_track_format: fake_extractor_get_track_format,
        extractor_new: fake_extractor_new,
        extractor_read_sample_data: fake_extractor_read_sample_data,
        extractor_select_track: fake_extractor_select_track,
        extractor_set_data_source_custom: fake_extractor_set_data_source,
        format_get_string: fake_format_get_string,
    };
}

/// What the fake NDK recorded on this thread.
pub(crate) fn get_fake_audio_log() -> FakeAudioLog {
    return with_audio(|fake| fake.log.clone());
}

/// The decoded value of `frame` on `channel`, exactly representable as both f32 and i16 / 32768.
pub(crate) fn get_fake_audio_sample(frame: usize, channel: usize) -> f32 {
    let step = ((frame * 7 + channel * 3_001) % 4_096) as i32 - 2_048;
    return step as f32 / 4_096.0;
}

#[derive(Default)]
struct FakeAudioFormat {
    ints: HashMap<String, i32>,
    strings: HashMap<String, CString>,
}

struct FakeAudio {
    announced: bool,
    busy_remaining: usize,
    callbacks: Option<(
        *mut c_void,
        MediaCodecDataSourceReadAt,
        MediaCodecDataSourceGetSize,
    )>,
    input: Vec<u8>,
    lent: HashMap<usize, Vec<u8>>,
    log: FakeAudioLog,
    next_index: usize,
    next_sample: usize,
    outputs: VecDeque<(Vec<u8>, u32)>,
    produced_frames: usize,
    scenario: FakeAudioScenario,
}

fn with_audio<T>(visit: impl FnOnce(&mut FakeAudio) -> T) -> T {
    return FAKE_AUDIO.with(|fake| visit(fake.borrow_mut().as_mut().unwrap()));
}

fn create_format(format: FakeAudioFormat) -> *mut c_void {
    with_audio(|fake| fake.log.live_formats += 1);
    return Box::into_raw(Box::new(format)).cast();
}

fn read_format<'a>(format: *mut c_void) -> &'a mut FakeAudioFormat {
    // SAFETY: every format handed to the decoder is a boxed FakeAudioFormat until deleted.
    return unsafe { &mut *(format as *mut FakeAudioFormat) };
}

fn read_key(key: *const c_char) -> String {
    // SAFETY: the decoder passes NUL-terminated keys.
    return unsafe { CStr::from_ptr(key) }
        .to_string_lossy()
        .into_owned();
}

// One decoded output buffer of `frames` frames in the scenario's layout.
fn render_pcm(fake: &mut FakeAudio, frames: usize) -> Vec<u8> {
    let channels = fake.scenario.output_channels as usize;
    let float = fake.scenario.output_encoding == Some(4);
    let mut bytes = Vec::new();
    for frame in 0..frames {
        for channel in 0..channels {
            let value = get_fake_audio_sample(fake.produced_frames + frame, channel);
            if float {
                bytes.extend_from_slice(&value.to_le_bytes());
            } else {
                bytes.extend_from_slice(&((value * 32_768.0) as i16).to_le_bytes());
            }
        }
    }
    fake.produced_frames += frames;
    return bytes;
}

extern "C" fn fake_codec_configure(
    _codec: *mut c_void,
    format: *const c_void,
    _surface: *mut c_void,
    _crypto: *mut c_void,
    _flags: u32,
) -> c_int {
    let encoding = read_format(format as *mut c_void)
        .ints
        .get("pcm-encoding")
        .copied();
    with_audio(|fake| fake.log.configured_encoding = encoding);
    return 0;
}

extern "C" fn fake_codec_create(mime_type: *const c_char) -> *mut c_void {
    let mime_type = read_key(mime_type);
    let available = with_audio(|fake| fake.scenario.has_decoder) && mime_type == "audio/mp4a-latm";
    return if available {
        std::ptr::NonNull::<u32>::dangling().as_ptr().cast()
    } else {
        std::ptr::null_mut()
    };
}

extern "C" fn fake_codec_delete(_codec: *mut c_void) -> c_int {
    with_audio(|fake| fake.log.codec_deleted += 1);
    return 0;
}

extern "C" fn fake_codec_dequeue_input(_codec: *mut c_void, _timeout: i64) -> isize {
    return with_audio(|fake| {
        if fake.busy_remaining > 0 {
            fake.busy_remaining -= 1;
            return -1;
        }
        fake.busy_remaining = fake.scenario.busy_inputs;
        return 0;
    });
}

extern "C" fn fake_codec_dequeue_output(
    _codec: *mut c_void,
    info: *mut MediaCodecBufferInfo,
    _timeout: i64,
) -> isize {
    return with_audio(|fake| {
        if fake.outputs.is_empty() {
            return -1;
        }
        if !fake.announced {
            fake.announced = true;
            return -2;
        }
        let (bytes, flags) = fake.outputs.pop_front().unwrap();
        let index = fake.next_index;
        fake.next_index += 1;
        // SAFETY: the decoder passes a valid buffer-info out parameter.
        unsafe {
            *info = MediaCodecBufferInfo {
                offset: 0,
                size: bytes.len() as i32,
                presentation_time_us: 0,
                flags,
            };
        }
        fake.lent.insert(index, bytes);
        return index as isize;
    });
}

extern "C" fn fake_codec_get_input_buffer(
    _codec: *mut c_void,
    _index: usize,
    size: *mut usize,
) -> *mut u8 {
    return with_audio(|fake| {
        // SAFETY: the decoder passes a valid size out parameter.
        unsafe { *size = fake.input.len() };
        return fake.input.as_mut_ptr();
    });
}

extern "C" fn fake_codec_get_output_buffer(
    _codec: *mut c_void,
    index: usize,
    size: *mut usize,
) -> *mut u8 {
    return with_audio(|fake| {
        let bytes = fake.lent.get_mut(&index).unwrap();
        // SAFETY: the decoder passes a valid size out parameter.
        unsafe { *size = bytes.len() };
        return bytes.as_mut_ptr();
    });
}

extern "C" fn fake_codec_get_output_format(_codec: *mut c_void) -> *mut c_void {
    let mut format = FakeAudioFormat::default();
    with_audio(|fake| {
        format
            .ints
            .insert("channel-count".into(), fake.scenario.output_channels);
        format
            .ints
            .insert("sample-rate".into(), fake.scenario.output_rate);
        if let Some(encoding) = fake.scenario.output_encoding {
            format.ints.insert("pcm-encoding".into(), encoding);
        }
    });
    return create_format(format);
}

extern "C" fn fake_codec_queue_input(
    _codec: *mut c_void,
    _index: usize,
    offset: c_long,
    size: usize,
    time: u64,
    flags: u32,
) -> c_int {
    with_audio(|fake| {
        let start = offset as usize;
        let bytes = fake.input[start..start + size].to_vec();
        fake.log.inputs.push((bytes, time, flags));
        if flags & 4 != 0 {
            fake.outputs.push_back((Vec::new(), 4));
        } else {
            let frames = fake.scenario.frames_per_sample;
            let pcm = render_pcm(fake, frames);
            fake.outputs.push_back((pcm, 0));
        }
    });
    return 0;
}

extern "C" fn fake_codec_release_output(_codec: *mut c_void, index: usize, _render: bool) -> c_int {
    with_audio(|fake| {
        fake.lent.remove(&index).unwrap();
        fake.log.released += 1;
    });
    return 0;
}

extern "C" fn fake_codec_start(_codec: *mut c_void) -> c_int {
    return 0;
}

extern "C" fn fake_codec_stop(_codec: *mut c_void) -> c_int {
    with_audio(|fake| fake.log.stopped += 1);
    return 0;
}

extern "C" fn fake_data_source_delete(_source: *mut c_void) {
    with_audio(|fake| fake.log.data_sources_deleted += 1);
}

extern "C" fn fake_data_source_new() -> *mut c_void {
    return std::ptr::NonNull::<u64>::dangling().as_ptr().cast();
}

extern "C" fn fake_data_source_set_close(_source: *mut c_void, _close: MediaCodecDataSourceClose) {}

extern "C" fn fake_data_source_set_get_size(
    _source: *mut c_void,
    get_size: MediaCodecDataSourceGetSize,
) {
    with_audio(|fake| {
        let (userdata, read_at, _) = fake.callbacks.unwrap();
        fake.callbacks = Some((userdata, read_at, get_size));
    });
}

extern "C" fn fake_data_source_set_read_at(
    _source: *mut c_void,
    read_at: MediaCodecDataSourceReadAt,
) {
    with_audio(|fake| {
        let (userdata, _, get_size) = fake.callbacks.unwrap();
        fake.callbacks = Some((userdata, read_at, get_size));
    });
}

extern "C" fn fake_data_source_set_userdata(_source: *mut c_void, userdata: *mut c_void) {
    extern "C" fn unset_read(_: *mut c_void, _: i64, _: *mut c_void, _: usize) -> isize {
        return -1;
    }
    extern "C" fn unset_size(_: *mut c_void) -> isize {
        return -1;
    }
    with_audio(|fake| fake.callbacks = Some((userdata, unset_read, unset_size)));
}

extern "C" fn fake_extractor_advance(_extractor: *mut c_void) -> bool {
    return with_audio(|fake| {
        fake.next_sample += 1;
        return fake.next_sample < fake.scenario.samples;
    });
}

extern "C" fn fake_extractor_delete(_extractor: *mut c_void) -> c_int {
    with_audio(|fake| fake.log.extractors_deleted += 1);
    return 0;
}

extern "C" fn fake_extractor_get_sample_time(_extractor: *mut c_void) -> i64 {
    return with_audio(|fake| fake.next_sample as i64 * 23_220);
}

extern "C" fn fake_extractor_get_track_count(_extractor: *mut c_void) -> usize {
    return with_audio(|fake| fake.scenario.tracks.len());
}

extern "C" fn fake_extractor_get_track_format(
    _extractor: *mut c_void,
    track: usize,
) -> *mut c_void {
    let (mime_type, channels, rate) = with_audio(|fake| fake.scenario.tracks[track]);
    let mut format = FakeAudioFormat::default();
    format
        .strings
        .insert("mime".into(), CString::new(mime_type).unwrap());
    format.ints.insert("channel-count".into(), channels);
    format.ints.insert("sample-rate".into(), rate);
    return create_format(format);
}

extern "C" fn fake_extractor_new() -> *mut c_void {
    return std::ptr::NonNull::<u16>::dangling().as_ptr().cast();
}

extern "C" fn fake_extractor_read_sample_data(
    _extractor: *mut c_void,
    buffer: *mut u8,
    capacity: usize,
) -> isize {
    return with_audio(|fake| {
        if fake.next_sample >= fake.scenario.samples {
            return -1;
        }
        let sample = [0xAA, fake.next_sample as u8, 0x55];
        assert!(capacity >= sample.len());
        // SAFETY: the decoder passes a codec input buffer of `capacity` bytes.
        unsafe { std::ptr::copy_nonoverlapping(sample.as_ptr(), buffer, sample.len()) };
        return sample.len() as isize;
    });
}

extern "C" fn fake_extractor_select_track(_extractor: *mut c_void, track: usize) -> c_int {
    with_audio(|fake| fake.log.selected = Some(track));
    return 0;
}

extern "C" fn fake_extractor_set_data_source(
    _extractor: *mut c_void,
    _source: *mut c_void,
) -> c_int {
    let (userdata, read_at, get_size) = with_audio(|fake| fake.callbacks.unwrap());
    // SAFETY: the callbacks and userdata are the decoder's own.
    let size = unsafe { get_size(userdata) };
    let mut bytes = Vec::new();
    loop {
        let mut chunk = [0u8; 5];
        // SAFETY: as above; the chunk holds the 5 bytes requested.
        let read = unsafe { read_at(userdata, bytes.len() as i64, chunk.as_mut_ptr().cast(), 5) };
        if read < 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read as usize]);
    }
    assert_eq!(bytes.len() as isize, size);
    let malformed = bytes.starts_with(b"BAD");
    with_audio(|fake| fake.log.read_back = bytes);
    return if malformed { -10_000 } else { 0 };
}

extern "C" fn fake_format_delete(format: *mut c_void) -> c_int {
    // SAFETY: every format handed to the decoder came from Box::into_raw.
    drop(unsafe { Box::from_raw(format as *mut FakeAudioFormat) });
    with_audio(|fake| fake.log.live_formats -= 1);
    return 0;
}

extern "C" fn fake_format_get_int32(
    format: *mut c_void,
    key: *const c_char,
    out: *mut i32,
) -> bool {
    let Some(value) = read_format(format).ints.get(&read_key(key)).copied() else {
        return false;
    };
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = value };
    return true;
}

extern "C" fn fake_format_get_string(
    format: *mut c_void,
    key: *const c_char,
    out: *mut *const c_char,
) -> bool {
    let Some(value) = read_format(format).strings.get(&read_key(key)) else {
        return false;
    };
    // SAFETY: the decoder passes a valid out parameter; the string lives as long as the format.
    unsafe { *out = value.as_ptr() };
    return true;
}

extern "C" fn fake_format_new() -> *mut c_void {
    return create_format(FakeAudioFormat::default());
}

extern "C" fn fake_format_set_int32(format: *mut c_void, key: *const c_char, value: i32) {
    read_format(format).ints.insert(read_key(key), value);
}

extern "C" fn fake_format_set_string(
    format: *mut c_void,
    key: *const c_char,
    value: *const c_char,
) {
    // SAFETY: the decoder passes NUL-terminated values.
    let value = unsafe { CStr::from_ptr(value) }.to_owned();
    read_format(format).strings.insert(read_key(key), value);
}

thread_local! {
    static FAKE_AUDIO: RefCell<Option<FakeAudio>> = const { RefCell::new(None) };
}
