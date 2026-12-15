use std::io::Cursor;
use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_VP8, VideoCodecRegistry, VideoDemuxer, VideoStreamFailure,
    VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo, create_video_stream_failure,
    register_video_demuxer,
};
use ogg::{Packet, PacketReader};

use crate::video_timestamp::convert_video_ticks_to_microseconds;

struct OggDemuxer {
    frame_count: u64,
    frame_rate_den: u32,
    frame_rate_num: u32,
    is_theora: bool,
    reader: PacketReader<Cursor<Arc<[u8]>>>,
    serial: u32,
    track: VideoTrackInfo,
}

// OVP80 identification header: signature, type 1, version 1.0, then big-endian width, height,
// 24-bit aspect numerator and denominator, and 32-bit frame-rate numerator and denominator.
const OGG_VP8_HEADER_BYTES: usize = 26;

// Theora identification header: frame-rate numerator and denominator are big-endian at 22 and 26.
const OGG_THEORA_HEADER_BYTES: usize = 42;

fn create_ogg_track(packet: &Packet) -> Option<(VideoTrackInfo, u32, u32, bool)> {
    let data = packet.data.as_slice();
    if data.len() >= OGG_VP8_HEADER_BYTES && data.starts_with(b"OVP80\x01") {
        let track = VideoTrackInfo {
            codec: VIDEO_CODEC_VP8.to_string(),
            codec_private: Box::default(),
            height: usize::from(u16::from_be_bytes([data[10], data[11]])),
            width: usize::from(u16::from_be_bytes([data[8], data[9]])),
        };
        return Some((track, read_u32_be(data, 18), read_u32_be(data, 22), false));
    }
    if data.len() >= OGG_THEORA_HEADER_BYTES && data.starts_with(b"\x80theora") {
        let read_u24 = |at: usize| {
            usize::from(data[at]) << 16 | usize::from(data[at + 1]) << 8 | usize::from(data[at + 2])
        };
        let track = VideoTrackInfo {
            codec: "theo".to_string(),
            codec_private: data.into(),
            height: read_u24(17),
            width: read_u24(14),
        };
        return Some((track, read_u32_be(data, 22), read_u32_be(data, 26), true));
    }
    return None;
}

fn get_ogg_video_track(demuxer: &OggDemuxer) -> &VideoTrackInfo {
    return &demuxer.track;
}

fn is_ogg_header_packet(demuxer: &OggDemuxer, packet: &Packet) -> bool {
    if demuxer.is_theora {
        return packet.data.first().is_some_and(|byte| byte & 0x80 != 0);
    }
    return packet.data.starts_with(b"OVP80");
}

fn malformed() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::MalformedInput,
        "the Ogg demuxer rejected the input",
    );
}

fn open_ogg_demuxer(
    bytes: Arc<[u8]>,
    _limits: &VideoStreamLimits,
) -> Result<OggDemuxer, VideoStreamFailure> {
    if !bytes.starts_with(b"OggS") {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedContainer,
            "Ogg capture pattern is missing",
        ));
    }
    let mut reader = PacketReader::new(Cursor::new(bytes));
    // Identification headers sit on beginning-of-stream pages, which precede every data page.
    loop {
        let Some(packet) = reader.read_packet().map_err(|_| malformed())? else {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::NoVideoTrack,
                "the Ogg file has no VP8 or Theora stream",
            ));
        };
        if !packet.first_in_stream() {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::NoVideoTrack,
                "the Ogg file has no VP8 or Theora stream",
            ));
        }
        if let Some((track, frame_rate_num, frame_rate_den, is_theora)) = create_ogg_track(&packet)
        {
            if frame_rate_num == 0 || frame_rate_den == 0 {
                return Err(create_video_stream_failure(
                    VideoStreamFailureReason::MalformedInput,
                    "Ogg video frame rate must be positive",
                ));
            }
            return Ok(OggDemuxer {
                frame_count: 0,
                frame_rate_den,
                frame_rate_num,
                is_theora,
                reader,
                serial: packet.stream_serial(),
                track,
            });
        }
    }
}

fn read_next_ogg_frame(demuxer: &mut OggDemuxer) -> Result<Option<Packet>, VideoStreamFailure> {
    loop {
        let Some(packet) = demuxer.reader.read_packet().map_err(|_| malformed())? else {
            return Ok(None);
        };
        if packet.stream_serial() != demuxer.serial || is_ogg_header_packet(demuxer, &packet) {
            continue;
        }
        return Ok(Some(packet));
    }
}

// Every data packet is one frame at the header's constant rate, so a frame's time is its index
// over the frame rate.
fn read_ogg_video_packet(
    demuxer: &mut OggDemuxer,
) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
    let Some(packet) = read_next_ogg_frame(demuxer)? else {
        return Ok(None);
    };
    let index = demuxer.frame_count;
    demuxer.frame_count += 1;
    let timestamp_us =
        convert_video_ticks_to_microseconds(index, demuxer.frame_rate_den, demuxer.frame_rate_num)
            .ok_or_else(malformed)?;
    let next_us = convert_video_ticks_to_microseconds(
        index + 1,
        demuxer.frame_rate_den,
        demuxer.frame_rate_num,
    )
    .ok_or_else(malformed)?;
    let is_keyframe = if demuxer.is_theora {
        packet.data.first().is_some_and(|byte| byte & 0x40 == 0)
    } else {
        packet.data.first().is_some_and(|byte| byte & 0x01 == 0)
    };
    return Ok(Some(EncodedVideoPacket {
        data: packet.data.into_boxed_slice(),
        duration_us: u64::try_from(next_us - timestamp_us).ok(),
        is_keyframe,
        timestamp_us,
    }));
}

fn read_u32_be(bytes: &[u8], at: usize) -> u32 {
    return u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
}

/// Registers the Ogg demuxer for `video/ogg`. It selects the first logical stream whose first
/// packet is a VP8 (`OVP80`) or Theora identification header; Theora is reported as codec `theo`,
/// so it decodes only when a caller registers a Theora decoder.
pub fn register_ogg_video_demuxer(registry: &mut VideoCodecRegistry) {
    register_video_demuxer(
        registry,
        "video/ogg",
        Arc::new(|bytes, limits| {
            return open_ogg_demuxer(bytes, limits)
                .map(|demuxer| Box::new(demuxer) as Box<dyn VideoDemuxer>);
        }),
    );
}

impl VideoDemuxer for OggDemuxer {
    fn get_video_track(&self) -> &VideoTrackInfo {
        return get_ogg_video_track(self);
    }

    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure> {
        return read_ogg_video_packet(self);
    }
}
