//! flight-compiler: rust-only

use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::Arc;

use flight_video_codec::{
    AnnexBConfig, AnnexBLengthPrefixedConfig, EncodedVideoPacket, VideoChromaSubsampling,
    VideoCodecRegistry, VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture,
    VideoStreamCodecRegistration, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits,
    VideoTrackInfo, append_annexb_packet, create_video_stream_failure, parse_annexb_config,
    register_video_packet_decoder,
};

use crate::gstreamer_api::{
    GST_FLOW_OK, GST_MAP_READ, GST_MESSAGE_ERROR, GST_STATE_CHANGE_FAILURE, GST_STATE_NULL,
    GST_STATE_PLAYING, GstreamerApi, GstreamerMapInfo,
};

struct GstreamerPacketDecoder {
    api: GstreamerApi,
    bus: *mut c_void,
    config: AnnexBConfig,
    finished: bool,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
    pipeline: *mut c_void,
    sent_parameter_sets: bool,
    sink: *mut c_void,
    source: *mut c_void,
    timestamps: Vec<(i64, Option<u64>)>,
}

fn create_gstreamer_packet_decoder(
    api: &GstreamerApi,
    caps: &str,
    track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Result<GstreamerPacketDecoder, VideoStreamFailure> {
    let config = parse_annexb_config(&track.codec, &track.codec_private)?;
    let failed =
        |message| create_video_stream_failure(VideoStreamFailureReason::DecoderFailed, message);
    let description = CString::new(format!(
        "appsrc name=src format=time caps=\"{caps}\" ! decodebin ! videoconvert \
         ! video/x-raw,format=I420 ! appsink name=sink sync=false max-buffers={} drop=false",
        limits.max_pending_pictures
    ))
    .map_err(|_| failed("the GStreamer pipeline description is invalid"))?;
    // SAFETY: the description is a valid C string; handles returned owned are kept by the decoder.
    let (pipeline, source, sink, bus) = unsafe {
        let pipeline = (api.parse_launch)(description.as_ptr(), std::ptr::null_mut());
        if pipeline.is_null() {
            return Err(failed(
                "the installed GStreamer lacks appsrc, decodebin, videoconvert or appsink",
            ));
        }
        let source = (api.bin_get_by_name)(pipeline, c"src".as_ptr() as *const c_char);
        let sink = (api.bin_get_by_name)(pipeline, c"sink".as_ptr() as *const c_char);
        let bus = (api.element_get_bus)(pipeline);
        (pipeline, source, sink, bus)
    };
    let mut decoder = GstreamerPacketDecoder {
        api: *api,
        bus,
        config,
        finished: false,
        limits: limits.clone(),
        pending: VecDeque::new(),
        pipeline,
        sent_parameter_sets: false,
        sink,
        source,
        timestamps: Vec::new(),
    };
    if source.is_null() || sink.is_null() || bus.is_null() {
        close_gstreamer_packet_decoder(&mut decoder);
        decoder.pipeline = std::ptr::null_mut();
        return Err(failed("the GStreamer pipeline has no app source or sink"));
    }
    // SAFETY: the pipeline is live.
    if unsafe { (api.element_set_state)(pipeline, GST_STATE_PLAYING) } == GST_STATE_CHANGE_FAILURE {
        return Err(failed("the GStreamer pipeline would not start"));
    }
    return Ok(decoder);
}

/// Loads GStreamer and returns a registration that adds its `avc1` and `hvc1` decoders
/// (`register_gstreamer_video_packet_decoders`) to a playback owner's stream registry, such as
/// `create_gl_video_host_with_stream_codecs` takes. `None` on a machine without an installed GStreamer; `explain_gstreamer_api` says
/// why.
pub fn create_gstreamer_video_stream_codec_registration() -> Option<VideoStreamCodecRegistration> {
    let api = crate::gstreamer_api::load_gstreamer_api()?;
    return Some(Arc::new(move |registry| {
        register_gstreamer_video_packet_decoders(&api, registry);
    }));
}

fn check_gstreamer_bus(decoder: &GstreamerPacketDecoder) -> Result<(), VideoStreamFailure> {
    // SAFETY: the bus is live for the decoder's lifetime; a popped message is released here.
    let message = unsafe { (decoder.api.bus_pop_filtered)(decoder.bus, GST_MESSAGE_ERROR) };
    if message.is_null() {
        return Ok(());
    }
    // SAFETY: the popped message is owned by this call.
    unsafe { (decoder.api.mini_object_unref)(message) };
    return Err(create_video_stream_failure(
        VideoStreamFailureReason::DecoderFailed,
        "the installed GStreamer reported a decode error (a decoder plugin may be missing)",
    ));
}

fn close_gstreamer_packet_decoder(decoder: &mut GstreamerPacketDecoder) {
    let api = decoder.api;
    // SAFETY: each handle was returned owned by GStreamer and is released exactly once here.
    unsafe {
        (api.element_set_state)(decoder.pipeline, GST_STATE_NULL);
        for handle in [decoder.source, decoder.sink, decoder.bus, decoder.pipeline] {
            if !handle.is_null() {
                (api.object_unref)(handle);
            }
        }
    }
}

// Reads one sample's caps and I420 planes. Without video metadata downstream, GStreamer lays I420
// out with 4-byte aligned row strides and planes back to back, which the copy checks against the
// mapped size.
fn copy_gstreamer_sample(
    api: &GstreamerApi,
    sample: *mut c_void,
    limits: &VideoStreamLimits,
    timestamp: (i64, Option<u64>),
) -> Result<VideoPicture, VideoStreamFailure> {
    let failed = || {
        create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "the installed GStreamer returned an unreadable picture",
        )
    };
    // SAFETY: the sample is live for this call; caps, structure and buffer are borrowed from it.
    let (width, height, colorimetry) = unsafe {
        let caps = (api.sample_get_caps)(sample);
        if caps.is_null() {
            return Err(failed());
        }
        let structure = (api.caps_get_structure)(caps, 0);
        let mut width: c_int = 0;
        let mut height: c_int = 0;
        let has_size = (api.structure_get_int)(structure, c"width".as_ptr(), &mut width) != 0
            && (api.structure_get_int)(structure, c"height".as_ptr(), &mut height) != 0;
        if !has_size {
            return Err(failed());
        }
        let colorimetry = (api.structure_get_string)(structure, c"colorimetry".as_ptr());
        let colorimetry = if colorimetry.is_null() {
            String::new()
        } else {
            CStr::from_ptr(colorimetry).to_string_lossy().into_owned()
        };
        (width, height, colorimetry)
    };
    let width = usize::try_from(width).map_err(|_| failed())?;
    let height = usize::try_from(height).map_err(|_| failed())?;
    if width == 0 || height == 0 {
        return Err(failed());
    }
    if width > limits.max_width || height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a decoded picture exceeds the stream's dimension limit",
        ));
    }
    let chroma_width = width.div_ceil(2);
    let chroma_height = height.div_ceil(2);
    let y_stride = width.next_multiple_of(4);
    let uv_stride = chroma_width.next_multiple_of(4);
    let y_size = y_stride * height.next_multiple_of(2);
    let uv_size = uv_stride * chroma_height;
    // SAFETY: the buffer belongs to the sample; the mapping is released before returning.
    let planes = unsafe {
        let buffer = (api.sample_get_buffer)(sample);
        if buffer.is_null() {
            return Err(failed());
        }
        let mut map = std::mem::zeroed::<GstreamerMapInfo>();
        if (api.buffer_map)(buffer, &mut map, GST_MAP_READ) == 0 {
            return Err(failed());
        }
        let result = if map.size < y_size + 2 * uv_size {
            Err(failed())
        } else {
            let data = std::slice::from_raw_parts(map.data, map.size);
            let copy = |offset: usize, stride: usize, row_bytes: usize, rows: usize| {
                let mut plane = Vec::with_capacity(row_bytes * rows);
                for row in 0..rows {
                    let start = offset + row * stride;
                    plane.extend_from_slice(&data[start..start + row_bytes]);
                }
                plane.into_boxed_slice()
            };
            Ok((
                copy(0, y_stride, width, height),
                copy(y_size, uv_stride, chroma_width, chroma_height),
                copy(y_size + uv_size, uv_stride, chroma_width, chroma_height),
            ))
        };
        (api.buffer_unmap)(buffer, &mut map);
        result?
    };
    let (y, u, v) = planes;
    let color_matrix = if colorimetry == "bt709" || colorimetry.split(':').nth(1) == Some("3") {
        VideoColorMatrix::Bt709
    } else {
        VideoColorMatrix::Bt601
    };
    let color_range = if colorimetry == "jpeg" || colorimetry.starts_with("1:") {
        VideoColorRange::Full
    } else {
        VideoColorRange::Limited
    };
    return Ok(VideoPicture {
        chroma: VideoChromaSubsampling::Yuv420,
        color_matrix,
        color_range,
        duration_us: timestamp.1,
        height,
        timestamp_us: timestamp.0,
        u,
        v,
        width,
        y,
    });
}

fn finish_gstreamer_video_packets(
    decoder: &mut GstreamerPacketDecoder,
) -> Result<(), VideoStreamFailure> {
    if !decoder.finished {
        decoder.finished = true;
        // SAFETY: the app source is live.
        unsafe { (decoder.api.app_src_end_of_stream)(decoder.source) };
    }
    return Ok(());
}

// Pulls one picture into the pending queue, waiting `timeout_ns` for it. `false` when none came.
fn pull_gstreamer_picture(
    decoder: &mut GstreamerPacketDecoder,
    timeout_ns: u64,
) -> Result<bool, VideoStreamFailure> {
    // SAFETY: the app sink is live; a returned sample is owned here and released below.
    let sample = unsafe { (decoder.api.app_sink_try_pull_sample)(decoder.sink, timeout_ns) };
    if sample.is_null() {
        check_gstreamer_bus(decoder)?;
        return Ok(false);
    }
    let timestamp = if decoder.timestamps.is_empty() {
        let last = decoder
            .pending
            .back()
            .map_or(0, |picture| picture.timestamp_us);
        (last, None)
    } else {
        decoder.timestamps.remove(0)
    };
    let picture = copy_gstreamer_sample(&decoder.api, sample, &decoder.limits, timestamp);
    // SAFETY: the sample was pulled owned above.
    unsafe { (decoder.api.mini_object_unref)(sample) };
    if decoder.pending.len() >= decoder.limits.max_pending_pictures {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "the decoder holds more pictures than the stream's pending limit",
        ));
    }
    decoder.pending.push_back(picture?);
    return Ok(true);
}

// While packets still arrive a picture is taken only if one is ready; once the stream is finished
// each remaining picture is waited for until the end of the stream.
fn receive_gstreamer_video_picture(
    decoder: &mut GstreamerPacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    if decoder.pending.is_empty() {
        let timeout = if decoder.finished {
            GSTREAMER_FINISH_TIMEOUT_NS
        } else {
            0
        };
        pull_gstreamer_picture(decoder, timeout)?;
    }
    return Ok(decoder.pending.pop_front());
}

/// Registers decoders for `avc1` (H.264) and `hvc1` (H.265) that hand Annex B access units to the
/// installed GStreamer's `decodebin` and read 8-bit I420 pictures back. Each picture takes the
/// smallest timestamp still pending, so decode-order packets come out in presentation order.
/// Whether a stream decodes depends on the plugins installed: a missing decoder fails the stream
/// as `DecoderFailed`, and no decoder ships with Flight.
pub fn register_gstreamer_video_packet_decoders(
    api: &GstreamerApi,
    registry: &mut VideoCodecRegistry,
) {
    for (codec, caps) in [
        (
            "avc1",
            "video/x-h264,stream-format=byte-stream,alignment=au",
        ),
        (
            "hvc1",
            "video/x-h265,stream-format=byte-stream,alignment=au",
        ),
    ] {
        let api = *api;
        register_video_packet_decoder(
            registry,
            codec,
            Arc::new(move |track, limits| {
                return create_gstreamer_packet_decoder(&api, caps, track, limits)
                    .map(|decoder| Box::new(decoder) as Box<dyn VideoPacketDecoder>);
            }),
        );
    }
}

fn send_gstreamer_video_packet(
    decoder: &mut GstreamerPacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    let mut bytes = Vec::with_capacity(packet.data.len() + 64);
    if !decoder.sent_parameter_sets {
        if let AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig { parameter_sets, .. }) =
            &decoder.config
        {
            bytes.extend_from_slice(parameter_sets);
        }
        decoder.sent_parameter_sets = true;
    }
    append_annexb_packet(&decoder.config, &packet.data, &mut bytes)?;
    let api = decoder.api;
    // SAFETY: the buffer is allocated with `bytes.len()` bytes, filled, then handed to appsrc,
    // which takes ownership whatever it returns.
    let flow = unsafe {
        let buffer =
            (api.buffer_new_allocate)(std::ptr::null_mut(), bytes.len(), std::ptr::null_mut());
        if buffer.is_null() {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::ResourceLimitExceeded,
                "GStreamer could not allocate a packet buffer",
            ));
        }
        (api.buffer_fill)(buffer, 0, bytes.as_ptr().cast(), bytes.len());
        (api.app_src_push_buffer)(decoder.source, buffer)
    };
    if flow != GST_FLOW_OK {
        check_gstreamer_bus(decoder)?;
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "the GStreamer pipeline refused a packet",
        ));
    }
    let position = decoder
        .timestamps
        .partition_point(|pending| pending.0 <= packet.timestamp_us);
    decoder
        .timestamps
        .insert(position, (packet.timestamp_us, packet.duration_us));
    check_gstreamer_bus(decoder)?;
    return Ok(());
}

// The pipeline handles are GStreamer objects whose own locking makes them usable from any thread;
// this decoder is their only owner.
unsafe impl Send for GstreamerPacketDecoder {}

// How long a finished stream waits for each remaining picture before treating the pipeline as
// stalled.
const GSTREAMER_FINISH_TIMEOUT_NS: u64 = 10_000_000_000;

impl Drop for GstreamerPacketDecoder {
    fn drop(&mut self) {
        return close_gstreamer_packet_decoder(self);
    }
}

impl VideoPacketDecoder for GstreamerPacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_gstreamer_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_gstreamer_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_gstreamer_video_packet(self, packet);
    }
}
