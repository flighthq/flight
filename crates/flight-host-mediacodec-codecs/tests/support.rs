//! A scripted stand-in for the NDK media library: the same C signatures the real table holds,
//! over per-thread state. Each queued access unit comes back as one decoded buffer in the scenario's
//! layout, whose visible pixels follow `get_fake_sample` and whose padding is 0xEE, so a decoder
//! that misreads stride, slice height, crop or chroma layout produces different planes.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, c_char, c_int, c_long, c_void};
use std::sync::{Arc, Mutex};

use flight_host_mediacodec_codecs::{MediaCodecApi, MediaCodecBufferInfo};
use flight_video_codec::*;

/// The decoded-buffer layout and device behaviour one test scripts.
#[derive(Clone)]
pub(crate) struct FakeScenario {
    pub(crate) buffer_height: i32,
    pub(crate) buffer_width: i32,
    pub(crate) busy_inputs: usize,
    pub(crate) color_format: i32,
    pub(crate) color_range: Option<i32>,
    pub(crate) color_standard: Option<i32>,
    pub(crate) crop: Option<[i32; 4]>,
    pub(crate) mime_types: Vec<&'static str>,
    pub(crate) slice_height: Option<i32>,
    pub(crate) stride: Option<i32>,
}

/// What the decoder did to the fake device.
#[derive(Clone, Default)]
pub(crate) struct FakeLog {
    pub(crate) configured: HashMap<String, String>,
    pub(crate) deleted: bool,
    pub(crate) inputs: Vec<(Vec<u8>, u64, u32)>,
    pub(crate) live_formats: i32,
    pub(crate) released: usize,
    pub(crate) stopped: bool,
}

/// One visible sample of picture `index`: plane 0 is Y, 1 is U, 2 is V.
pub(crate) fn get_fake_sample(index: usize, plane: usize, x: usize, y: usize) -> u8 {
    return match plane {
        0 => (index * 16 + x + 3 * y) as u8,
        1 => (index * 16 + 100 + x + 5 * y) as u8,
        _ => (index * 16 + 200 + 2 * x + y) as u8,
    };
}

/// A table over the fake device, with `scenario` scripted for this thread.
pub(crate) fn create_fake_mediacodec_api(scenario: FakeScenario) -> MediaCodecApi {
    FAKE.with(|fake| {
        *fake.borrow_mut() = Some(FakeDevice {
            scenario,
            log: FakeLog::default(),
            announced: false,
            busy_remaining: 0,
            input: vec![0; 1 << 16],
            outputs: VecDeque::new(),
            lent: HashMap::new(),
            next_index: 0,
            pictures: 0,
        });
    });
    return MediaCodecApi {
        codec_configure: fake_codec_configure,
        codec_create_decoder_by_type: fake_codec_create_decoder_by_type,
        codec_delete: fake_codec_delete,
        codec_dequeue_input_buffer: fake_codec_dequeue_input_buffer,
        codec_dequeue_output_buffer: fake_codec_dequeue_output_buffer,
        codec_get_input_buffer: fake_codec_get_input_buffer,
        codec_get_output_buffer: fake_codec_get_output_buffer,
        codec_get_output_format: fake_codec_get_output_format,
        codec_queue_input_buffer: fake_codec_queue_input_buffer,
        codec_release_output_buffer: fake_codec_release_output_buffer,
        codec_start: fake_codec_start,
        codec_stop: fake_codec_stop,
        format_delete: fake_format_delete,
        format_get_int32: fake_format_get_int32,
        format_new: fake_format_new,
        format_set_int32: fake_format_set_int32,
        format_set_string: fake_format_set_string,
    };
}

/// What the fake device recorded on this thread.
pub(crate) fn get_fake_log() -> FakeLog {
    return FAKE.with(|fake| fake.borrow().as_ref().unwrap().log.clone());
}

/// Registers `video/x-test-es`, handing out `packets` (timestamp, duration, bytes) on one `codec`
/// track of `width` x `height` with `codec_private`.
pub(crate) fn register_test_demuxer(
    registry: &mut VideoCodecRegistry,
    codec: &str,
    codec_private: Vec<u8>,
    width: usize,
    height: usize,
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
                    height,
                    width,
                },
            }) as Box<dyn VideoDemuxer>);
        }),
    );
}

struct FakeDevice {
    announced: bool,
    busy_remaining: usize,
    input: Vec<u8>,
    lent: HashMap<usize, Vec<u8>>,
    log: FakeLog,
    next_index: usize,
    outputs: VecDeque<(Vec<u8>, u64, u32)>,
    pictures: usize,
    scenario: FakeScenario,
}

#[derive(Default)]
struct FakeFormat {
    ints: HashMap<String, i32>,
    strings: HashMap<String, String>,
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

fn with_device<T>(visit: impl FnOnce(&mut FakeDevice) -> T) -> T {
    return FAKE.with(|fake| visit(fake.borrow_mut().as_mut().unwrap()));
}

fn read_c_string(value: *const c_char) -> String {
    // SAFETY: the decoder passes NUL-terminated keys and values.
    return unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned();
}

// One decoded buffer in the scenario's layout for picture `index`.
fn render_fake_buffer(scenario: &FakeScenario, index: usize) -> Vec<u8> {
    let stride = scenario.stride.unwrap_or(scenario.buffer_width) as usize;
    let slice_height = scenario.slice_height.unwrap_or(scenario.buffer_height) as usize;
    let [left, top, right, bottom] =
        scenario
            .crop
            .unwrap_or([0, 0, scenario.buffer_width - 1, scenario.buffer_height - 1]);
    let (left, top) = (left as usize, top as usize);
    let width = (right + 1) as usize - left;
    let height = (bottom + 1) as usize - top;
    let mut bytes = vec![0xEE_u8; stride * slice_height * 3 / 2];
    for y in 0..height {
        for x in 0..width {
            bytes[(top + y) * stride + left + x] = get_fake_sample(index, 0, x, y);
        }
    }
    let luma = stride * slice_height;
    for y in 0..height.div_ceil(2) {
        for x in 0..width.div_ceil(2) {
            let (u, v) = (
                get_fake_sample(index, 1, x, y),
                get_fake_sample(index, 2, x, y),
            );
            if scenario.color_format == 19 {
                let chroma_stride = stride / 2;
                let at = luma + (top / 2 + y) * chroma_stride + left / 2 + x;
                bytes[at] = u;
                bytes[at + chroma_stride * (slice_height / 2)] = v;
            } else {
                let at = luma + (top / 2 + y) * stride + (left / 2 + x) * 2;
                bytes[at] = u;
                bytes[at + 1] = v;
            }
        }
    }
    return bytes;
}

extern "C" fn fake_codec_configure(
    _codec: *mut c_void,
    format: *const c_void,
    _surface: *mut c_void,
    _crypto: *mut c_void,
    _flags: u32,
) -> c_int {
    // SAFETY: the decoder passes a format it created with fake_format_new.
    let format = unsafe { &*(format as *const FakeFormat) };
    with_device(|device| {
        for (key, value) in &format.ints {
            device.log.configured.insert(key.clone(), value.to_string());
        }
        for (key, value) in &format.strings {
            device.log.configured.insert(key.clone(), value.clone());
        }
    });
    return 0;
}

extern "C" fn fake_codec_create_decoder_by_type(mime_type: *const c_char) -> *mut c_void {
    let mime_type = read_c_string(mime_type);
    let supported = with_device(|device| device.scenario.mime_types.contains(&&*mime_type));
    return if supported {
        std::ptr::NonNull::<u8>::dangling().as_ptr().cast()
    } else {
        std::ptr::null_mut()
    };
}

extern "C" fn fake_codec_delete(_codec: *mut c_void) -> c_int {
    with_device(|device| device.log.deleted = true);
    return 0;
}

extern "C" fn fake_codec_dequeue_input_buffer(_codec: *mut c_void, _timeout_us: i64) -> isize {
    return with_device(|device| {
        if device.busy_remaining > 0 {
            device.busy_remaining -= 1;
            return -1;
        }
        device.busy_remaining = device.scenario.busy_inputs;
        return 0;
    });
}

extern "C" fn fake_codec_dequeue_output_buffer(
    _codec: *mut c_void,
    info: *mut MediaCodecBufferInfo,
    _timeout_us: i64,
) -> isize {
    return with_device(|device| {
        if device.outputs.is_empty() {
            return -1;
        }
        if !device.announced {
            device.announced = true;
            return -2;
        }
        let (bytes, time, flags) = device.outputs.pop_front().unwrap();
        let index = device.next_index;
        device.next_index += 1;
        // SAFETY: the decoder passes a valid buffer-info out parameter.
        unsafe {
            *info = MediaCodecBufferInfo {
                offset: 0,
                size: bytes.len() as i32,
                presentation_time_us: time as i64,
                flags,
            };
        }
        device.lent.insert(index, bytes);
        return index as isize;
    });
}

extern "C" fn fake_codec_get_input_buffer(
    _codec: *mut c_void,
    _index: usize,
    out_size: *mut usize,
) -> *mut u8 {
    return with_device(|device| {
        // SAFETY: the decoder passes a valid size out parameter.
        unsafe { *out_size = device.input.len() };
        return device.input.as_mut_ptr();
    });
}

extern "C" fn fake_codec_get_output_buffer(
    _codec: *mut c_void,
    index: usize,
    out_size: *mut usize,
) -> *mut u8 {
    return with_device(|device| {
        let bytes = device.lent.get_mut(&index).unwrap();
        // SAFETY: the decoder passes a valid size out parameter.
        unsafe { *out_size = bytes.len() };
        return bytes.as_mut_ptr();
    });
}

extern "C" fn fake_codec_get_output_format(_codec: *mut c_void) -> *mut c_void {
    let mut format = FakeFormat::default();
    with_device(|device| {
        let scenario = &device.scenario;
        format.ints.insert("width".into(), scenario.buffer_width);
        format.ints.insert("height".into(), scenario.buffer_height);
        format
            .ints
            .insert("color-format".into(), scenario.color_format);
        for (key, value) in [
            ("stride", scenario.stride),
            ("slice-height", scenario.slice_height),
            ("color-standard", scenario.color_standard),
            ("color-range", scenario.color_range),
        ] {
            if let Some(value) = value {
                format.ints.insert(key.into(), value);
            }
        }
        if let Some(crop) = scenario.crop {
            for (key, value) in ["crop-left", "crop-top", "crop-right", "crop-bottom"]
                .iter()
                .zip(crop)
            {
                format.ints.insert((*key).into(), value);
            }
        }
        device.log.live_formats += 1;
    });
    return Box::into_raw(Box::new(format)).cast();
}

extern "C" fn fake_codec_queue_input_buffer(
    _codec: *mut c_void,
    _index: usize,
    offset: c_long,
    size: usize,
    time: u64,
    flags: u32,
) -> c_int {
    with_device(|device| {
        let start = offset as usize;
        let bytes = device.input[start..start + size].to_vec();
        device.log.inputs.push((bytes, time, flags));
        if flags & 4 != 0 {
            device.outputs.push_back((Vec::new(), 0, 4));
        } else if flags & 2 == 0 && size > 0 {
            let picture = render_fake_buffer(&device.scenario, device.pictures);
            device.pictures += 1;
            device.outputs.push_back((picture, time, 0));
        }
    });
    return 0;
}

extern "C" fn fake_codec_release_output_buffer(
    _codec: *mut c_void,
    index: usize,
    _render: bool,
) -> c_int {
    with_device(|device| {
        device.lent.remove(&index).unwrap();
        device.log.released += 1;
    });
    return 0;
}

extern "C" fn fake_codec_start(_codec: *mut c_void) -> c_int {
    return 0;
}

extern "C" fn fake_codec_stop(_codec: *mut c_void) -> c_int {
    with_device(|device| device.log.stopped = true);
    return 0;
}

extern "C" fn fake_format_delete(format: *mut c_void) -> c_int {
    // SAFETY: every format handed to the decoder came from Box::into_raw.
    drop(unsafe { Box::from_raw(format as *mut FakeFormat) });
    with_device(|device| device.log.live_formats -= 1);
    return 0;
}

extern "C" fn fake_format_get_int32(
    format: *mut c_void,
    key: *const c_char,
    out: *mut i32,
) -> bool {
    // SAFETY: the decoder passes a live fake format and a valid out parameter.
    let format = unsafe { &*(format as *const FakeFormat) };
    let Some(value) = format.ints.get(&read_c_string(key)) else {
        return false;
    };
    // SAFETY: as above.
    unsafe { *out = *value };
    return true;
}

extern "C" fn fake_format_new() -> *mut c_void {
    with_device(|device| device.log.live_formats += 1);
    return Box::into_raw(Box::new(FakeFormat::default())).cast();
}

extern "C" fn fake_format_set_int32(format: *mut c_void, key: *const c_char, value: i32) {
    // SAFETY: the decoder passes a live fake format.
    let format = unsafe { &mut *(format as *mut FakeFormat) };
    format.ints.insert(read_c_string(key), value);
}

extern "C" fn fake_format_set_string(
    format: *mut c_void,
    key: *const c_char,
    value: *const c_char,
) {
    // SAFETY: the decoder passes a live fake format.
    let format = unsafe { &mut *(format as *mut FakeFormat) };
    format
        .strings
        .insert(read_c_string(key), read_c_string(value));
}

thread_local! {
    static FAKE: RefCell<Option<FakeDevice>> = const { RefCell::new(None) };
}
