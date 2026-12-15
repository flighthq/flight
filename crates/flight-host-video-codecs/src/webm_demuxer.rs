use std::io::Cursor;
use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_AV1, VIDEO_CODEC_VP8, VIDEO_CODEC_VP9, VideoCodecRegistry,
    VideoDemuxer, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo,
    create_video_stream_failure, register_video_demuxer,
};
use matroska_demuxer::{Frame, MatroskaFile, TrackType};

use crate::video_timestamp::convert_video_ticks_to_microseconds;

struct WebmDemuxer {
    file: MatroskaFile<Cursor<Arc<[u8]>>>,
    finished: bool,
    lookahead: Option<Frame>,
    timestamp_scale_ns: u64,
    track: VideoTrackInfo,
    track_number: u64,
}

fn get_webm_codec(codec_id: &str) -> String {
    return match codec_id {
        "V_AV1" => VIDEO_CODEC_AV1.to_string(),
        "V_VP8" => VIDEO_CODEC_VP8.to_string(),
        "V_VP9" => VIDEO_CODEC_VP9.to_string(),
        "V_MPEG4/ISO/AVC" => "avc1".to_string(),
        "V_MPEGH/ISO/HEVC" => "hvc1".to_string(),
        "V_THEORA" => "theo".to_string(),
        other => other.to_ascii_lowercase(),
    };
}

fn get_webm_video_track(demuxer: &WebmDemuxer) -> &VideoTrackInfo {
    return &demuxer.track;
}

fn malformed() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::MalformedInput,
        "the Matroska demuxer rejected the input",
    );
}

fn open_webm_demuxer(
    bytes: Arc<[u8]>,
    _limits: &VideoStreamLimits,
) -> Result<WebmDemuxer, VideoStreamFailure> {
    if bytes.len() < 4 || bytes[0..4] != [0x1a, 0x45, 0xdf, 0xa3] {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "EBML signature is missing",
        ));
    }
    let file = MatroskaFile::open(Cursor::new(bytes)).map_err(|_| malformed())?;
    let Some(entry) = file
        .tracks()
        .iter()
        .find(|track| track.track_type() == TrackType::Video)
    else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::NoVideoTrack,
            "the Matroska file has no video track",
        ));
    };
    if entry
        .content_encodings()
        .is_some_and(|encodings| !encodings.is_empty())
    {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "Matroska content encodings are not supported",
        ));
    }
    let (width, height) = entry.video().map_or((0, 0), |video| {
        (
            usize::try_from(video.pixel_width().get()).unwrap_or(usize::MAX),
            usize::try_from(video.pixel_height().get()).unwrap_or(usize::MAX),
        )
    });
    let track = VideoTrackInfo {
        codec: get_webm_codec(entry.codec_id()),
        codec_private: entry.codec_private().unwrap_or_default().into(),
        height,
        width,
    };
    let track_number = entry.track_number().get();
    let timestamp_scale_ns = file.info().timestamp_scale().get();
    return Ok(WebmDemuxer {
        file,
        finished: false,
        lookahead: None,
        timestamp_scale_ns,
        track,
        track_number,
    });
}

fn read_next_track_frame(demuxer: &mut WebmDemuxer) -> Result<Option<Frame>, VideoStreamFailure> {
    if demuxer.finished {
        return Ok(None);
    }
    loop {
        let mut frame = Frame::default();
        if !demuxer
            .file
            .next_frame(&mut frame)
            .map_err(|_| malformed())?
        {
            demuxer.finished = true;
            return Ok(None);
        }
        if frame.track == demuxer.track_number {
            return Ok(Some(frame));
        }
    }
}

// Matroska block times are in the segment's timestamp scale (nanoseconds per tick). A block
// without its own duration takes the gap to the next block of the same track.
fn read_webm_video_packet(
    demuxer: &mut WebmDemuxer,
) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
    let current = match demuxer.lookahead.take() {
        Some(frame) => frame,
        None => match read_next_track_frame(demuxer)? {
            Some(frame) => frame,
            None => return Ok(None),
        },
    };
    demuxer.lookahead = read_next_track_frame(demuxer)?;
    let scale_ns = u32::try_from(demuxer.timestamp_scale_ns).map_err(|_| malformed())?;
    let to_us = |ticks: u64| convert_video_ticks_to_microseconds(ticks, scale_ns, 1_000_000_000);
    let timestamp_us = to_us(current.timestamp).ok_or_else(malformed)?;
    let duration_ticks = current.duration.or_else(|| {
        demuxer
            .lookahead
            .as_ref()
            .and_then(|next| next.timestamp.checked_sub(current.timestamp))
    });
    let duration_us = duration_ticks
        .and_then(to_us)
        .and_then(|value| u64::try_from(value).ok());
    return Ok(Some(EncodedVideoPacket {
        data: current.data.into_boxed_slice(),
        duration_us,
        is_keyframe: current.is_keyframe.unwrap_or(false),
        timestamp_us,
    }));
}

/// Registers the Matroska demuxer for `video/webm` and `video/x-matroska`. It reads the first
/// video track; tracks whose blocks carry content encodings (compression or encryption) are
/// refused rather than passed on as undecodable packets.
pub fn register_webm_video_demuxer(registry: &mut VideoCodecRegistry) {
    for mime_type in ["video/webm", "video/x-matroska"] {
        register_video_demuxer(
            registry,
            mime_type,
            Arc::new(|bytes, limits| {
                return open_webm_demuxer(bytes, limits)
                    .map(|demuxer| Box::new(demuxer) as Box<dyn VideoDemuxer>);
            }),
        );
    }
}

impl VideoDemuxer for WebmDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return get_webm_video_track(self);
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return read_webm_video_packet(self);
    }
}
