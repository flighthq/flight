//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) native decoder binding: Media Foundation transform calls behind the stream registry's packet decoder

use std::collections::VecDeque;
use std::mem::ManuallyDrop;
use std::sync::Arc;

use flight_video_codec::{
    AnnexBConfig, AnnexBLengthPrefixedConfig, EncodedVideoPacket, VideoChromaSubsampling,
    VideoCodecRegistry, VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture,
    VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo,
    append_annexb_packet, create_video_stream_failure, parse_annexb_config,
    register_video_packet_decoder,
};
use windows::Win32::Media::MediaFoundation::{
    IMFMediaType, IMFSample, IMFTransform, MF_E_NOTACCEPTING, MF_E_TRANSFORM_NEED_MORE_INPUT,
    MF_E_TRANSFORM_STREAM_CHANGE, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE,
    MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_YUV_MATRIX,
    MFMediaType_Video, MFT_CATEGORY_VIDEO_DECODER, MFT_MESSAGE_COMMAND_DRAIN,
    MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_OUTPUT_DATA_BUFFER,
    MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES, MFT_OUTPUT_STREAM_PROVIDES_SAMPLES, MFVideoArea,
    MFVideoFormat_H264, MFVideoFormat_HEVC, MFVideoFormat_I420, MFVideoFormat_IYUV,
    MFVideoFormat_NV12,
};
use windows::core::GUID;

use crate::media_foundation_picture::copy_media_foundation_picture_planes;
use crate::types::{MediaFoundationApi, MediaFoundationPictureLayout};
use crate::windows_api::{
    MediaFoundationEntries, activate_media_foundation_decoder, create_media_foundation_media_type,
    create_media_foundation_sample, ensure_media_foundation_thread,
};

struct MediaFoundationOutputFormat {
    color_matrix: VideoColorMatrix,
    color_range: VideoColorRange,
    coded_height: usize,
    height: usize,
    layout: MediaFoundationPictureLayout,
    pitch: usize,
    width: usize,
}

struct MediaFoundationPacketDecoder {
    config: AnnexBConfig,
    drained: bool,
    entries: MediaFoundationEntries,
    finished: bool,
    limits: VideoStreamLimits,
    output: Option<MediaFoundationOutputFormat>,
    pending: VecDeque<VideoPicture>,
    sent_parameter_sets: bool,
    timestamps: Vec<(i64, Option<u64>)>,
    transform: IMFTransform,
}

fn create_media_foundation_packet_decoder(
    entries: &MediaFoundationEntries,
    subtype: GUID,
    track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Result<MediaFoundationPacketDecoder, VideoStreamFailure> {
    ensure_media_foundation_thread();
    let config = parse_annexb_config(&track.codec, &track.codec_private)?;
    let transform = activate_media_foundation_decoder::<IMFTransform>(
        entries,
        MFT_CATEGORY_VIDEO_DECODER,
        MFMediaType_Video,
        subtype,
    )
    .ok_or_else(|| {
        create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "no synchronous Media Foundation decoder is installed for this codec \
             (explain_media_foundation_codec says which)",
        )
    })?;
    let input = create_media_foundation_media_type(entries)
        .ok_or_else(|| decoder_failed("Media Foundation could not create a media type"))?;
    // SAFETY: the media type and transform are live COM objects owned here.
    unsafe {
        input
            .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .and_then(|()| input.SetGUID(&MF_MT_SUBTYPE, &subtype))
            .map_err(|_| decoder_failed("Media Foundation refused the input media type"))?;
        if track.width > 0 && track.height > 0 {
            let _ = input.SetUINT64(
                &MF_MT_FRAME_SIZE,
                ((track.width as u64) << 32) | track.height as u64,
            );
        }
        transform
            .SetInputType(0, &input, 0)
            .map_err(|_| decoder_failed("the Media Foundation decoder refused the input type"))?;
    }
    let mut decoder = MediaFoundationPacketDecoder {
        config,
        drained: false,
        entries: *entries,
        finished: false,
        limits: limits.clone(),
        output: None,
        pending: VecDeque::new(),
        sent_parameter_sets: false,
        timestamps: Vec::new(),
        transform,
    };
    // A decoder that already knows its output from the input type takes it now; one that learns it
    // from the first parameter sets reports a stream change instead, handled when pulling.
    let _ = negotiate_media_foundation_output(&mut decoder);
    // SAFETY: the transform is live.
    unsafe {
        decoder
            .transform
            .ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
            .and_then(|()| {
                decoder
                    .transform
                    .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
            })
            .map_err(|_| decoder_failed("the Media Foundation decoder would not start"))?;
    }
    return Ok(decoder);
}

fn decoder_failed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::DecoderFailed, message);
}

fn finish_media_foundation_video_packets(
    decoder: &mut MediaFoundationPacketDecoder,
) -> Result<(), VideoStreamFailure> {
    if !decoder.finished {
        decoder.finished = true;
        // SAFETY: the transform is live.
        unsafe {
            decoder
                .transform
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0)
                .and_then(|()| {
                    decoder
                        .transform
                        .ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)
                })
                .map_err(|_| decoder_failed("the Media Foundation decoder refused to drain"))?;
        }
    }
    return Ok(());
}

// Chooses the decoder's first NV12, I420 or IYUV output type and reads the picture geometry and
// colour from it. `Ok(false)` when the decoder offers no type yet.
fn negotiate_media_foundation_output(
    decoder: &mut MediaFoundationPacketDecoder,
) -> Result<bool, VideoStreamFailure> {
    let mut chosen: Option<(IMFMediaType, MediaFoundationPictureLayout)> = None;
    let mut offered = false;
    for index in 0.. {
        // SAFETY: the transform is live; each available type is an owned reference.
        let Ok(candidate) = (unsafe { decoder.transform.GetOutputAvailableType(0, index) }) else {
            break;
        };
        offered = true;
        // SAFETY: the candidate is live.
        let subtype = unsafe { candidate.GetGUID(&MF_MT_SUBTYPE) }.unwrap_or_default();
        let layout = if subtype == MFVideoFormat_NV12 {
            MediaFoundationPictureLayout::Nv12
        } else if subtype == MFVideoFormat_I420 || subtype == MFVideoFormat_IYUV {
            MediaFoundationPictureLayout::I420
        } else {
            continue;
        };
        chosen = Some((candidate, layout));
        break;
    }
    let Some((output, layout)) = chosen else {
        if offered {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::UnsupportedPixelFormat,
                "the Media Foundation decoder offers no 8-bit 4:2:0 output (NV12, I420 or IYUV)",
            ));
        }
        return Ok(false);
    };
    // SAFETY: the transform and media types are live.
    let current = unsafe {
        decoder
            .transform
            .SetOutputType(0, &output, 0)
            .map_err(|_| {
                decoder_failed("the Media Foundation decoder refused its own output type")
            })?;
        decoder.transform.GetOutputCurrentType(0).unwrap_or(output)
    };
    decoder.output = Some(read_media_foundation_output_format(
        &current,
        layout,
        &decoder.limits,
    )?);
    return Ok(true);
}

// Pulls one picture into the pending queue. `Ok(false)` when the decoder needs more input, which
// after a drain means the stream has ended.
fn pull_media_foundation_picture(
    decoder: &mut MediaFoundationPacketDecoder,
) -> Result<bool, VideoStreamFailure> {
    loop {
        // SAFETY: the transform is live.
        let info = unsafe { decoder.transform.GetOutputStreamInfo(0) }
            .map_err(|_| decoder_failed("the Media Foundation decoder has no output stream"))?;
        let decoder_allocates = info.dwFlags
            & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0)
                as u32
            != 0;
        let sample = if decoder_allocates || decoder.output.is_none() {
            None
        } else {
            Some(
                create_media_foundation_sample(&decoder.entries, info.cbSize).ok_or_else(|| {
                    create_video_stream_failure(
                        VideoStreamFailureReason::ResourceLimitExceeded,
                        "Media Foundation could not allocate an output picture",
                    )
                })?,
            )
        };
        let mut buffers = [MFT_OUTPUT_DATA_BUFFER {
            dwStreamID: 0,
            pSample: ManuallyDrop::new(sample),
            dwStatus: 0,
            pEvents: ManuallyDrop::new(None),
        }];
        let mut status = 0u32;
        // SAFETY: the transform is live and the buffer array outlives the call.
        let result = unsafe {
            decoder
                .transform
                .ProcessOutput(0, &mut buffers, &mut status)
        };
        let [buffer] = buffers;
        let produced = ManuallyDrop::into_inner(buffer.pSample);
        drop(ManuallyDrop::into_inner(buffer.pEvents));
        match result {
            Ok(()) => {
                let Some(produced) = produced else {
                    continue;
                };
                let picture = read_media_foundation_picture(decoder, &produced)?;
                if decoder.pending.len() >= decoder.limits.max_pending_pictures {
                    return Err(create_video_stream_failure(
                        VideoStreamFailureReason::ResourceLimitExceeded,
                        "the decoder holds more pictures than the stream's pending limit",
                    ));
                }
                decoder.pending.push_back(picture);
                return Ok(true);
            }
            Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(false),
            Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                decoder.output = None;
                if !negotiate_media_foundation_output(decoder)? {
                    return Err(decoder_failed(
                        "the Media Foundation decoder changed format without offering an output",
                    ));
                }
            }
            Err(_) => {
                return Err(decoder_failed(
                    "the Media Foundation decoder failed a picture",
                ));
            }
        }
    }
}

fn read_media_foundation_output_format(
    output: &IMFMediaType,
    layout: MediaFoundationPictureLayout,
    limits: &VideoStreamLimits,
) -> Result<MediaFoundationOutputFormat, VideoStreamFailure> {
    // SAFETY: the media type is live; every read is an attribute lookup.
    let (coded_width, coded_height, stride, aperture, matrix, range) = unsafe {
        let size = output
            .GetUINT64(&MF_MT_FRAME_SIZE)
            .map_err(|_| decoder_failed("the Media Foundation output type has no frame size"))?;
        let mut area = MFVideoArea::default();
        let bytes = std::slice::from_raw_parts_mut(
            (&mut area as *mut MFVideoArea).cast::<u8>(),
            std::mem::size_of::<MFVideoArea>(),
        );
        let aperture = output
            .GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, bytes, None)
            .ok()
            .map(|()| area);
        (
            (size >> 32) as usize,
            (size & 0xffff_ffff) as usize,
            output
                .GetUINT32(&MF_MT_DEFAULT_STRIDE)
                .ok()
                .map(|stride| stride as i32),
            aperture,
            output.GetUINT32(&MF_MT_YUV_MATRIX).ok(),
            output.GetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE).ok(),
        )
    };
    let (width, height) = match aperture {
        Some(area) => {
            if area.OffsetX.value != 0 || area.OffsetY.value != 0 {
                return Err(create_video_stream_failure(
                    VideoStreamFailureReason::UnsupportedPixelFormat,
                    "the decoded picture's visible area does not start at its top-left corner",
                ));
            }
            (area.Area.cx.max(0) as usize, area.Area.cy.max(0) as usize)
        }
        None => (coded_width, coded_height),
    };
    if width == 0 || height == 0 || width > coded_width || height > coded_height {
        return Err(decoder_failed(
            "the Media Foundation output size is inconsistent",
        ));
    }
    if width > limits.max_width || height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a decoded picture exceeds the stream's dimension limit",
        ));
    }
    let pitch = match stride {
        Some(stride) if stride < 0 => {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::UnsupportedPixelFormat,
                "the Media Foundation decoder writes pictures bottom-up",
            ));
        }
        Some(stride) if stride > 0 => stride as usize,
        _ => coded_width,
    };
    return Ok(MediaFoundationOutputFormat {
        // MFVideoTransferMatrix_BT709 is 1; everything else is read as BT.601, as the
        // GStreamer provider does.
        color_matrix: if matrix == Some(1) {
            VideoColorMatrix::Bt709
        } else {
            VideoColorMatrix::Bt601
        },
        // MFNominalRange_0_255 is 1.
        color_range: if range == Some(1) {
            VideoColorRange::Full
        } else {
            VideoColorRange::Limited
        },
        coded_height,
        height,
        layout,
        pitch,
        width,
    });
}

fn read_media_foundation_picture(
    decoder: &mut MediaFoundationPacketDecoder,
    sample: &IMFSample,
) -> Result<VideoPicture, VideoStreamFailure> {
    let format = decoder
        .output
        .as_ref()
        .ok_or_else(|| decoder_failed("Media Foundation returned a picture before its format"))?;
    let unreadable = || decoder_failed("Media Foundation returned an unreadable picture");
    // SAFETY: the sample is live; the contiguous buffer is locked only for the copy.
    let planes = unsafe {
        let buffer = sample
            .ConvertToContiguousBuffer()
            .map_err(|_| unreadable())?;
        let mut data = std::ptr::null_mut();
        let mut length = 0u32;
        buffer
            .Lock(&mut data, None, Some(&mut length))
            .map_err(|_| unreadable())?;
        let planes = if data.is_null() {
            None
        } else {
            copy_media_foundation_picture_planes(
                format.layout,
                std::slice::from_raw_parts(data, length as usize),
                format.pitch,
                format.coded_height,
                format.width,
                format.height,
            )
        };
        let _ = buffer.Unlock();
        planes.ok_or_else(unreadable)?
    };
    // Media Foundation carries each input sample's time to the picture it decodes to, in 100 ns
    // units. A picture without one takes the smallest timestamp still pending.
    // SAFETY: the sample is live.
    let (sample_time, sample_duration) =
        unsafe { (sample.GetSampleTime().ok(), sample.GetSampleDuration().ok()) };
    let pending_index = match sample_time {
        Some(time) => decoder
            .timestamps
            .iter()
            .position(|pending| pending.0 == time / 10),
        None => (!decoder.timestamps.is_empty()).then_some(0),
    };
    let pending = pending_index.map(|index| decoder.timestamps.remove(index));
    let timestamp_us = match (sample_time, pending) {
        (Some(time), _) => time / 10,
        (None, Some(pending)) => pending.0,
        (None, None) => decoder
            .pending
            .back()
            .map_or(0, |picture| picture.timestamp_us),
    };
    let duration_us = sample_duration
        .filter(|duration| *duration > 0)
        .map(|duration| (duration / 10) as u64)
        .or(pending.and_then(|pending| pending.1));
    let (y, u, v) = planes;
    return Ok(VideoPicture {
        chroma: VideoChromaSubsampling::Yuv420,
        color_matrix: format.color_matrix,
        color_range: format.color_range,
        duration_us,
        height: format.height,
        timestamp_us,
        u,
        v,
        width: format.width,
        y,
    });
}

// While packets still arrive a picture is taken only if the decoder has one ready; once the stream
// is drained each remaining picture is pulled until the decoder asks for input it will not get.
fn receive_media_foundation_video_picture(
    decoder: &mut MediaFoundationPacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    if decoder.pending.is_empty() && !decoder.drained {
        let produced = pull_media_foundation_picture(decoder)?;
        if !produced && decoder.finished {
            decoder.drained = true;
        }
    }
    return Ok(decoder.pending.pop_front());
}

/// Registers `avc1` (H.264) and `hvc1` (H.265) packet decoders that hand Annex B access units to
/// the installed Media Foundation decoder and copy its NV12 or I420 pictures out as 8-bit I420.
pub(crate) fn register_windows_media_foundation_video_packet_decoders(
    api: &MediaFoundationApi,
    registry: &mut VideoCodecRegistry,
) {
    for (codec, subtype) in [("avc1", MFVideoFormat_H264), ("hvc1", MFVideoFormat_HEVC)] {
        let entries = api.entries;
        register_video_packet_decoder(
            registry,
            codec,
            Arc::new(move |track, limits| {
                return create_media_foundation_packet_decoder(&entries, subtype, track, limits)
                    .map(|decoder| Box::new(decoder) as Box<dyn VideoPacketDecoder>);
            }),
        );
    }
}

fn send_media_foundation_video_packet(
    decoder: &mut MediaFoundationPacketDecoder,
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
    let length = u32::try_from(bytes.len()).map_err(|_| {
        create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a packet is larger than a Media Foundation buffer can hold",
        )
    })?;
    let sample = create_media_foundation_sample(&decoder.entries, length).ok_or_else(|| {
        create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "Media Foundation could not allocate a packet buffer",
        )
    })?;
    // SAFETY: the sample was just created with one buffer of `length` bytes, locked for the copy.
    unsafe {
        let buffer = sample
            .GetBufferByIndex(0)
            .map_err(|_| decoder_failed("Media Foundation lost a packet buffer"))?;
        let mut data = std::ptr::null_mut();
        buffer
            .Lock(&mut data, None, None)
            .map_err(|_| decoder_failed("Media Foundation could not lock a packet buffer"))?;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
        let _ = buffer.Unlock();
        let _ = buffer.SetCurrentLength(length);
        let _ = sample.SetSampleTime(packet.timestamp_us.saturating_mul(10));
        if let Some(duration) = packet.duration_us {
            let _ =
                sample.SetSampleDuration(duration.saturating_mul(10).min(i64::MAX as u64) as i64);
        }
    }
    // A decoder that is not accepting input is holding pictures; take them and offer the packet
    // again. A decoder that refuses input without producing a picture has stalled.
    loop {
        // SAFETY: the transform and sample are live.
        match unsafe { decoder.transform.ProcessInput(0, &sample, 0) } {
            Ok(()) => break,
            Err(error) if error.code() == MF_E_NOTACCEPTING => {
                if !pull_media_foundation_picture(decoder)? {
                    return Err(decoder_failed(
                        "the Media Foundation decoder refused a packet without producing a picture",
                    ));
                }
            }
            Err(_) => {
                return Err(decoder_failed(
                    "the Media Foundation decoder refused a packet",
                ));
            }
        }
    }
    let position = decoder
        .timestamps
        .partition_point(|pending| pending.0 <= packet.timestamp_us);
    decoder
        .timestamps
        .insert(position, (packet.timestamp_us, packet.duration_us));
    return Ok(());
}

// Media Foundation's software decoders are free-threaded COM objects; this decoder is the
// transform's only owner, and each call re-enters the apartment the calling thread is in.
unsafe impl Send for MediaFoundationPacketDecoder {}

impl VideoPacketDecoder for MediaFoundationPacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_media_foundation_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        ensure_media_foundation_thread();
        return receive_media_foundation_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        ensure_media_foundation_thread();
        return send_media_foundation_video_packet(self, packet);
    }
}
