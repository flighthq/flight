use std::collections::VecDeque;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
use std::sync::Arc;

use flight_video_codec::{
    EncodedVideoPacket, VIDEO_CODEC_AV1, VideoChromaSubsampling, VideoCodecRegistry,
    VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture, VideoStreamFailure,
    VideoStreamFailureReason, VideoStreamLimits, VideoTrackInfo, create_video_stream_failure,
    register_video_packet_decoder,
};
use rav1d::include::dav1d::data::Dav1dData;
use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dSettings};
use rav1d::include::dav1d::headers::{
    DAV1D_MC_BT709, DAV1D_PIXEL_LAYOUT_I400, DAV1D_PIXEL_LAYOUT_I420, DAV1D_PIXEL_LAYOUT_I422,
    DAV1D_PIXEL_LAYOUT_I444,
};
use rav1d::include::dav1d::picture::Dav1dPicture;
use rav1d::src::lib::{
    dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_get_picture,
    dav1d_open, dav1d_picture_unref, dav1d_send_data,
};

use crate::video_picture::{
    StridedVideoPicture, copy_strided_video_picture, push_pending_video_picture,
};

struct Av1PacketDecoder {
    context: Dav1dContext,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
}

fn create_av1_packet_decoder(
    _track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Result<Av1PacketDecoder, VideoStreamFailure> {
    let mut settings = MaybeUninit::<Dav1dSettings>::uninit();
    let mut context: Option<Dav1dContext> = None;
    // SAFETY: `dav1d_default_settings` fully writes the settings before they are read, and
    // `dav1d_open` writes the context slot it is given.
    let result = unsafe {
        dav1d_default_settings(NonNull::new_unchecked(settings.as_mut_ptr()));
        let settings = settings.assume_init_mut();
        settings.n_threads = 1;
        settings.max_frame_delay = 1;
        settings.apply_grain = 1;
        let pixels = (limits.max_width as u64).saturating_mul(limits.max_height as u64);
        settings.frame_size_limit = u32::try_from(pixels).unwrap_or(u32::MAX);
        dav1d_open(
            Some(NonNull::from(&mut context)),
            Some(NonNull::from(settings)),
        )
    };
    let Some(context) = context.filter(|_| result.0 == 0) else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "the AV1 decoder could not be opened",
        ));
    };
    return Ok(Av1PacketDecoder {
        context,
        limits: limits.clone(),
        pending: VecDeque::new(),
    });
}

fn close_av1_packet_decoder(decoder: &mut Av1PacketDecoder) {
    let mut context = Some(decoder.context);
    // SAFETY: the context was opened by `dav1d_open` and is closed exactly once.
    unsafe { dav1d_close(Some(NonNull::from(&mut context))) };
}

fn copy_av1_picture(
    picture: &Dav1dPicture,
    limits: &VideoStreamLimits,
) -> Result<VideoPicture, VideoStreamFailure> {
    if picture.p.bpc != 8 {
        return Err(unsupported_pixel_format());
    }
    let chroma = match picture.p.layout {
        DAV1D_PIXEL_LAYOUT_I400 => VideoChromaSubsampling::Yuv400,
        DAV1D_PIXEL_LAYOUT_I420 => VideoChromaSubsampling::Yuv420,
        DAV1D_PIXEL_LAYOUT_I422 => VideoChromaSubsampling::Yuv422,
        DAV1D_PIXEL_LAYOUT_I444 => VideoChromaSubsampling::Yuv444,
        _ => return Err(unsupported_pixel_format()),
    };
    let width = usize::try_from(picture.p.w).map_err(|_| decoder_failed())?;
    let height = usize::try_from(picture.p.h).map_err(|_| decoder_failed())?;
    if width == 0 || height == 0 || width > limits.max_width || height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a decoded AV1 picture exceeds the stream's dimension limit",
        ));
    }
    let y_stride = usize::try_from(picture.stride[0]).map_err(|_| decoder_failed())?;
    let uv_stride = usize::try_from(picture.stride[1]).map_err(|_| decoder_failed())?;
    let chroma_height = match chroma {
        VideoChromaSubsampling::Yuv420 => height.div_ceil(2),
        VideoChromaSubsampling::Yuv400 => 0,
        _ => height,
    };
    let plane = |index: usize, stride: usize, rows: usize| -> Result<&[u8], VideoStreamFailure> {
        if rows == 0 {
            return Ok(&[]);
        }
        let data = picture.data[index].ok_or_else(decoder_failed)?;
        // SAFETY: rav1d allocates each plane as `stride * rows` bytes of the picture it still
        // references; the borrow ends before the picture is released.
        return Ok(unsafe {
            std::slice::from_raw_parts(data.as_ptr() as *const u8, stride * rows)
        });
    };
    let y = plane(0, y_stride, height)?;
    let u = plane(1, uv_stride, chroma_height)?;
    let v = plane(2, uv_stride, chroma_height)?;
    // SAFETY: an output picture carries the sequence header it was decoded with.
    let sequence = picture.seq_hdr.map(|header| unsafe { header.as_ref() });
    let color_matrix = match sequence.map(|header| header.mtrx) {
        Some(DAV1D_MC_BT709) => VideoColorMatrix::Bt709,
        _ => VideoColorMatrix::Bt601,
    };
    let color_range = match sequence.map(|header| header.color_range) {
        Some(1) => VideoColorRange::Full,
        _ => VideoColorRange::Limited,
    };
    let duration_us = u64::try_from(picture.m.duration)
        .ok()
        .filter(|value| *value > 0);
    return copy_strided_video_picture(
        &StridedVideoPicture {
            chroma,
            color_matrix,
            color_range,
            height,
            u,
            uv_stride,
            v,
            width,
            y,
            y_stride,
        },
        limits,
        picture.m.timestamp,
        duration_us,
    );
}

fn decoder_failed() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::DecoderFailed,
        "the AV1 decoder returned an inconsistent picture",
    );
}

// Moves every picture rav1d has ready into the pending queue. Returns once rav1d reports none.
fn drain_av1_pictures(decoder: &mut Av1PacketDecoder) -> Result<(), VideoStreamFailure> {
    loop {
        let mut picture = Dav1dPicture::default();
        // SAFETY: the context is open and `picture` is a valid output slot.
        let result =
            unsafe { dav1d_get_picture(Some(decoder.context), Some(NonNull::from(&mut picture))) };
        if result.0 == DAV1D_EAGAIN {
            return Ok(());
        }
        if result.0 != 0 {
            return Err(malformed());
        }
        let copied = copy_av1_picture(&picture, &decoder.limits);
        // SAFETY: the picture was returned by `dav1d_get_picture` and is released exactly once.
        unsafe { dav1d_picture_unref(Some(NonNull::from(&mut picture))) };
        push_pending_video_picture(&mut decoder.pending, &decoder.limits, copied?)?;
    }
}

fn finish_av1_video_packets(decoder: &mut Av1PacketDecoder) -> Result<(), VideoStreamFailure> {
    return drain_av1_pictures(decoder);
}

fn malformed() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::MalformedInput,
        "the AV1 decoder rejected the stream",
    );
}

fn receive_av1_video_picture(
    decoder: &mut Av1PacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    return Ok(decoder.pending.pop_front());
}

/// Registers the rav1d AV1 decoder for codec `av01`: single-threaded, one frame of delay, film
/// grain applied, and frames above the stream's dimension limit refused by the decoder itself.
/// 8-bit 4:0:0, 4:2:0, 4:2:2 and 4:4:4 pictures decode; higher bit depths are refused as
/// unsupported pixel formats.
pub fn register_av1_video_packet_decoder(registry: &mut VideoCodecRegistry) {
    register_video_packet_decoder(
        registry,
        VIDEO_CODEC_AV1,
        Arc::new(|track, limits| {
            return create_av1_packet_decoder(track, limits)
                .map(|decoder| Box::new(decoder) as Box<dyn VideoPacketDecoder>);
        }),
    );
}

// Copies the packet into rav1d-owned data, then alternates sending and draining until rav1d
// has consumed every byte.
fn send_av1_video_packet(
    decoder: &mut Av1PacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    if packet.data.is_empty() {
        return Ok(());
    }
    let mut data = Dav1dData::default();
    // SAFETY: `dav1d_data_create` allocates `len` writable bytes owned by `data`.
    let target = unsafe { dav1d_data_create(Some(NonNull::from(&mut data)), packet.data.len()) };
    if target.is_null() {
        return Err(decoder_failed());
    }
    // SAFETY: `target` points at `packet.data.len()` freshly allocated bytes.
    unsafe { std::ptr::copy_nonoverlapping(packet.data.as_ptr(), target, packet.data.len()) };
    data.m.timestamp = packet.timestamp_us;
    data.m.duration = packet
        .duration_us
        .and_then(|value| i64::try_from(value).ok())
        .unwrap_or(0);
    let outcome = loop {
        let remaining = data.sz;
        let pending = decoder.pending.len();
        // SAFETY: the context is open and `data` is rav1d-owned input.
        let result =
            unsafe { dav1d_send_data(Some(decoder.context), Some(NonNull::from(&mut data))) };
        if result.0 != 0 && result.0 != DAV1D_EAGAIN {
            break Err(malformed());
        }
        if let Err(failure) = drain_av1_pictures(decoder) {
            break Err(failure);
        }
        if data.sz == 0 {
            break Ok(());
        }
        if data.sz == remaining && decoder.pending.len() == pending {
            break Err(decoder_failed());
        }
    };
    if data.sz != 0 {
        // SAFETY: unconsumed input is released exactly once.
        unsafe { dav1d_data_unref(Some(NonNull::from(&mut data))) };
    }
    return outcome;
}

fn unsupported_pixel_format() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::UnsupportedPixelFormat,
        "the AV1 picture is not 8-bit 4:0:0, 4:2:0, 4:2:2 or 4:4:4",
    );
}

// The context is an owned reference-counted handle whose state sits behind rav1d's own lock; this
// decoder is its only user, so moving it between threads is sound.
unsafe impl Send for Av1PacketDecoder {}

// rav1d reports `-EAGAIN` when it needs its output drained before taking more input, or has no
// picture ready.
const DAV1D_EAGAIN: i32 = -11;

impl Drop for Av1PacketDecoder {
    fn drop(&mut self) {
        return close_av1_packet_decoder(self);
    }
}

impl VideoPacketDecoder for Av1PacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_av1_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_av1_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_av1_video_packet(self, packet);
    }
}
