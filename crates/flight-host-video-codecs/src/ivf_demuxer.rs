use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_AV1, VIDEO_CODEC_VP8, VIDEO_CODEC_VP9, VideoCodecRegistry,
    VideoDemuxer, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo,
    create_video_stream_failure, register_video_demuxer,
};

use crate::video_timestamp::convert_video_ticks_to_microseconds;

struct IvfDemuxer {
    bytes: Arc<[u8]>,
    cursor: usize,
    time_base_den: u32,
    time_base_num: u32,
    track: VideoTrackInfo,
}

// One frame record: 4-byte little-endian size, 8-byte little-endian presentation tick, payload.
struct IvfFrameRecord {
    end: usize,
    start: usize,
    ticks: u64,
}

const IVF_FRAME_HEADER_BYTES: usize = 12;

const IVF_HEADER_BYTES: usize = 32;

fn get_ivf_codec(fourcc: &[u8]) -> String {
    return match fourcc {
        b"AV01" => VIDEO_CODEC_AV1.to_string(),
        b"VP80" => VIDEO_CODEC_VP8.to_string(),
        b"VP90" => VIDEO_CODEC_VP9.to_string(),
        other => String::from_utf8_lossy(other).to_ascii_lowercase(),
    };
}

fn get_ivf_video_track(demuxer: &IvfDemuxer) -> &VideoTrackInfo {
    return &demuxer.track;
}

fn malformed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::MalformedInput, message);
}

fn open_ivf_demuxer(
    bytes: Arc<[u8]>,
    _limits: &VideoStreamLimits,
) -> Result<IvfDemuxer, VideoStreamFailure> {
    if bytes.len() < IVF_HEADER_BYTES || &bytes[0..4] != b"DKIF" {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "IVF signature is missing",
        ));
    }
    let header_bytes = usize::from(read_u16(&bytes, 6));
    if header_bytes < IVF_HEADER_BYTES || header_bytes > bytes.len() {
        return Err(malformed("IVF header length is out of range"));
    }
    let time_base_den = read_u32(&bytes, 16);
    let time_base_num = read_u32(&bytes, 20);
    if time_base_den == 0 || time_base_num == 0 {
        return Err(malformed("IVF time base must be positive"));
    }
    let track = VideoTrackInfo {
        codec: get_ivf_codec(&bytes[8..12]),
        codec_private: Box::default(),
        height: usize::from(read_u16(&bytes, 14)),
        width: usize::from(read_u16(&bytes, 12)),
    };
    return Ok(IvfDemuxer {
        bytes,
        cursor: header_bytes,
        time_base_den,
        time_base_num,
        track,
    });
}

fn read_ivf_frame_record(
    bytes: &[u8],
    cursor: usize,
) -> Result<Option<IvfFrameRecord>, VideoStreamFailure> {
    if cursor == bytes.len() {
        return Ok(None);
    }
    if bytes.len() - cursor < IVF_FRAME_HEADER_BYTES {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::TruncatedInput,
            "IVF frame header is truncated",
        ));
    }
    let size = read_u32(bytes, cursor) as usize;
    let ticks = u64::from_le_bytes(bytes[cursor + 4..cursor + 12].try_into().unwrap());
    let start = cursor + IVF_FRAME_HEADER_BYTES;
    if size > bytes.len() - start {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::TruncatedInput,
            "IVF frame payload is truncated",
        ));
    }
    return Ok(Some(IvfFrameRecord {
        end: start + size,
        start,
        ticks,
    }));
}

// The duration is the gap to the next frame's tick, so the last frame's is unknown.
fn read_ivf_video_packet(
    demuxer: &mut IvfDemuxer,
) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
    let Some(record) = read_ivf_frame_record(&demuxer.bytes, demuxer.cursor)? else {
        return Ok(None);
    };
    demuxer.cursor = record.end;
    let next_ticks = read_ivf_frame_record(&demuxer.bytes, demuxer.cursor)
        .ok()
        .flatten()
        .map(|next| next.ticks);
    let to_us = |ticks: u64| {
        convert_video_ticks_to_microseconds(ticks, demuxer.time_base_num, demuxer.time_base_den)
    };
    let timestamp_us = to_us(record.ticks).ok_or_else(|| malformed("IVF tick overflows"))?;
    let duration_us = next_ticks
        .and_then(|next| next.checked_sub(record.ticks))
        .and_then(to_us)
        .and_then(|gap| u64::try_from(gap).ok());
    return Ok(Some(EncodedVideoPacket {
        data: demuxer.bytes[record.start..record.end].into(),
        duration_us,
        is_keyframe: false,
        timestamp_us,
    }));
}

fn read_u16(bytes: &[u8], at: usize) -> u16 {
    return u16::from_le_bytes([bytes[at], bytes[at + 1]]);
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    return u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
}

/// Registers the IVF demuxer for `video/x-ivf`. IVF is the single-track test-vector container for
/// AV1, VP8 and VP9; any other fourcc becomes its lower-case codec key.
pub fn register_ivf_video_demuxer(registry: &mut VideoCodecRegistry) {
    register_video_demuxer(
        registry,
        "video/x-ivf",
        Arc::new(|bytes, limits| {
            return open_ivf_demuxer(bytes, limits)
                .map(|demuxer| Box::new(demuxer) as Box<dyn VideoDemuxer>);
        }),
    );
}

impl VideoDemuxer for IvfDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return get_ivf_video_track(self);
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return read_ivf_video_packet(self);
    }
}
