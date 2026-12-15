//! A scripted stand-in for the CoreFoundation, CoreMedia, CoreVideo and VideoToolbox calls the
//! decoder makes: the same C signatures the real table holds, over per-thread state. Each decoded
//! sample becomes one picture whose visible pixels follow `get_fake_sample` for the sample's last
//! byte, with 0xEE row padding; the session holds two pictures back and releases them in
//! presentation order, as temporal processing does.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{c_int, c_void};
use std::sync::{Arc, Mutex};

use flight_host_videotoolbox_codecs::*;
use flight_video_codec::*;

/// The decoded-picture layout and session behaviour one test scripts.
#[derive(Clone)]
pub(crate) struct FakeScenario {
    pub(crate) fail_decode: bool,
    pub(crate) height: usize,
    pub(crate) matrix_709: bool,
    pub(crate) pixel_format: u32,
    pub(crate) row_padding: usize,
    pub(crate) width: usize,
}

/// What the decoder did to the fake frameworks.
#[derive(Clone, Default)]
pub(crate) struct FakeLog {
    pub(crate) decode_flags: Vec<u32>,
    pub(crate) hevc: Option<bool>,
    pub(crate) invalidated: bool,
    pub(crate) length_size: i32,
    pub(crate) live_objects: i32,
    pub(crate) parameter_sets: Vec<Vec<u8>>,
    pub(crate) requested_pixel_format: Option<i32>,
    pub(crate) samples: Vec<(Vec<u8>, i64)>,
}

/// One visible sample of the picture decoded from a packet ending in `seed`: plane 0 is Y, 1 is
/// Cb, 2 is Cr.
pub(crate) fn get_fake_sample(seed: u8, plane: usize, x: usize, y: usize) -> u8 {
    let seed = usize::from(seed);
    return match plane {
        0 => (seed * 16 + x + 3 * y) as u8,
        1 => (seed * 16 + 100 + x + 5 * y) as u8,
        _ => (seed * 16 + 200 + 2 * x + y) as u8,
    };
}

/// A table over the fake frameworks, with `scenario` scripted for this thread.
pub(crate) fn create_fake_videotoolbox_api(scenario: FakeScenario) -> VideoToolboxApi {
    FAKE.with(|fake| {
        *fake.borrow_mut() = Some(FakeState {
            log: FakeLog::default(),
            scenario,
        });
    });
    return VideoToolboxApi {
        block_buffer_create_with_memory_block: fake_block_buffer_create,
        block_buffer_replace_data_bytes: fake_block_buffer_replace_data_bytes,
        buffer_get_attachment: fake_buffer_get_attachment,
        dictionary_create: fake_dictionary_create,
        dictionary_key_callbacks: VideoToolboxSymbol(std::ptr::null()),
        dictionary_value_callbacks: VideoToolboxSymbol(std::ptr::null()),
        equal: fake_equal,
        format_description_create_from_h264_parameter_sets: fake_format_create_h264,
        format_description_create_from_hevc_parameter_sets: fake_format_create_hevc,
        number_create: fake_number_create,
        pixel_buffer_get_base_address_of_plane: fake_pixel_buffer_get_base_address_of_plane,
        pixel_buffer_get_bytes_per_row_of_plane: fake_pixel_buffer_get_bytes_per_row_of_plane,
        pixel_buffer_get_height: fake_pixel_buffer_get_height,
        pixel_buffer_get_pixel_format_type: fake_pixel_buffer_get_pixel_format_type,
        pixel_buffer_pixel_format_type_key: VideoToolboxSymbol(PIXEL_FORMAT_KEY.as_ptr().cast()),
        pixel_buffer_get_width: fake_pixel_buffer_get_width,
        pixel_buffer_lock_base_address: fake_pixel_buffer_lock,
        pixel_buffer_unlock_base_address: fake_pixel_buffer_lock,
        release: fake_release,
        sample_buffer_create_ready: fake_sample_buffer_create_ready,
        session_create: fake_session_create,
        session_decode_frame: fake_session_decode_frame,
        session_finish_delayed_frames: fake_session_finish_delayed_frames,
        session_invalidate: fake_session_invalidate,
        session_wait_for_asynchronous_frames: fake_session_wait,
        ycbcr_matrix_key: VideoToolboxSymbol(MATRIX_KEY.as_ptr().cast()),
        ycbcr_matrix_itu_r_709: VideoToolboxSymbol(MATRIX_709.as_ptr().cast()),
    };
}

/// What the fake frameworks recorded on this thread.
pub(crate) fn get_fake_log() -> FakeLog {
    return FAKE.with(|fake| fake.borrow().as_ref().unwrap().log.clone());
}

/// Registers `video/x-test-es`, handing out `packets` (timestamp, duration, bytes) in decode order
/// on one `codec` track with `codec_private`.
pub(crate) fn register_test_demuxer(
    registry: &mut VideoCodecRegistry,
    codec: &str,
    codec_private: Vec<u8>,
    packets: Vec<(i64, Option<u64>, Vec<u8>)>,
) {
    let packets = Arc::new(Mutex::new(Some(packets)));
    let codec = codec.to_string();
    register_video_demuxer(
        registry,
        "video/x-test-es",
        Arc::new(move |_, _| {
            let packets = packets.lock().unwrap().take().unwrap_or_default();
            return Ok(Box::new(TestDemuxer {
                packets: packets
                    .into_iter()
                    .enumerate()
                    .map(
                        |(index, (timestamp_us, duration_us, data))| EncodedVideoPacket {
                            data: data.into_boxed_slice(),
                            duration_us,
                            is_keyframe: index == 0,
                            timestamp_us,
                        },
                    )
                    .collect(),
                track: VideoTrackInfo {
                    codec: codec.clone(),
                    codec_private: codec_private.clone().into_boxed_slice(),
                    height: 18,
                    width: 32,
                },
            }) as Box<dyn VideoDemuxer>);
        }),
    );
}

enum FakeObject {
    Block(Vec<u8>),
    Dictionary(i32),
    Format,
    Image(FakeImage),
    Number(i32),
    Sample(Vec<u8>, i64),
    Session(FakeSession),
}

struct FakeImage {
    height: usize,
    planes: Vec<(Vec<u8>, usize)>,
    pixel_format: u32,
    width: usize,
}

struct FakeSession {
    callback: unsafe extern "C" fn(
        *mut c_void,
        *mut c_void,
        i32,
        u32,
        *mut c_void,
        VideoToolboxTime,
        VideoToolboxTime,
    ),
    held: Vec<(u8, i64)>,
    refcon: *mut c_void,
}

struct FakeState {
    log: FakeLog,
    scenario: FakeScenario,
}

struct TestDemuxer {
    packets: VecDeque<EncodedVideoPacket>,
    track: VideoTrackInfo,
}

impl VideoDemuxer for TestDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return &self.track;
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return Ok(self.packets.pop_front());
    }
}

fn with_state<T>(visit: impl FnOnce(&mut FakeState) -> T) -> T {
    return FAKE.with(|fake| visit(fake.borrow_mut().as_mut().unwrap()));
}

fn create_object(object: FakeObject) -> *mut c_void {
    with_state(|state| state.log.live_objects += 1);
    return Box::into_raw(Box::new(object)).cast();
}

// SAFETY: every handle the fake hands out is a boxed FakeObject until released.
unsafe fn read_object<'a>(handle: *const c_void) -> &'a mut FakeObject {
    // SAFETY: see the function's contract.
    return unsafe { &mut *(handle as *mut FakeObject) };
}

fn render_fake_image(scenario: &FakeScenario, seed: u8) -> FakeImage {
    let (width, height) = (scenario.width, scenario.height);
    let (chroma_width, chroma_height) = (width.div_ceil(2), height.div_ceil(2));
    let plane = |columns: usize, rows: usize, write: &dyn Fn(&mut [u8], usize, usize)| {
        let stride = columns + scenario.row_padding;
        let mut bytes = vec![0xEE_u8; stride * rows];
        for y in 0..rows {
            write(&mut bytes[y * stride..y * stride + columns], y, columns);
        }
        return (bytes, stride);
    };
    let luma = plane(width, height, &|row, y, columns| {
        for (x, sample) in row[..columns].iter_mut().enumerate() {
            *sample = get_fake_sample(seed, 0, x, y);
        }
    });
    let planes = if scenario.pixel_format == u32::from_be_bytes(*b"y420") {
        vec![
            luma,
            plane(chroma_width, chroma_height, &|row, y, columns| {
                for (x, sample) in row[..columns].iter_mut().enumerate() {
                    *sample = get_fake_sample(seed, 1, x, y);
                }
            }),
            plane(chroma_width, chroma_height, &|row, y, columns| {
                for (x, sample) in row[..columns].iter_mut().enumerate() {
                    *sample = get_fake_sample(seed, 2, x, y);
                }
            }),
        ]
    } else {
        vec![
            luma,
            plane(chroma_width * 2, chroma_height, &|row, y, _| {
                for x in 0..chroma_width {
                    row[2 * x] = get_fake_sample(seed, 1, x, y);
                    row[2 * x + 1] = get_fake_sample(seed, 2, x, y);
                }
            }),
        ]
    };
    return FakeImage {
        height,
        planes,
        pixel_format: scenario.pixel_format,
        width,
    };
}

// Delivers the held picture with the smallest timestamp to the session's callback.
fn deliver_earliest(session: *mut c_void) {
    // SAFETY: the decoder passes the session the fake created.
    let FakeObject::Session(fake) = (unsafe { read_object(session) }) else {
        panic!("not a session");
    };
    let earliest = (0..fake.held.len())
        .min_by_key(|index| fake.held[*index].1)
        .unwrap();
    let (seed, timestamp) = fake.held.remove(earliest);
    let (callback, refcon) = (fake.callback, fake.refcon);
    let (scenario, fail) = with_state(|state| (state.scenario.clone(), state.scenario.fail_decode));
    let image = if fail {
        std::ptr::null_mut()
    } else {
        create_object(FakeObject::Image(render_fake_image(&scenario, seed)))
    };
    let time = VideoToolboxTime {
        value: timestamp,
        timescale: 1_000_000,
        flags: 1,
        epoch: 0,
    };
    // SAFETY: the callback and refcon are the ones the decoder registered.
    unsafe {
        callback(
            refcon,
            std::ptr::null_mut(),
            if fail { -12909 } else { 0 },
            0,
            image,
            time,
            VideoToolboxTime::default(),
        );
    }
    if !image.is_null() {
        fake_release(image);
    }
}

extern "C" fn fake_block_buffer_create(
    _allocator: *const c_void,
    memory: *mut c_void,
    length: usize,
    _block_allocator: *const c_void,
    _custom: *const c_void,
    _offset: usize,
    _data_length: usize,
    _flags: u32,
    out: *mut *mut c_void,
) -> i32 {
    assert!(memory.is_null());
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = create_object(FakeObject::Block(vec![0; length])) };
    return 0;
}

extern "C" fn fake_block_buffer_replace_data_bytes(
    source: *const c_void,
    block: *mut c_void,
    offset: usize,
    length: usize,
) -> i32 {
    // SAFETY: the decoder passes a block the fake created and `length` readable source bytes.
    unsafe {
        let FakeObject::Block(bytes) = read_object(block) else {
            panic!("not a block buffer");
        };
        bytes[offset..offset + length]
            .copy_from_slice(std::slice::from_raw_parts(source.cast(), length));
    }
    return 0;
}

extern "C" fn fake_buffer_get_attachment(
    _buffer: *mut c_void,
    key: *const c_void,
    _mode: *mut u32,
) -> *const c_void {
    assert_eq!(key, MATRIX_KEY.as_ptr().cast());
    return if with_state(|state| state.scenario.matrix_709) {
        MATRIX_709.as_ptr().cast()
    } else {
        std::ptr::null()
    };
}

extern "C" fn fake_dictionary_create(
    _allocator: *const c_void,
    keys: *const *const c_void,
    values: *const *const c_void,
    count: isize,
    _key_callbacks: *const c_void,
    _value_callbacks: *const c_void,
) -> *const c_void {
    assert_eq!(count, 1);
    // SAFETY: the decoder passes one key and one value.
    let (key, value) = unsafe { (*keys, *values) };
    assert_eq!(key, PIXEL_FORMAT_KEY.as_ptr().cast());
    // SAFETY: the value is a number the fake created.
    let FakeObject::Number(number) = (unsafe { read_object(value) }) else {
        panic!("not a number");
    };
    let number = *number;
    return create_object(FakeObject::Dictionary(number));
}

extern "C" fn fake_equal(left: *const c_void, right: *const c_void) -> u8 {
    return u8::from(left == right);
}

fn record_format(
    hevc: bool,
    count: usize,
    pointers: *const *const u8,
    sizes: *const usize,
    length_size: c_int,
    out: *mut *mut c_void,
) -> i32 {
    let sets = (0..count)
        // SAFETY: the decoder passes `count` pointers and sizes.
        .map(|index| {
            unsafe { std::slice::from_raw_parts(*pointers.add(index), *sizes.add(index)) }.to_vec()
        })
        .collect();
    with_state(|state| {
        state.log.hevc = Some(hevc);
        state.log.parameter_sets = sets;
        state.log.length_size = length_size;
    });
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = create_object(FakeObject::Format) };
    return 0;
}

extern "C" fn fake_format_create_h264(
    _allocator: *const c_void,
    count: usize,
    pointers: *const *const u8,
    sizes: *const usize,
    length_size: c_int,
    out: *mut *mut c_void,
) -> i32 {
    return record_format(false, count, pointers, sizes, length_size, out);
}

extern "C" fn fake_format_create_hevc(
    _allocator: *const c_void,
    count: usize,
    pointers: *const *const u8,
    sizes: *const usize,
    length_size: c_int,
    _extensions: *const c_void,
    out: *mut *mut c_void,
) -> i32 {
    return record_format(true, count, pointers, sizes, length_size, out);
}

extern "C" fn fake_number_create(
    _allocator: *const c_void,
    kind: isize,
    value: *const c_void,
) -> *const c_void {
    assert_eq!(kind, 3);
    // SAFETY: the decoder passes a 32-bit integer for kCFNumberSInt32Type.
    let value = unsafe { *(value as *const i32) };
    return create_object(FakeObject::Number(value));
}

fn read_image<'a>(image: *mut c_void) -> &'a FakeImage {
    // SAFETY: the decoder passes the image the fake handed to its callback.
    let FakeObject::Image(image) = (unsafe { read_object(image) }) else {
        panic!("not an image");
    };
    return image;
}

extern "C" fn fake_pixel_buffer_get_base_address_of_plane(
    image: *mut c_void,
    plane: usize,
) -> *mut u8 {
    return read_image(image).planes[plane].0.as_ptr().cast_mut();
}

extern "C" fn fake_pixel_buffer_get_bytes_per_row_of_plane(
    image: *mut c_void,
    plane: usize,
) -> usize {
    return read_image(image).planes[plane].1;
}

extern "C" fn fake_pixel_buffer_get_height(image: *mut c_void) -> usize {
    return read_image(image).height;
}

extern "C" fn fake_pixel_buffer_get_pixel_format_type(image: *mut c_void) -> u32 {
    return read_image(image).pixel_format;
}

extern "C" fn fake_pixel_buffer_get_width(image: *mut c_void) -> usize {
    return read_image(image).width;
}

extern "C" fn fake_pixel_buffer_lock(_image: *mut c_void, flags: u64) -> i32 {
    assert_eq!(flags, 1, "pictures are locked read-only");
    return 0;
}

extern "C" fn fake_release(handle: *const c_void) {
    // SAFETY: every released handle is a boxed FakeObject the fake created.
    drop(unsafe { Box::from_raw(handle as *mut FakeObject) });
    with_state(|state| state.log.live_objects -= 1);
}

extern "C" fn fake_sample_buffer_create_ready(
    _allocator: *const c_void,
    block: *mut c_void,
    _format: *mut c_void,
    samples: isize,
    timings: isize,
    timing: *const VideoToolboxSampleTimingInfo,
    sizes: isize,
    _size_array: *const usize,
    out: *mut *mut c_void,
) -> i32 {
    assert_eq!((samples, timings, sizes), (1, 1, 1));
    // SAFETY: the decoder passes a block the fake created and one timing entry.
    let (bytes, timing) = unsafe {
        let FakeObject::Block(bytes) = read_object(block) else {
            panic!("not a block buffer");
        };
        (bytes.clone(), *timing)
    };
    assert_eq!(timing.presentation_time_stamp.timescale, 1_000_000);
    let timestamp = timing.presentation_time_stamp.value;
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = create_object(FakeObject::Sample(bytes, timestamp)) };
    return 0;
}

extern "C" fn fake_session_create(
    _allocator: *const c_void,
    _format: *mut c_void,
    _specification: *const c_void,
    attributes: *const c_void,
    record: *const VideoToolboxOutputCallbackRecord,
    out: *mut *mut c_void,
) -> i32 {
    // SAFETY: the decoder passes a dictionary the fake created and a valid callback record.
    let (requested, callback, refcon) = unsafe {
        let FakeObject::Dictionary(requested) = read_object(attributes) else {
            panic!("not a dictionary");
        };
        (*requested, (*record).callback, (*record).refcon)
    };
    with_state(|state| state.log.requested_pixel_format = Some(requested));
    let session = create_object(FakeObject::Session(FakeSession {
        callback,
        held: Vec::new(),
        refcon,
    }));
    // SAFETY: the decoder passes a valid out parameter.
    unsafe { *out = session };
    return 0;
}

extern "C" fn fake_session_decode_frame(
    session: *mut c_void,
    sample: *mut c_void,
    flags: u32,
    _source_refcon: *mut c_void,
    _info: *mut u32,
) -> i32 {
    // SAFETY: the decoder passes a sample and session the fake created.
    let held = unsafe {
        let FakeObject::Sample(bytes, timestamp) = read_object(sample) else {
            panic!("not a sample");
        };
        let (bytes, timestamp) = (bytes.clone(), *timestamp);
        with_state(|state| {
            state.log.decode_flags.push(flags);
            state.log.samples.push((bytes.clone(), timestamp));
        });
        let FakeObject::Session(fake) = read_object(session) else {
            panic!("not a session");
        };
        fake.held.push((*bytes.last().unwrap(), timestamp));
        fake.held.len()
    };
    if held > 2 {
        deliver_earliest(session);
    }
    return 0;
}

extern "C" fn fake_session_finish_delayed_frames(session: *mut c_void) -> i32 {
    // SAFETY: the decoder passes the session the fake created.
    while let FakeObject::Session(fake) = (unsafe { read_object(session) })
        && !fake.held.is_empty()
    {
        deliver_earliest(session);
    }
    return 0;
}

extern "C" fn fake_session_invalidate(_session: *mut c_void) {
    with_state(|state| state.log.invalidated = true);
}

extern "C" fn fake_session_wait(_session: *mut c_void) -> i32 {
    return 0;
}

static MATRIX_709: [u8; 4] = *b"709\0";
static MATRIX_KEY: [u8; 4] = *b"mtx\0";
static PIXEL_FORMAT_KEY: [u8; 4] = *b"pxf\0";

thread_local! {
    static FAKE: RefCell<Option<FakeState>> = const { RefCell::new(None) };
}
