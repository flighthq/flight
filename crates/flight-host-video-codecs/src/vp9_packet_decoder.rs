use std::collections::VecDeque;
use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_VP9, VideoChromaSubsampling, VideoCodecRegistry,
    VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture, VideoStreamFailure,
    VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo, create_video_stream_failure,
    register_video_packet_decoder,
};
use vp9dec::{Decoder, DecoderLimits, PlaneData};

use crate::video_picture::{
    StridedVideoPicture, copy_strided_video_picture, push_pending_video_picture,
};

struct Vp9PacketDecoder {
    decoder: Decoder,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
}

fn create_vp9_packet_decoder(
    _track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Vp9PacketDecoder {
    let max_width = u32::try_from(limits.max_width).unwrap_or(u32::MAX);
    let max_height = u32::try_from(limits.max_height).unwrap_or(u32::MAX);
    let decoder = Decoder::with_limits(DecoderLimits {
        max_luma_samples: u64::from(max_width) * u64::from(max_height),
        max_height,
        max_width,
    });
    return Vp9PacketDecoder {
        decoder,
        limits: limits.clone(),
        pending: VecDeque::new(),
    };
}

// VP9 has no reorder delay: every shown frame was queued by the packet that carried it.
fn finish_vp9_video_packets(_decoder: &mut Vp9PacketDecoder) -> Result<(), VideoStreamFailure> {
    return Ok(());
}

fn receive_vp9_video_picture(
    decoder: &mut Vp9PacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    return Ok(decoder.pending.pop_front());
}

/// Registers the pure-Rust VP9 decoder for codec `vp09`. Profile 0 and 1 8-bit streams decode in
/// 4:2:0, 4:2:2 and 4:4:4; 10- and 12-bit and 4:4:0 pictures are refused as unsupported pixel
/// formats. Every shown frame of a superframe takes its packet's time.
pub fn register_vp9_video_packet_decoder(registry: &mut VideoCodecRegistry) {
    register_video_packet_decoder(
        registry,
        VIDEO_CODEC_VP9,
        Arc::new(|track, limits| {
            return Ok(
                Box::new(create_vp9_packet_decoder(track, limits)) as Box<dyn VideoPacketDecoder>
            );
        }),
    );
}

fn send_vp9_video_packet(
    decoder: &mut Vp9PacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    let decoded = decoder.decoder.decode_frame(&packet.data).map_err(|_| {
        create_video_stream_failure(
            VideoStreamFailureReason::MalformedInput,
            "the VP9 decoder rejected a packet",
        )
    })?;
    for frame in decoded.into_iter().filter_map(|decoded| decoded.frame) {
        let chroma = match (frame.subsampling_x, frame.subsampling_y) {
            (1, 1) => VideoChromaSubsampling::Yuv420,
            (1, 0) => VideoChromaSubsampling::Yuv422,
            (0, 0) => VideoChromaSubsampling::Yuv444,
            _ => return Err(unsupported_pixel_format()),
        };
        let (PlaneData::U8(y), PlaneData::U8(u), PlaneData::U8(v)) = (&frame.y, &frame.u, &frame.v)
        else {
            return Err(unsupported_pixel_format());
        };
        let width = frame.width as usize;
        let chroma_width = (width + frame.subsampling_x as usize) >> frame.subsampling_x;
        let picture = copy_strided_video_picture(
            &StridedVideoPicture {
                chroma,
                color_matrix: VideoColorMatrix::Bt601,
                color_range: VideoColorRange::Limited,
                height: frame.height as usize,
                u,
                uv_stride: chroma_width,
                v,
                width,
                y,
                y_stride: width,
            },
            &decoder.limits,
            packet.timestamp_us,
            packet.duration_us,
        )?;
        push_pending_video_picture(&mut decoder.pending, &decoder.limits, picture)?;
    }
    return Ok(());
}

fn unsupported_pixel_format() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::UnsupportedPixelFormat,
        "the VP9 picture is not 8-bit 4:2:0, 4:2:2 or 4:4:4",
    );
}

impl VideoPacketDecoder for Vp9PacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_vp9_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_vp9_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_vp9_video_packet(self, packet);
    }
}
