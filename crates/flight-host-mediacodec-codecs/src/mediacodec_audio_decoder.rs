//! flight-compiler: rust-only

use std::ffi::{CStr, c_void};
use std::sync::{Arc, RwLock};

use flight_audio::AudioBuffer;
use flight_entity::Ref;

use crate::mediacodec_api::{
    MEDIA_STATUS_OK, MEDIACODEC_BUFFER_FLAG_END_OF_STREAM, MEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED,
    MEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED, MEDIACODEC_INFO_TRY_AGAIN_LATER, MediaCodecAudioApi,
    MediaCodecBufferInfo,
};
use crate::mediacodec_audio_host::{
    MAX_AUDIO_BUFFER_CHANNELS, MediaCodecAudioDecodeFailure, MediaCodecAudioWatch,
    check_mediacodec_audio_watch,
};
use crate::types::{
    MediaCodecAudioDecodeExplanationReason as Reason, MediaCodecAudioFormat,
    MediaCodecAudioHostOptions,
};

// The in-memory input the data-source callbacks serve.
struct MediaCodecAudioSource<'a> {
    bytes: &'a [u8],
}

// Every NDK object one decode holds; all are released when this drops, the codec first.
struct MediaCodecAudioSession {
    api: MediaCodecAudioApi,
    codec: *mut c_void,
    data_source: *mut c_void,
    extractor: *mut c_void,
    started: bool,
    track_format: *mut c_void,
}

// The PCM layout the codec announced: channels, rate, and 2 (16-bit) or 4 (float) encoding.
#[derive(Clone, Copy)]
struct MediaCodecPcmLayout {
    channels: usize,
    encoding: i32,
    sample_rate: i32,
}

// Appends the whole frames of one output buffer to the planar channels and returns how many were
// added. A trailing partial frame is ignored.
fn append_mediacodec_pcm(
    channels: &mut [Vec<f32>],
    layout: &MediaCodecPcmLayout,
    data: &[u8],
) -> usize {
    let sample_bytes = if layout.encoding == MEDIACODEC_PCM_ENCODING_FLOAT {
        4
    } else {
        2
    };
    let frame_bytes = sample_bytes * layout.channels;
    for frame in data.chunks_exact(frame_bytes) {
        for (channel, sample) in channels.iter_mut().zip(frame.chunks_exact(sample_bytes)) {
            channel.push(if sample_bytes == 4 {
                f32::from_le_bytes([sample[0], sample[1], sample[2], sample[3]])
            } else {
                f32::from(i16::from_le_bytes([sample[0], sample[1]])) / 32_768.0
            });
        }
    }
    return data.len() / frame_bytes;
}

// Checks a channel count and rate against the AudioBuffer ranges and the host's limits.
fn check_mediacodec_pcm_layout(
    layout: &MediaCodecPcmLayout,
    options: &MediaCodecAudioHostOptions,
) -> Result<(), MediaCodecAudioDecodeFailure> {
    if layout.channels == 0 || layout.channels > MAX_AUDIO_BUFFER_CHANNELS {
        return Err(MediaCodecAudioDecodeFailure {
            message: "the stream declares zero channels or more than an AudioBuffer can hold",
            reason: Reason::UnsupportedChannelCount,
        });
    }
    if layout.channels > options.max_channels {
        return Err(MediaCodecAudioDecodeFailure {
            message: "the stream has more channels than max_channels",
            reason: Reason::ResourceLimitExceeded,
        });
    }
    if !(MIN_AUDIO_BUFFER_SAMPLE_RATE..=MAX_AUDIO_BUFFER_SAMPLE_RATE).contains(&layout.sample_rate)
    {
        return Err(MediaCodecAudioDecodeFailure {
            message: "the stream's sample rate is outside 3,000 to 768,000 Hz",
            reason: Reason::UnsupportedSampleRate,
        });
    }
    return Ok(());
}

fn close_mediacodec_audio_session(session: &mut MediaCodecAudioSession) {
    let api = session.api;
    // SAFETY: each object was created by this decode and is released exactly once, then nulled.
    unsafe {
        if !session.codec.is_null() {
            if session.started {
                (api.codec.codec_stop)(session.codec);
            }
            (api.codec.codec_delete)(session.codec);
        }
        if !session.track_format.is_null() {
            (api.codec.format_delete)(session.track_format);
        }
        if !session.extractor.is_null() {
            (api.extractor_delete)(session.extractor);
        }
        if !session.data_source.is_null() {
            (api.data_source_delete)(session.data_source);
        }
    }
    session.codec = std::ptr::null_mut();
    session.track_format = std::ptr::null_mut();
    session.extractor = std::ptr::null_mut();
    session.data_source = std::ptr::null_mut();
}

// `AMediaDataSourceClose`: the input is borrowed, so there is nothing to release.
unsafe extern "C" fn close_mediacodec_audio_source(_userdata: *mut c_void) {}

/// Decodes the first audio track of an in-memory ADTS or MP4 file to planar f32. The NDK extractor
/// reads the bytes through a custom data source (no file is written) and identifies the container
/// itself, so `format` only routed the MIME type here; a MediaCodec AAC decoder asked for float
/// output turns each sample into PCM. Limits and the watch are checked before storage grows.
pub(crate) fn decode_mediacodec_audio(
    api: &MediaCodecAudioApi,
    options: &MediaCodecAudioHostOptions,
    bytes: &[u8],
    _format: MediaCodecAudioFormat,
    watch: &MediaCodecAudioWatch<'_>,
) -> Result<Ref<AudioBuffer>, MediaCodecAudioDecodeFailure> {
    let fail = |reason, message| {
        return Err(MediaCodecAudioDecodeFailure { message, reason });
    };
    let mut source = MediaCodecAudioSource { bytes };
    let mut session = MediaCodecAudioSession {
        api: *api,
        codec: std::ptr::null_mut(),
        data_source: std::ptr::null_mut(),
        extractor: std::ptr::null_mut(),
        started: false,
        track_format: std::ptr::null_mut(),
    };
    // SAFETY: `source` outlives the data source, which `session` releases before this returns.
    let status = unsafe {
        session.data_source = (api.data_source_new)();
        session.extractor = (api.extractor_new)();
        if session.data_source.is_null() || session.extractor.is_null() {
            return fail(
                Reason::DecodeFailed,
                "MediaCodec could not allocate an extractor",
            );
        }
        (api.data_source_set_userdata)(
            session.data_source,
            (&mut source as *mut MediaCodecAudioSource).cast(),
        );
        (api.data_source_set_read_at)(session.data_source, read_mediacodec_audio_source);
        (api.data_source_set_get_size)(session.data_source, get_mediacodec_audio_source_size);
        (api.data_source_set_close)(session.data_source, close_mediacodec_audio_source);
        (api.extractor_set_data_source_custom)(session.extractor, session.data_source)
    };
    if status != MEDIA_STATUS_OK {
        return fail(
            Reason::MalformedInput,
            "MediaCodec could not read the input as the requested container",
        );
    }
    let Some((track, mime_type)) = find_mediacodec_audio_track(&mut session) else {
        return fail(Reason::NoAudioStream, "the container holds no audio track");
    };
    if mime_type != MEDIACODEC_AAC_MIME_TYPE.to_bytes() {
        return fail(
            Reason::NoAudioStream,
            "the container holds no AAC audio track",
        );
    }
    let read = |key: &CStr| read_mediacodec_int(api, session.track_format, key);
    let mut layout = MediaCodecPcmLayout {
        channels: read(c"channel-count").unwrap_or(0).max(0) as usize,
        encoding: MEDIACODEC_PCM_ENCODING_16_BIT,
        sample_rate: read(c"sample-rate").unwrap_or(0),
    };
    check_mediacodec_pcm_layout(&layout, options)?;
    // SAFETY: the extractor and track format are live; the codec is owned by the session.
    let status = unsafe {
        (api.extractor_select_track)(session.extractor, track);
        session.codec = (api.codec.codec_create_decoder_by_type)(MEDIACODEC_AAC_MIME_TYPE.as_ptr());
        if session.codec.is_null() {
            return fail(
                Reason::DecoderMissing,
                "the device has no MediaCodec AAC decoder",
            );
        }
        (api.codec.format_set_int32)(
            session.track_format,
            c"pcm-encoding".as_ptr(),
            MEDIACODEC_PCM_ENCODING_FLOAT,
        );
        let status = (api.codec.codec_configure)(
            session.codec,
            session.track_format,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        );
        if status == MEDIA_STATUS_OK {
            (api.codec.codec_start)(session.codec)
        } else {
            status
        }
    };
    if status != MEDIA_STATUS_OK {
        return fail(
            Reason::DecodeFailed,
            "MediaCodec would not start the AAC decoder",
        );
    }
    session.started = true;

    let mut channels: Vec<Vec<f32>> = vec![Vec::new(); layout.channels];
    let mut decoded_samples = 0usize;
    let mut input_done = false;
    let mut waited_us = 0;
    loop {
        check_mediacodec_audio_watch(watch)?;
        if !input_done {
            input_done = queue_mediacodec_audio_input(&session)?;
        }
        let mut info = MediaCodecBufferInfo::default();
        let timeout = if input_done {
            MEDIACODEC_AUDIO_POLL_TIMEOUT_US
        } else {
            0
        };
        // SAFETY: the codec is started and `info` is a valid out parameter.
        let index =
            unsafe { (api.codec.codec_dequeue_output_buffer)(session.codec, &mut info, timeout) };
        if index == MEDIACODEC_INFO_TRY_AGAIN_LATER {
            if input_done {
                waited_us += MEDIACODEC_AUDIO_POLL_TIMEOUT_US;
                if waited_us >= MEDIACODEC_AUDIO_STALL_TIMEOUT_US {
                    return fail(Reason::DecodeFailed, "MediaCodec stopped producing audio");
                }
            }
            continue;
        }
        waited_us = 0;
        if index == MEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED {
            let announced = read_mediacodec_output_layout(api, session.codec, &layout);
            check_mediacodec_pcm_layout(&announced, options)?;
            if announced.channels != layout.channels && !channels[0].is_empty() {
                return fail(
                    Reason::DecodeFailed,
                    "MediaCodec changed the channel count mid-stream",
                );
            }
            if announced.encoding != MEDIACODEC_PCM_ENCODING_FLOAT
                && announced.encoding != MEDIACODEC_PCM_ENCODING_16_BIT
            {
                return fail(
                    Reason::DecodeFailed,
                    "MediaCodec chose an unsupported PCM encoding",
                );
            }
            layout = announced;
            channels.resize(layout.channels, Vec::new());
            continue;
        }
        if index == MEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED {
            continue;
        }
        let Ok(index) = usize::try_from(index) else {
            return fail(
                Reason::DecodeFailed,
                "MediaCodec failed while decoding a sample",
            );
        };
        let appended = read_mediacodec_audio_output(&session, index, &info, &layout, &mut channels);
        // SAFETY: the buffer index was dequeued above and is returned exactly once.
        unsafe { (api.codec.codec_release_output_buffer)(session.codec, index, false) };
        decoded_samples = decoded_samples.saturating_add(appended? * layout.channels);
        if decoded_samples > options.max_decoded_samples {
            return fail(
                Reason::ResourceLimitExceeded,
                "the stream decodes to more samples than max_decoded_samples",
            );
        }
        if info.flags & MEDIACODEC_BUFFER_FLAG_END_OF_STREAM != 0 {
            break;
        }
    }
    if channels[0].is_empty() {
        return fail(Reason::NoAudioFrames, "the stream decodes to zero frames");
    }
    let length = channels[0].len();
    let channels: Vec<Ref<Box<[f32]>>> = channels
        .into_iter()
        .map(|samples| return Arc::new(RwLock::new(samples.into_boxed_slice())))
        .collect();
    return Ok(Arc::new(RwLock::new(AudioBuffer {
        sample_rate: layout.sample_rate as f32,
        length,
        channels: channels.into_boxed_slice(),
    })));
}

// Finds the first audio track, keeps its format in the session, and returns its index and MIME
// type. Every other track format is released as it is read.
fn find_mediacodec_audio_track(session: &mut MediaCodecAudioSession) -> Option<(usize, Vec<u8>)> {
    let api = session.api;
    // SAFETY: the extractor has its data source; each returned format is owned and either kept
    // in the session or deleted here.
    unsafe {
        for track in 0..(api.extractor_get_track_count)(session.extractor) {
            let format = (api.extractor_get_track_format)(session.extractor, track);
            if format.is_null() {
                continue;
            }
            let mut mime_type = std::ptr::null();
            let mime_type = ((api.format_get_string)(format, c"mime".as_ptr(), &mut mime_type)
                && !mime_type.is_null())
            .then(|| CStr::from_ptr(mime_type).to_bytes().to_vec());
            if let Some(mime_type) = mime_type
                && mime_type.starts_with(b"audio/")
            {
                session.track_format = format;
                return Some((track, mime_type));
            }
            (api.codec.format_delete)(format);
        }
    }
    return None;
}

// `AMediaDataSourceGetSize` over the in-memory input.
//
// SAFETY: the NDK passes back the userdata the decoder registered.
unsafe extern "C" fn get_mediacodec_audio_source_size(userdata: *mut c_void) -> isize {
    // SAFETY: see the function's contract.
    let source = unsafe { &*(userdata as *const MediaCodecAudioSource) };
    return source.bytes.len() as isize;
}

/// Whether the device has a MediaCodec AAC decoder: one is created and deleted at once.
pub(crate) fn has_mediacodec_aac_decoder(api: &MediaCodecAudioApi) -> bool {
    // SAFETY: a created codec is deleted before returning.
    unsafe {
        let codec = (api.codec.codec_create_decoder_by_type)(MEDIACODEC_AAC_MIME_TYPE.as_ptr());
        if codec.is_null() {
            return false;
        }
        (api.codec.codec_delete)(codec);
    }
    return true;
}

// Hands the extractor's next sample to the codec, or the end of the stream once the extractor has
// none. `true` once the end has been queued. A busy codec is simply tried again next turn.
fn queue_mediacodec_audio_input(
    session: &MediaCodecAudioSession,
) -> Result<bool, MediaCodecAudioDecodeFailure> {
    let api = session.api;
    // SAFETY: the codec is started; the input buffer is written only within its capacity.
    unsafe {
        let index =
            (api.codec.codec_dequeue_input_buffer)(session.codec, MEDIACODEC_AUDIO_POLL_TIMEOUT_US);
        let Ok(index) = usize::try_from(index) else {
            if index == MEDIACODEC_INFO_TRY_AGAIN_LATER {
                return Ok(false);
            }
            return Err(MediaCodecAudioDecodeFailure {
                message: "MediaCodec failed while accepting input",
                reason: Reason::DecodeFailed,
            });
        };
        let mut capacity = 0;
        let buffer = (api.codec.codec_get_input_buffer)(session.codec, index, &mut capacity);
        let size = if buffer.is_null() {
            -1
        } else {
            (api.extractor_read_sample_data)(session.extractor, buffer, capacity)
        };
        if size < 0 {
            (api.codec.codec_queue_input_buffer)(
                session.codec,
                index,
                0,
                0,
                0,
                MEDIACODEC_BUFFER_FLAG_END_OF_STREAM,
            );
            return Ok(true);
        }
        let time = (api.extractor_get_sample_time)(session.extractor).max(0);
        (api.codec.codec_queue_input_buffer)(
            session.codec,
            index,
            0,
            size as usize,
            time as u64,
            0,
        );
        (api.extractor_advance)(session.extractor);
    }
    return Ok(false);
}

// Converts one dequeued output buffer into the planar channels and returns the frames added.
fn read_mediacodec_audio_output(
    session: &MediaCodecAudioSession,
    index: usize,
    info: &MediaCodecBufferInfo,
    layout: &MediaCodecPcmLayout,
    channels: &mut [Vec<f32>],
) -> Result<usize, MediaCodecAudioDecodeFailure> {
    if info.size <= 0 {
        return Ok(0);
    }
    let mut capacity = 0;
    // SAFETY: the index was dequeued by the caller; the buffer stays readable until released.
    let buffer =
        unsafe { (session.api.codec.codec_get_output_buffer)(session.codec, index, &mut capacity) };
    let offset = info.offset.max(0) as usize;
    let size = info.size as usize;
    if buffer.is_null() || offset.checked_add(size).is_none_or(|end| end > capacity) {
        return Err(MediaCodecAudioDecodeFailure {
            message: "MediaCodec returned an output buffer outside its storage",
            reason: Reason::DecodeFailed,
        });
    }
    // SAFETY: `offset + size` lies inside the `capacity` bytes the codec lent, checked above.
    let data = unsafe { std::slice::from_raw_parts(buffer.add(offset), size) };
    return Ok(append_mediacodec_pcm(channels, layout, data));
}

// `AMediaDataSourceReadAt` over the in-memory input: copies what lies at `offset`, or -1 at the
// end of the input.
//
// SAFETY: the NDK passes back the registered userdata and a buffer of `size` bytes.
unsafe extern "C" fn read_mediacodec_audio_source(
    userdata: *mut c_void,
    offset: i64,
    buffer: *mut c_void,
    size: usize,
) -> isize {
    // SAFETY: see the function's contract.
    let source = unsafe { &*(userdata as *const MediaCodecAudioSource) };
    let Ok(start) = usize::try_from(offset) else {
        return -1;
    };
    if start >= source.bytes.len() {
        return if size == 0 { 0 } else { -1 };
    }
    let end = start.saturating_add(size).min(source.bytes.len());
    // SAFETY: the buffer holds `size` bytes and `end - start` is at most `size`.
    unsafe {
        std::ptr::copy_nonoverlapping(
            source.bytes[start..end].as_ptr(),
            buffer.cast(),
            end - start,
        )
    };
    return (end - start) as isize;
}

fn read_mediacodec_int(api: &MediaCodecAudioApi, format: *mut c_void, key: &CStr) -> Option<i32> {
    let mut value = 0;
    // SAFETY: the format is live and the key a C string.
    return unsafe { (api.codec.format_get_int32)(format, key.as_ptr(), &mut value) }
        .then_some(value);
}

// Reads the announced output format, keeping the previous value for any key it omits.
fn read_mediacodec_output_layout(
    api: &MediaCodecAudioApi,
    codec: *mut c_void,
    previous: &MediaCodecPcmLayout,
) -> MediaCodecPcmLayout {
    // SAFETY: the codec is started; the returned format is owned and deleted here.
    let format = unsafe { (api.codec.codec_get_output_format)(codec) };
    if format.is_null() {
        return *previous;
    }
    let layout = MediaCodecPcmLayout {
        channels: read_mediacodec_int(api, format, c"channel-count")
            .map_or(previous.channels, |value| value.max(0) as usize),
        encoding: read_mediacodec_int(api, format, c"pcm-encoding")
            .unwrap_or(MEDIACODEC_PCM_ENCODING_16_BIT),
        sample_rate: read_mediacodec_int(api, format, c"sample-rate")
            .unwrap_or(previous.sample_rate),
    };
    // SAFETY: the format was returned owned above.
    unsafe { (api.codec.format_delete)(format) };
    return layout;
}

impl Drop for MediaCodecAudioSession {
    fn drop(&mut self) {
        return close_mediacodec_audio_session(self);
    }
}

const MAX_AUDIO_BUFFER_SAMPLE_RATE: i32 = 768_000;
// The MIME type MediaCodec and the extractor use for AAC.
const MEDIACODEC_AAC_MIME_TYPE: &CStr = c"audio/mp4a-latm";
// How long one dequeue waits, and how long a finished input waits for output before the codec is
// treated as stalled.
const MEDIACODEC_AUDIO_POLL_TIMEOUT_US: i64 = 10_000;
const MEDIACODEC_AUDIO_STALL_TIMEOUT_US: i64 = 10_000_000;
// The AudioFormat encodings MediaFormat's pcm-encoding reports: 16-bit integer and 32-bit float.
const MEDIACODEC_PCM_ENCODING_16_BIT: i32 = 2;
const MEDIACODEC_PCM_ENCODING_FLOAT: i32 = 4;
const MIN_AUDIO_BUFFER_SAMPLE_RATE: i32 = 3_000;
