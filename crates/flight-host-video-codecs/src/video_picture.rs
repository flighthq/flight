use std::collections::VecDeque;

use flight_video_codec::{
    VideoChromaSubsampling, VideoColorMatrix, VideoColorRange, VideoPicture, VideoStreamFailure,
    VideoStreamFailureReason, VideoStreamLimits, create_video_stream_failure,
    get_video_picture_plane_lengths,
};

/// Borrowed strided 8-bit planes from a codec, copied into a tightly packed `VideoPicture`.
pub(crate) struct StridedVideoPicture<'a> {
    pub(crate) chroma: VideoChromaSubsampling,
    pub(crate) color_matrix: VideoColorMatrix,
    pub(crate) color_range: VideoColorRange,
    pub(crate) height: usize,
    pub(crate) u: &'a [u8],
    pub(crate) uv_stride: usize,
    pub(crate) v: &'a [u8],
    pub(crate) width: usize,
    pub(crate) y: &'a [u8],
    pub(crate) y_stride: usize,
}

fn copy_strided_plane(
    source: &[u8],
    stride: usize,
    width: usize,
    height: usize,
) -> Result<Box<[u8]>, VideoStreamFailure> {
    let fits = stride >= width
        && height
            .checked_sub(1)
            .and_then(|rows| rows.checked_mul(stride))
            .and_then(|start| start.checked_add(width))
            .is_some_and(|end| end <= source.len());
    if !fits {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "a decoder plane is smaller than its stated size",
        ));
    }
    let mut packed = Vec::with_capacity(width * height);
    for row in 0..height {
        packed.extend_from_slice(&source[row * stride..row * stride + width]);
    }
    return Ok(packed.into_boxed_slice());
}

/// Copies a codec's strided planes after checking the picture against the stream's dimension
/// limit, so an oversized picture is refused before its packed storage is allocated.
pub(crate) fn copy_strided_video_picture(
    source: &StridedVideoPicture<'_>,
    limits: &VideoStreamLimits,
    timestamp_us: i64,
    duration_us: Option<u64>,
) -> Result<VideoPicture, VideoStreamFailure> {
    if source.width == 0 || source.height == 0 {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::MalformedInput,
            "a decoded video picture has no pixels",
        ));
    }
    if source.width > limits.max_width || source.height > limits.max_height {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a decoded video picture exceeds the stream's dimension limit",
        ));
    }
    let Some((_, chroma_length)) =
        get_video_picture_plane_lengths(source.width, source.height, source.chroma)
    else {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "decoded video picture storage overflows",
        ));
    };
    let y = copy_strided_plane(source.y, source.y_stride, source.width, source.height)?;
    let (u, v) = if chroma_length == 0 {
        (Box::default(), Box::default())
    } else {
        let chroma_width = match source.chroma {
            VideoChromaSubsampling::Yuv444 => source.width,
            _ => source.width.div_ceil(2),
        };
        let chroma_height = chroma_length / chroma_width;
        (
            copy_strided_plane(source.u, source.uv_stride, chroma_width, chroma_height)?,
            copy_strided_plane(source.v, source.uv_stride, chroma_width, chroma_height)?,
        )
    };
    return Ok(VideoPicture {
        chroma: source.chroma,
        color_matrix: source.color_matrix,
        color_range: source.color_range,
        duration_us,
        height: source.height,
        timestamp_us,
        u,
        v,
        width: source.width,
        y,
    });
}

/// Queues a decoded picture, refusing once the stream's pending-picture limit is reached.
pub(crate) fn push_pending_video_picture(
    pending: &mut VecDeque<VideoPicture>,
    limits: &VideoStreamLimits,
    picture: VideoPicture,
) -> Result<(), VideoStreamFailure> {
    if pending.len() >= limits.max_pending_pictures {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "the decoder holds more pictures than the stream's pending limit",
        ));
    }
    pending.push_back(picture);
    return Ok(());
}
