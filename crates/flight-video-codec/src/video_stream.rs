//! flight-compiler: rust-only

use std::sync::Arc;

use flight_stream::{AbortSignal, is_abort_signal_aborted};

use crate::types::*;

/// An empty registry. Providers fill it with their `register_*` functions.
pub fn create_video_codec_registry() -> VideoCodecRegistry {
    return VideoCodecRegistry::default();
}

/// Plain-data failure value for demuxer and decoder implementations.
pub fn create_video_stream_failure(
    reason: VideoStreamFailureReason,
    message: &'static str,
) -> VideoStreamFailure {
    return VideoStreamFailure { message, reason };
}

/// Default limits: 256 MiB encoded input, 16 MiB per packet, 8,192 pixels per dimension, 16
/// pending pictures and 1,048,576 pictures per stream.
pub fn create_video_stream_limits() -> VideoStreamLimits {
    return VideoStreamLimits {
        max_encoded_bytes: 256 * 1024 * 1024,
        max_height: 8_192,
        max_packet_bytes: 16 * 1024 * 1024,
        max_pending_pictures: 16,
        max_pictures: 1_048_576,
        max_width: 8_192,
    };
}

fn check_video_stream_signal(signal: Option<&AbortSignal>) -> Result<(), VideoStreamFailure> {
    if signal.is_some_and(is_abort_signal_aborted) {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::Aborted,
            "the abort signal fired before the video stream read completed",
        ));
    }
    return Ok(());
}

/// Converts one decoded picture to straight-alpha RGBA8 with its own matrix and range. Allocates
/// the frame's `width * height * 4` bytes.
pub fn convert_video_picture_to_timed_frame(picture: &VideoPicture) -> TimedVideoFrame {
    let width = picture.width;
    let height = picture.height;
    let (shift_x, shift_y) = get_video_chroma_shift(picture.chroma);
    let chroma_width = (width + shift_x) >> shift_x;
    let coefficients = get_video_color_coefficients(picture.color_matrix, picture.color_range);
    let mut data = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        for column in 0..width {
            let luma = picture.y[row * width + column];
            let (cb, cr) = if picture.chroma == VideoChromaSubsampling::Yuv400 {
                (128, 128)
            } else {
                let index = (row >> shift_y) * chroma_width + (column >> shift_x);
                (picture.u[index], picture.v[index])
            };
            let [red, green, blue] = convert_video_sample_to_rgb(&coefficients, luma, cb, cr);
            data.extend_from_slice(&[red, green, blue, 255]);
        }
    }
    return TimedVideoFrame {
        data: data.into_boxed_slice(),
        duration_us: picture.duration_us,
        height,
        timestamp_us: picture.timestamp_us,
        width,
    };
}

fn convert_video_sample_to_rgb(coefficients: &[i32; 6], luma: u8, cb: u8, cr: u8) -> [u8; 3] {
    let [luma_offset, luma_scale, red_cr, green_cb, green_cr, blue_cb] = *coefficients;
    let c = (i32::from(luma) - luma_offset) * luma_scale;
    let d = i32::from(cb) - 128;
    let e = i32::from(cr) - 128;
    let red = (c + red_cr * e + 128) >> 8;
    let green = (c - green_cb * d - green_cr * e + 128) >> 8;
    let blue = (c + blue_cb * d + 128) >> 8;
    return [
        red.clamp(0, 255) as u8,
        green.clamp(0, 255) as u8,
        blue.clamp(0, 255) as u8,
    ];
}

fn get_video_chroma_shift(chroma: VideoChromaSubsampling) -> (usize, usize) {
    return match chroma {
        VideoChromaSubsampling::Yuv400 | VideoChromaSubsampling::Yuv444 => (0, 0),
        VideoChromaSubsampling::Yuv420 => (1, 1),
        VideoChromaSubsampling::Yuv422 => (1, 0),
    };
}

// 8.8 fixed-point `[luma offset, luma scale, R·Cr, G·Cb, G·Cr, B·Cb]`. Limited range expands luma
// by 255/219 and chroma by 255/224; the BT.601 limited row is the classic 298/409/100/208/516.
fn get_video_color_coefficients(matrix: VideoColorMatrix, range: VideoColorRange) -> [i32; 6] {
    return match (matrix, range) {
        (VideoColorMatrix::Bt601, VideoColorRange::Limited) => [16, 298, 409, 100, 208, 516],
        (VideoColorMatrix::Bt601, VideoColorRange::Full) => [0, 256, 359, 88, 183, 454],
        (VideoColorMatrix::Bt709, VideoColorRange::Limited) => [16, 298, 459, 55, 136, 541],
        (VideoColorMatrix::Bt709, VideoColorRange::Full) => [0, 256, 403, 48, 120, 475],
    };
}

fn get_video_mime_type_essence(mime_type: &str) -> String {
    return mime_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
}

/// The plane sizes a picture of this size and layout must carry: `(luma, each chroma plane)`, or
/// `None` when the product overflows.
pub fn get_video_picture_plane_lengths(
    width: usize,
    height: usize,
    chroma: VideoChromaSubsampling,
) -> Option<(usize, usize)> {
    let luma = width.checked_mul(height)?;
    if chroma == VideoChromaSubsampling::Yuv400 {
        return Some((luma, 0));
    }
    let (shift_x, shift_y) = get_video_chroma_shift(chroma);
    let chroma_width = width.checked_add(shift_x)? >> shift_x;
    let chroma_height = height.checked_add(shift_y)? >> shift_y;
    return Some((luma, chroma_width.checked_mul(chroma_height)?));
}

/// The track the stream decodes.
pub fn get_video_stream_track(stream: &VideoStream) -> &VideoTrackInfo {
    return &stream.track;
}

fn is_video_stream_limits_valid(limits: &VideoStreamLimits) -> bool {
    return limits.max_encoded_bytes > 0
        && limits.max_height > 0
        && limits.max_packet_bytes > 0
        && limits.max_pending_pictures > 0
        && limits.max_pictures > 0
        && limits.max_width > 0;
}

/// Opens the demuxer registered for `mime_type`, then the packet decoder registered for the
/// track's codec. Nothing is decoded until the first read.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: the plain-data failure is the expected-miss sentinel that names which bound or check refused
pub fn open_video_stream(
    registry: &VideoCodecRegistry,
    bytes: Arc<[u8]>,
    mime_type: &str,
    limits: &VideoStreamLimits,
    signal: Option<&AbortSignal>,
) -> Result<VideoStream, VideoStreamFailure> {
    check_video_stream_signal(signal)?;
    if !is_video_stream_limits_valid(limits) {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "every video stream limit must be at least 1",
        ));
    }
    if bytes.is_empty() {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::EmptyInput,
            "encoded video input is empty",
        ));
    }
    if bytes.len() > limits.max_encoded_bytes {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::InputTooLarge,
            "encoded video input exceeds the stream limit",
        ));
    }
    let essence = get_video_mime_type_essence(mime_type);
    let Some(open_demuxer) = registry.demuxers.get(&essence) else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "no video demuxer is registered for the MIME type",
        ));
    };
    let demuxer = open_demuxer(bytes, limits)?;
    let track = demuxer.get_video_track().clone();
    if track.width > limits.max_width || track.height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "video track dimensions exceed the stream limit",
        ));
    }
    let Some(open_decoder) = registry.decoders.get(&track.codec) else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "no video packet decoder is registered for the track codec",
        ));
    };
    let decoder = open_decoder(&track, limits)?;
    return Ok(VideoStream {
        decoder,
        demuxer,
        finished: false,
        limits: limits.clone(),
        pictures_read: 0,
        track,
    });
}

/// Reads the next picture and converts it to RGBA. `Ok(None)` marks the end of the track.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: the plain-data failure is the expected-miss sentinel that names which bound or check refused
pub fn read_video_stream_frame(
    stream: &mut VideoStream,
    signal: Option<&AbortSignal>,
) -> Result<Option<TimedVideoFrame>, VideoStreamFailure> {
    return Ok(read_video_stream_picture(stream, signal)?
        .map(|picture| convert_video_picture_to_timed_frame(&picture)));
}

/// Feeds packets until the decoder yields the next picture in presentation order, checking the
/// abort signal before every packet. `Ok(None)` marks the end of the track; every picture is
/// checked against the stream limits and its own plane sizes before it is returned.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: the plain-data failure is the expected-miss sentinel that names which bound or check refused
pub fn read_video_stream_picture(
    stream: &mut VideoStream,
    signal: Option<&AbortSignal>,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    loop {
        check_video_stream_signal(signal)?;
        if let Some(picture) = stream.decoder.receive_video_picture()? {
            validate_video_picture(&stream.limits, stream.pictures_read, &picture)?;
            stream.pictures_read += 1;
            return Ok(Some(picture));
        }
        if stream.finished {
            return Ok(None);
        }
        match stream.demuxer.read_video_packet()? {
            Some(packet) => {
                if packet.data.len() > stream.limits.max_packet_bytes {
                    return Err(create_video_stream_failure(
                        VideoStreamFailureReason::ResourceLimitExceeded,
                        "an encoded video packet exceeds the stream limit",
                    ));
                }
                stream.decoder.send_video_packet(packet)?;
            }
            None => {
                stream.finished = true;
                stream.decoder.finish_video_packets()?;
            }
        }
    }
}

/// Registers `factory` as the demuxer for `mime_type`'s lower-case essence, replacing any earlier
/// entry for it.
pub fn register_video_demuxer(
    registry: &mut VideoCodecRegistry,
    mime_type: &str,
    factory: VideoDemuxerFactory,
) {
    registry
        .demuxers
        .insert(get_video_mime_type_essence(mime_type), factory);
}

/// Registers `factory` as the packet decoder for `codec`, replacing any earlier entry for it.
pub fn register_video_packet_decoder(
    registry: &mut VideoCodecRegistry,
    codec: &str,
    factory: VideoPacketDecoderFactory,
) {
    registry.decoders.insert(codec.to_string(), factory);
}

fn validate_video_picture(
    limits: &VideoStreamLimits,
    pictures_read: usize,
    picture: &VideoPicture,
) -> Result<(), VideoStreamFailure> {
    if pictures_read >= limits.max_pictures {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "the video stream exceeds its picture limit",
        ));
    }
    if picture.width == 0 || picture.height == 0 {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::MalformedInput,
            "a decoded video picture has no pixels",
        ));
    }
    if picture.width > limits.max_width || picture.height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a decoded video picture exceeds the stream's dimension limit",
        ));
    }
    let lengths = get_video_picture_plane_lengths(picture.width, picture.height, picture.chroma);
    let matches = lengths.is_some_and(|(luma, chroma)| {
        picture.y.len() == luma && picture.u.len() == chroma && picture.v.len() == chroma
    });
    if !matches {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "a decoded video picture's planes do not match its size",
        ));
    }
    return Ok(());
}
