use std::collections::VecDeque;
use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_VP8, VideoChromaSubsampling, VideoCodecRegistry,
    VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture, VideoStreamFailure,
    VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo, create_video_stream_failure,
    register_video_packet_decoder,
};

use crate::video_picture::{
    StridedVideoPicture, copy_strided_video_picture, push_pending_video_picture,
};

struct Vp8PacketDecoder {
    decoder: vp8_decoder::Decoder,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
}

fn create_vp8_packet_decoder(
    _track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Vp8PacketDecoder {
    let mut decoder = vp8_decoder::Decoder::new();
    let max_pixels = (limits.max_width as u64).saturating_mul(limits.max_height as u64);
    decoder.set_max_pixels(max_pixels);
    return Vp8PacketDecoder {
        decoder,
        limits: limits.clone(),
        pending: VecDeque::new(),
    };
}

// VP8 has no reorder delay: every shown frame was queued by the packet that carried it.
fn finish_vp8_video_packets(_decoder: &mut Vp8PacketDecoder) -> Result<(), VideoStreamFailure> {
    return Ok(());
}

fn receive_vp8_video_picture(
    decoder: &mut Vp8PacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    return Ok(decoder.pending.pop_front());
}

/// Registers the pure-Rust VP8 decoder for codec `vp08`. Frames are 4:2:0 BT.601 limited range;
/// a frame that is decoded but not shown yields no picture.
pub fn register_vp8_video_packet_decoder(registry: &mut VideoCodecRegistry) {
    register_video_packet_decoder(
        registry,
        VIDEO_CODEC_VP8,
        Arc::new(|track, limits| {
            return Ok(
                Box::new(create_vp8_packet_decoder(track, limits)) as Box<dyn VideoPacketDecoder>
            );
        }),
    );
}

fn send_vp8_video_packet(
    decoder: &mut Vp8PacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    let decoded = decoder.decoder.decode(&packet.data).map_err(|_| {
        create_video_stream_failure(
            VideoStreamFailureReason::MalformedInput,
            "the VP8 decoder rejected a packet",
        )
    })?;
    let Some(frame) = decoded else {
        return Ok(());
    };
    let picture = copy_strided_video_picture(
        &StridedVideoPicture {
            chroma: VideoChromaSubsampling::Yuv420,
            color_matrix: VideoColorMatrix::Bt601,
            color_range: VideoColorRange::Limited,
            height: frame.height as usize,
            u: frame.u,
            uv_stride: frame.uv_stride,
            v: frame.v,
            width: frame.width as usize,
            y: frame.y,
            y_stride: frame.y_stride,
        },
        &decoder.limits,
        packet.timestamp_us,
        packet.duration_us,
    )?;
    return push_pending_video_picture(&mut decoder.pending, &decoder.limits, picture);
}

impl VideoPacketDecoder for Vp8PacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_vp8_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_vp8_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_vp8_video_packet(self, packet);
    }
}
