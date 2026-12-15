//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) native decoder binding: the plain-data failure names which VideoToolbox step refused

use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use flight_video_codec::{
    AnnexBConfig, AnnexBLengthPrefixedConfig, EncodedVideoPacket, VideoChromaSubsampling,
    VideoCodecRegistry, VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture,
    VideoStreamCodecRegistration, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits,
    VideoTrackInfo, create_video_stream_failure, parse_annexb_config,
    register_video_packet_decoder,
};

use crate::videotoolbox_api::{
    VIDEOTOOLBOX_TIME_FLAG_VALID, VideoToolboxApi, VideoToolboxOutputCallbackRecord,
    VideoToolboxSampleTimingInfo, VideoToolboxTime,
};

struct VideoToolboxPacketDecoder {
    api: VideoToolboxApi,
    finished: bool,
    format: *mut c_void,
    output: Arc<Mutex<VideoToolboxOutput>>,
    session: *mut c_void,
}

// What the output callback fills: pictures in presentation order, the first failure it met, and
// each queued packet's duration by timestamp.
struct VideoToolboxOutput {
    api: VideoToolboxApi,
    durations: HashMap<i64, Option<u64>>,
    failure: Option<VideoStreamFailure>,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
}

fn create_videotoolbox_packet_decoder(
    api: &VideoToolboxApi,
    track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Result<VideoToolboxPacketDecoder, VideoStreamFailure> {
    let AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
        length_size,
        parameter_sets,
    }) = parse_annexb_config(&track.codec, &track.codec_private)?
    else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "VideoToolbox decodes tracks that carry an avcC or hvcC configuration",
        ));
    };
    let sets = split_parameter_sets(&parameter_sets);
    let pointers: Vec<*const u8> = sets.iter().map(|set| set.as_ptr()).collect();
    let sizes: Vec<usize> = sets.iter().map(|set| set.len()).collect();
    let mut format = std::ptr::null_mut();
    // SAFETY: the pointer and size arrays describe `sets`, which outlive the call; the returned
    // format is owned by the decoder.
    let status = unsafe {
        if track.codec == "hvc1" {
            (api.format_description_create_from_hevc_parameter_sets)(
                std::ptr::null(),
                sets.len(),
                pointers.as_ptr(),
                sizes.as_ptr(),
                length_size as i32,
                std::ptr::null(),
                &mut format,
            )
        } else {
            (api.format_description_create_from_h264_parameter_sets)(
                std::ptr::null(),
                sets.len(),
                pointers.as_ptr(),
                sizes.as_ptr(),
                length_size as i32,
                &mut format,
            )
        }
    };
    if status != 0 || format.is_null() {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::MalformedInput,
            "VideoToolbox refused the track's parameter sets",
        ));
    }
    let output = Arc::new(Mutex::new(VideoToolboxOutput {
        api: *api,
        durations: HashMap::new(),
        failure: None,
        limits: limits.clone(),
        pending: VecDeque::new(),
    }));
    let mut decoder = VideoToolboxPacketDecoder {
        api: *api,
        finished: false,
        format,
        output,
        session: std::ptr::null_mut(),
    };
    let record = VideoToolboxOutputCallbackRecord {
        callback: receive_videotoolbox_output,
        refcon: Arc::as_ptr(&decoder.output) as *mut c_void,
    };
    let pixel_format = VIDEOTOOLBOX_PIXEL_FORMAT_420_VIDEO_RANGE as i32;
    // SAFETY: the number and dictionary are created, used for the session and released; the
    // callback's refcon points at the output the decoder keeps alive until the session is gone.
    let status = unsafe {
        let number = (api.number_create)(
            std::ptr::null(),
            VIDEOTOOLBOX_NUMBER_SINT32,
            (&pixel_format as *const i32).cast(),
        );
        let keys = [api.pixel_buffer_pixel_format_type_key.0];
        let values = [number];
        let attributes = (api.dictionary_create)(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            api.dictionary_key_callbacks.0,
            api.dictionary_value_callbacks.0,
        );
        let status = (api.session_create)(
            std::ptr::null(),
            format,
            std::ptr::null(),
            attributes,
            &record,
            &mut decoder.session,
        );
        for object in [attributes, number] {
            if !object.is_null() {
                (api.release)(object);
            }
        }
        status
    };
    if status != 0 || decoder.session.is_null() {
        decoder.session = std::ptr::null_mut();
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "VideoToolbox could not create a decoder for the track",
        ));
    }
    return Ok(decoder);
}

/// Loads VideoToolbox and returns a registration that adds its `avc1` and `hvc1` decoders
/// (`register_videotoolbox_video_packet_decoders`) to a playback owner's stream registry, such as
/// `create_gl_video_host_with_stream_codecs` takes. `None` off macOS and iOS; `explain_videotoolbox_api` says
/// why.
pub fn create_videotoolbox_video_stream_codec_registration() -> Option<VideoStreamCodecRegistration>
{
    let api = crate::videotoolbox_api::load_videotoolbox_api()?;
    return Some(Arc::new(move |registry| {
        register_videotoolbox_video_packet_decoders(&api, registry);
    }));
}

fn close_videotoolbox_packet_decoder(decoder: &mut VideoToolboxPacketDecoder) {
    let api = decoder.api;
    // SAFETY: the session and format were created by this decoder and are released exactly once;
    // waiting first means no callback runs after the output is dropped.
    unsafe {
        if !decoder.session.is_null() {
            (api.session_wait_for_asynchronous_frames)(decoder.session);
            (api.session_invalidate)(decoder.session);
            (api.release)(decoder.session);
        }
        if !decoder.format.is_null() {
            (api.release)(decoder.format);
        }
    }
    decoder.session = std::ptr::null_mut();
    decoder.format = std::ptr::null_mut();
}

// Copies one locked pixel buffer into I420 planes. Bi-planar buffers carry interleaved Cb, Cr
// pairs in plane 1; planar buffers carry Cb and Cr in planes 1 and 2.
fn copy_videotoolbox_picture(
    output: &VideoToolboxOutput,
    image: *mut c_void,
    timestamp_us: i64,
) -> Result<VideoPicture, VideoStreamFailure> {
    let api = &output.api;
    // SAFETY: the image is a live pixel buffer lent to the callback; it is locked read-only here
    // and unlocked before returning.
    unsafe {
        let pixel_format = (api.pixel_buffer_get_pixel_format_type)(image);
        let planar = pixel_format == VIDEOTOOLBOX_PIXEL_FORMAT_420_PLANAR;
        if !planar
            && pixel_format != VIDEOTOOLBOX_PIXEL_FORMAT_420_VIDEO_RANGE
            && pixel_format != VIDEOTOOLBOX_PIXEL_FORMAT_420_FULL_RANGE
        {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::UnsupportedPixelFormat,
                "VideoToolbox returned a pixel format other than 8-bit 4:2:0",
            ));
        }
        let width = (api.pixel_buffer_get_width)(image);
        let height = (api.pixel_buffer_get_height)(image);
        if width == 0
            || height == 0
            || width > output.limits.max_width
            || height > output.limits.max_height
        {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::ResourceLimitExceeded,
                "the picture is larger than the stream's dimension limits",
            ));
        }
        if (api.pixel_buffer_lock_base_address)(image, VIDEOTOOLBOX_LOCK_READ_ONLY) != 0 {
            return Err(failed("VideoToolbox would not lend a decoded picture"));
        }
        let picture = read_locked_videotoolbox_planes(api, image, planar, width, height);
        (api.pixel_buffer_unlock_base_address)(image, VIDEOTOOLBOX_LOCK_READ_ONLY);
        let (y, u, v) = picture?;
        let color_range = if pixel_format == VIDEOTOOLBOX_PIXEL_FORMAT_420_FULL_RANGE {
            VideoColorRange::Full
        } else {
            VideoColorRange::Limited
        };
        let matrix =
            (api.buffer_get_attachment)(image, api.ycbcr_matrix_key.0, std::ptr::null_mut());
        let color_matrix =
            if !matrix.is_null() && (api.equal)(matrix, api.ycbcr_matrix_itu_r_709.0) != 0 {
                VideoColorMatrix::Bt709
            } else {
                VideoColorMatrix::Bt601
            };
        return Ok(VideoPicture {
            chroma: VideoChromaSubsampling::Yuv420,
            color_matrix,
            color_range,
            duration_us: output.durations.get(&timestamp_us).copied().flatten(),
            height,
            timestamp_us,
            u,
            v,
            width,
            y,
        });
    }
}

fn failed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::DecoderFailed, message);
}

fn finish_videotoolbox_video_packets(
    decoder: &mut VideoToolboxPacketDecoder,
) -> Result<(), VideoStreamFailure> {
    if !decoder.finished {
        decoder.finished = true;
        // SAFETY: the session is live; both calls return once every delayed picture is delivered.
        unsafe {
            (decoder.api.session_finish_delayed_frames)(decoder.session);
            (decoder.api.session_wait_for_asynchronous_frames)(decoder.session);
        }
    }
    return take_videotoolbox_failure(decoder);
}

// Copies the planes of a locked buffer. Rows are read at their own stride, so row padding never
// reaches the picture.
//
// SAFETY: the caller holds the buffer's base-address lock.
unsafe fn read_locked_videotoolbox_planes(
    api: &VideoToolboxApi,
    image: *mut c_void,
    planar: bool,
    width: usize,
    height: usize,
) -> Result<(Box<[u8]>, Box<[u8]>, Box<[u8]>), VideoStreamFailure> {
    let (chroma_width, chroma_height) = (width.div_ceil(2), height.div_ceil(2));
    // SAFETY: each plane address and stride come from the locked buffer, which holds at least
    // `rows` rows of `stride` bytes per plane.
    let read_plane = |plane: usize, columns: usize, rows: usize| unsafe {
        let base = (api.pixel_buffer_get_base_address_of_plane)(image, plane);
        let stride = (api.pixel_buffer_get_bytes_per_row_of_plane)(image, plane);
        if base.is_null() || stride < columns {
            return Err(failed(
                "VideoToolbox lent a picture plane smaller than the picture",
            ));
        }
        let mut bytes = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            bytes.extend_from_slice(std::slice::from_raw_parts(base.add(row * stride), columns));
        }
        return Ok(bytes);
    };
    let y = read_plane(0, width, height)?;
    let (u, v) = if planar {
        (
            read_plane(1, chroma_width, chroma_height)?,
            read_plane(2, chroma_width, chroma_height)?,
        )
    } else {
        let pairs = read_plane(1, chroma_width * 2, chroma_height)?;
        let mut u = Vec::with_capacity(chroma_width * chroma_height);
        let mut v = Vec::with_capacity(chroma_width * chroma_height);
        for [cb, cr] in pairs.as_chunks::<2>().0 {
            u.push(*cb);
            v.push(*cr);
        }
        (u, v)
    };
    return Ok((
        y.into_boxed_slice(),
        u.into_boxed_slice(),
        v.into_boxed_slice(),
    ));
}

// The session's output callback. A dropped picture (no image, no error) is skipped; an error or
// an unreadable picture is kept as the stream's failure and stops further pictures.
//
// SAFETY: VideoToolbox calls this with the refcon the decoder registered, which points at the
// output mutex the decoder keeps alive until the session is invalidated.
unsafe extern "C" fn receive_videotoolbox_output(
    refcon: *mut c_void,
    _source_frame_refcon: *mut c_void,
    status: i32,
    _info_flags: u32,
    image: *mut c_void,
    presentation_time: VideoToolboxTime,
    _presentation_duration: VideoToolboxTime,
) {
    // SAFETY: see the function's contract above.
    let output = unsafe { &*(refcon as *const Mutex<VideoToolboxOutput>) };
    let mut output = output.lock().unwrap();
    if output.failure.is_some() {
        return;
    }
    if status != 0 {
        output.failure = Some(failed("VideoToolbox failed to decode a picture"));
        return;
    }
    if image.is_null() {
        return;
    }
    let timestamp_us = presentation_time.value;
    match copy_videotoolbox_picture(&output, image, timestamp_us) {
        Ok(_) if output.pending.len() >= output.limits.max_pending_pictures => {
            output.failure = Some(create_video_stream_failure(
                VideoStreamFailureReason::ResourceLimitExceeded,
                "the decoder holds more pictures than the stream's pending limit",
            ));
        }
        Ok(picture) => {
            output.durations.remove(&timestamp_us);
            output.pending.push_back(picture);
        }
        Err(failure) => output.failure = Some(failure),
    }
}

fn receive_videotoolbox_video_picture(
    decoder: &mut VideoToolboxPacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    take_videotoolbox_failure(decoder)?;
    return Ok(decoder.output.lock().unwrap().pending.pop_front());
}

/// Registers decoders for `avc1` (H.264) and `hvc1` (H.265) that hand length-prefixed samples to a
/// VideoToolbox decompression session and read 8-bit I420 pictures back in presentation order. A
/// system without a decoder for the codec fails the stream as `UnsupportedCodec`.
pub fn register_videotoolbox_video_packet_decoders(
    api: &VideoToolboxApi,
    registry: &mut VideoCodecRegistry,
) {
    for codec in ["avc1", "hvc1"] {
        let api = *api;
        register_video_packet_decoder(
            registry,
            codec,
            Arc::new(move |track, limits| {
                return create_videotoolbox_packet_decoder(&api, track, limits)
                    .map(|decoder| Box::new(decoder) as Box<dyn VideoPacketDecoder>);
            }),
        );
    }
}

fn send_videotoolbox_video_packet(
    decoder: &mut VideoToolboxPacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    take_videotoolbox_failure(decoder)?;
    decoder
        .output
        .lock()
        .unwrap()
        .durations
        .insert(packet.timestamp_us, packet.duration_us);
    let api = decoder.api;
    let length = packet.data.len();
    let time = |value: i64, valid: bool| VideoToolboxTime {
        value,
        timescale: 1_000_000,
        flags: if valid {
            VIDEOTOOLBOX_TIME_FLAG_VALID
        } else {
            0
        },
        epoch: 0,
    };
    let timing = VideoToolboxSampleTimingInfo {
        duration: time(
            packet.duration_us.map_or(0, |duration| duration as i64),
            packet.duration_us.is_some(),
        ),
        presentation_time_stamp: time(packet.timestamp_us, true),
        decode_time_stamp: time(0, false),
    };
    // SAFETY: the block buffer is allocated for `length` bytes and filled from the packet; the
    // sample buffer references it; both are released after the session has taken what it needs.
    let status = unsafe {
        let mut block = std::ptr::null_mut();
        let status = (api.block_buffer_create_with_memory_block)(
            std::ptr::null(),
            std::ptr::null_mut(),
            length,
            std::ptr::null(),
            std::ptr::null(),
            0,
            length,
            VIDEOTOOLBOX_BLOCK_BUFFER_ASSURE_MEMORY_NOW,
            &mut block,
        );
        if status != 0 || block.is_null() {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::ResourceLimitExceeded,
                "CoreMedia could not allocate a packet buffer",
            ));
        }
        (api.block_buffer_replace_data_bytes)(packet.data.as_ptr().cast(), block, 0, length);
        let mut sample = std::ptr::null_mut();
        let status = (api.sample_buffer_create_ready)(
            std::ptr::null(),
            block,
            decoder.format,
            1,
            1,
            &timing,
            1,
            &length,
            &mut sample,
        );
        let status = if status != 0 || sample.is_null() {
            status.min(-1)
        } else {
            let mut info_flags = 0;
            let status = (api.session_decode_frame)(
                decoder.session,
                sample,
                VIDEOTOOLBOX_DECODE_ENABLE_TEMPORAL_PROCESSING,
                std::ptr::null_mut(),
                &mut info_flags,
            );
            (api.release)(sample);
            status
        };
        (api.release)(block);
        status
    };
    if status != 0 {
        return Err(failed("VideoToolbox refused a packet"));
    }
    return take_videotoolbox_failure(decoder);
}

// Splits the Annex B parameter sets the configuration reader produced back into single units.
// Emulation prevention keeps a 0 0 0 1 run out of every unit, so the start codes are unambiguous.
fn split_parameter_sets(bytes: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut index = 0;
    while index + 4 <= bytes.len() {
        if bytes[index..index + 4] == [0, 0, 0, 1] {
            starts.push(index + 4);
            index += 4;
        } else {
            index += 1;
        }
    }
    return starts
        .iter()
        .enumerate()
        .map(|(position, start)| {
            let end = starts
                .get(position + 1)
                .map_or(bytes.len(), |next| next - 4);
            return &bytes[*start..end];
        })
        .collect();
}

fn take_videotoolbox_failure(
    decoder: &mut VideoToolboxPacketDecoder,
) -> Result<(), VideoStreamFailure> {
    return match decoder.output.lock().unwrap().failure.clone() {
        Some(failure) => Err(failure),
        None => Ok(()),
    };
}

// SAFETY: the session and format are used only through `&mut self`; VideoToolbox sessions may be
// driven from any one thread at a time, and the callback reaches shared state through a mutex.
unsafe impl Send for VideoToolboxPacketDecoder {}

impl Drop for VideoToolboxPacketDecoder {
    fn drop(&mut self) {
        return close_videotoolbox_packet_decoder(self);
    }
}

impl VideoPacketDecoder for VideoToolboxPacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_videotoolbox_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_videotoolbox_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_videotoolbox_video_packet(self, packet);
    }
}

// kCMBlockBufferAssureMemoryNowFlag.
const VIDEOTOOLBOX_BLOCK_BUFFER_ASSURE_MEMORY_NOW: u32 = 1;
// kVTDecodeFrame_EnableTemporalProcessing: pictures are delivered in presentation order.
const VIDEOTOOLBOX_DECODE_ENABLE_TEMPORAL_PROCESSING: u32 = 1 << 3;
// kCVPixelBufferLock_ReadOnly.
const VIDEOTOOLBOX_LOCK_READ_ONLY: u64 = 1;
// kCFNumberSInt32Type.
const VIDEOTOOLBOX_NUMBER_SINT32: isize = 3;
// The 8-bit 4:2:0 pixel formats, as their four-character codes: '420v', '420f' and 'y420'.
const VIDEOTOOLBOX_PIXEL_FORMAT_420_FULL_RANGE: u32 = u32::from_be_bytes(*b"420f");
const VIDEOTOOLBOX_PIXEL_FORMAT_420_PLANAR: u32 = u32::from_be_bytes(*b"y420");
const VIDEOTOOLBOX_PIXEL_FORMAT_420_VIDEO_RANGE: u32 = u32::from_be_bytes(*b"420v");
