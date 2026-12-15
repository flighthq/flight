//! flight-compiler: rust-only

use std::ffi::{CStr, CString, c_void};
use std::ptr::null_mut;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use flight_audio::AudioBuffer;
use flight_entity::Ref;

use crate::gstreamer_api::{
    GST_FLOW_OK, GST_MAP_READ, GST_MESSAGE_ERROR, GST_STATE_CHANGE_FAILURE, GST_STATE_NULL,
    GST_STATE_PLAYING, GstreamerApi, GstreamerMapInfo,
};
use crate::gstreamer_audio_host::{
    GstreamerAudioDecodeFailure as Failure, GstreamerAudioWatch, MAX_AUDIO_BUFFER_CHANNELS,
    check_gstreamer_audio_watch,
};
use crate::types::{
    GstreamerAudioDecodeExplanationReason as Reason, GstreamerAudioFormat,
    GstreamerAudioHostOptions,
};

struct GstreamerAudioSession {
    api: GstreamerApi,
    bus: *mut c_void,
    pipeline: *mut c_void,
    sink: *mut c_void,
    source: *mut c_void,
}

impl Drop for GstreamerAudioSession {
    fn drop(&mut self) {
        // SAFETY: each lookup owns a separate reference. Stop streaming before releasing them.
        unsafe {
            (self.api.element_set_state)(self.pipeline, GST_STATE_NULL);
            for handle in [self.bus, self.sink, self.source, self.pipeline] {
                if !handle.is_null() {
                    (self.api.object_unref)(handle);
                }
            }
        }
    }
}

fn failure(reason: Reason, message: &'static str) -> Failure {
    return Failure { message, reason };
}

pub(crate) fn select_aac_decoder(
    api: &GstreamerApi,
    format: GstreamerAudioFormat,
) -> Result<&'static str, Failure> {
    // Constructing the element also checks that its installed shared object actually loads.
    let available = |name: &CStr| unsafe {
        let element = (api.element_factory_make)(name.as_ptr(), std::ptr::null());
        if element.is_null() {
            return false;
        }
        (api.object_unref)(element);
        return true;
    };
    for (name, message) in [
        (c"appsrc", "GStreamer appsrc is missing"),
        (c"appsink", "GStreamer appsink is missing"),
        (c"aacparse", "GStreamer aacparse is missing"),
        (c"audioconvert", "GStreamer audioconvert is missing"),
    ] {
        if !available(name) {
            return Err(failure(Reason::DecoderMissing, message));
        }
    }
    if format == GstreamerAudioFormat::Mp4 && !available(c"qtdemux") {
        return Err(failure(
            Reason::DecoderMissing,
            "GStreamer qtdemux is missing",
        ));
    }
    for name in [c"avdec_aac", c"avdec_aac_fixed", c"fdkaacdec", c"faad"] {
        if available(name) {
            return Ok(name.to_str().expect("ASCII factory name"));
        }
    }
    return Err(failure(
        Reason::DecoderMissing,
        "GStreamer needs an AAC decoder (avdec_aac, avdec_aac_fixed, fdkaacdec or faad)",
    ));
}

fn start_audio_session(
    api: &GstreamerApi,
    format: GstreamerAudioFormat,
    bytes: &[u8],
) -> Result<GstreamerAudioSession, Failure> {
    let decoder = select_aac_decoder(api, format)?;
    // Only fixed factory names enter the launch string. Pick the first audio pad explicitly
    // so a video track cannot be linked to the parser, and constrain MP4 to AAC.
    let input = match format {
        GstreamerAudioFormat::Aac => r#"caps="audio/mpeg,mpegversion=4,stream-format=adts""#,
        GstreamerAudioFormat::Mp4 => {
            "! qtdemux name=demux demux.audio_0 ! audio/mpeg,mpegversion=4"
        }
    };
    let description = CString::new(format!(
        "appsrc name=src format=bytes {input} ! aacparse ! {decoder} ! audioconvert \
         ! audio/x-raw,format=F32LE,layout=interleaved ! appsink name=sink sync=false max-buffers=4 drop=false"
    ))
    .expect("fixed GStreamer pipeline");
    let failed = |message| failure(Reason::DecodeFailed, message);
    // SAFETY: the C string lives through parse_launch. The session takes all owned references.
    unsafe {
        let pipeline = (api.parse_launch)(description.as_ptr(), null_mut());
        if pipeline.is_null() {
            return Err(failed("GStreamer could not build the AAC pipeline"));
        }
        let session = GstreamerAudioSession {
            api: *api,
            bus: (api.element_get_bus)(pipeline),
            pipeline,
            sink: (api.bin_get_by_name)(pipeline, c"sink".as_ptr()),
            source: (api.bin_get_by_name)(pipeline, c"src".as_ptr()),
        };
        if session.bus.is_null()
            || session.source.is_null()
            || session.sink.is_null()
            || (api.element_set_state)(pipeline, GST_STATE_PLAYING) == GST_STATE_CHANGE_FAILURE
        {
            return Err(failed("GStreamer could not start the AAC pipeline"));
        }
        let buffer = (api.buffer_new_allocate)(null_mut(), bytes.len(), null_mut());
        if buffer.is_null() {
            return Err(failed("GStreamer could not allocate the input buffer"));
        }
        if (api.buffer_fill)(buffer, 0, bytes.as_ptr().cast(), bytes.len()) != bytes.len() {
            (api.mini_object_unref)(buffer);
            return Err(failed("GStreamer could not copy the input bytes"));
        }
        // push_buffer consumes the reference even on failure.
        if (api.app_src_push_buffer)(session.source, buffer) != GST_FLOW_OK
            || (api.app_src_end_of_stream)(session.source) != GST_FLOW_OK
        {
            return Err(failed("GStreamer rejected the encoded audio"));
        }
        return Ok(session);
    }
}

fn append_audio_sample(
    api: &GstreamerApi,
    sample: *mut c_void,
    options: &GstreamerAudioHostOptions,
    channels: &mut Vec<Vec<f32>>,
    rate: &mut i32,
) -> Result<(), Failure> {
    let invalid = || failure(Reason::DecodeFailed, "invalid GStreamer PCM sample");
    let limit = || {
        failure(
            Reason::ResourceLimitExceeded,
            "decoded audio exceeds the host limit",
        )
    };
    let mut count = 0;
    let mut frequency = 0;
    // SAFETY: caps and buffer are borrowed from the caller's live sample. The map is read
    // only while held, and is released before the caller releases the sample.
    unsafe {
        let caps = (api.sample_get_caps)(sample);
        let buffer = (api.sample_get_buffer)(sample);
        if caps.is_null() || buffer.is_null() {
            return Err(invalid());
        }
        let structure = (api.caps_get_structure)(caps, 0);
        if structure.is_null()
            || (api.structure_get_int)(structure, c"channels".as_ptr(), &mut count) == 0
            || (api.structure_get_int)(structure, c"rate".as_ptr(), &mut frequency) == 0
        {
            return Err(invalid());
        }
        if count < 1 || count as usize > MAX_AUDIO_BUFFER_CHANNELS {
            return Err(failure(
                Reason::UnsupportedChannelCount,
                "invalid AAC channel count",
            ));
        }
        if !(3_000..=768_000).contains(&frequency) {
            return Err(failure(
                Reason::UnsupportedSampleRate,
                "invalid AAC sample rate",
            ));
        }
        let count = count as usize;
        if count > options.max_channels {
            return Err(limit());
        }
        if channels.is_empty() {
            channels.resize_with(count, Vec::new);
            *rate = frequency;
        } else if channels.len() != count || *rate != frequency {
            return Err(failure(
                Reason::DecodeFailed,
                "AAC layout changed during decode",
            ));
        }
        let mut map: GstreamerMapInfo = std::mem::zeroed();
        if (api.buffer_map)(buffer, &mut map, GST_MAP_READ) == 0 {
            return Err(invalid());
        }
        let stride = 4 * count;
        let result = if map.size == 0 {
            Ok(())
        } else if map.data.is_null() || !map.size.is_multiple_of(stride) {
            Err(invalid())
        } else if map.size / stride > options.max_decoded_samples / count - channels[0].len() {
            Err(limit())
        } else {
            let bytes = std::slice::from_raw_parts(map.data, map.size);
            for frame in bytes.chunks_exact(stride) {
                for (channel, value) in channels.iter_mut().zip(frame.chunks_exact(4)) {
                    channel.push(f32::from_le_bytes([value[0], value[1], value[2], value[3]]));
                }
            }
            Ok(())
        };
        (api.buffer_unmap)(buffer, &mut map);
        return result;
    }
}

pub(crate) fn decode_gstreamer_audio(
    api: &GstreamerApi,
    options: &GstreamerAudioHostOptions,
    bytes: &[u8],
    format: GstreamerAudioFormat,
    watch: &GstreamerAudioWatch<'_>,
) -> Result<Ref<AudioBuffer>, Failure> {
    let session = start_audio_session(api, format, bytes)?;
    let mut channels = Vec::new();
    let mut rate = 0;
    let mut last_sample = Instant::now();
    loop {
        check_gstreamer_audio_watch(watch)?;
        // SAFETY: the session owns the bus and sink. Both pop and pull return owned refs.
        unsafe {
            let error = (api.bus_pop_filtered)(session.bus, GST_MESSAGE_ERROR);
            if !error.is_null() {
                (api.mini_object_unref)(error);
                return Err(failure(
                    Reason::MalformedInput,
                    "GStreamer rejected the AAC stream",
                ));
            }
            let sample = (api.app_sink_try_pull_sample)(session.sink, 20_000_000);
            if sample.is_null() {
                if (api.app_sink_is_eos)(session.sink) != 0 {
                    break;
                }
                if last_sample.elapsed() > Duration::from_secs(5) {
                    return Err(failure(
                        Reason::DecodeFailed,
                        "GStreamer AAC pipeline stalled",
                    ));
                }
                continue;
            }
            let result = append_audio_sample(api, sample, options, &mut channels, &mut rate);
            (api.mini_object_unref)(sample);
            result?;
            last_sample = Instant::now();
        }
    }
    check_gstreamer_audio_watch(watch)?;
    let length = channels.first().map_or(0, Vec::len);
    if length == 0 {
        return Err(failure(
            Reason::NoAudioFrames,
            "AAC stream yielded no frames",
        ));
    }
    let channels: Vec<Ref<Box<[f32]>>> = channels
        .into_iter()
        .map(|samples| Arc::new(RwLock::new(samples.into_boxed_slice())))
        .collect();
    return Ok(Arc::new(RwLock::new(AudioBuffer {
        sample_rate: rate as f32,
        length,
        channels: channels.into_boxed_slice(),
    })));
}
