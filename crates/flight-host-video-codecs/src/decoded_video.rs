use std::sync::atomic::Ordering;

use flight_stream::{AbortSignal, is_abort_signal_aborted};

use crate::types::{
    VideoCodecsHostDecodeExplanationReason, VideoCodecsHostOptions, VideoCodecsHostState,
};

pub(crate) struct DecodeFailure {
    pub(crate) message: &'static str,
    pub(crate) reason: VideoCodecsHostDecodeExplanationReason,
}

pub(crate) struct DecodeWatch<'a> {
    pub(crate) signal: Option<&'a AbortSignal>,
    pub(crate) state: &'a VideoCodecsHostState,
}

pub(crate) fn create_decode_failure(
    reason: VideoCodecsHostDecodeExplanationReason,
    message: &'static str,
) -> DecodeFailure {
    return DecodeFailure { message, reason };
}

pub(crate) fn check_decode_watch(watch: &DecodeWatch<'_>) -> Result<(), DecodeFailure> {
    if !watch.state.alive.load(Ordering::Acquire) {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::Disposed,
            "video-codecs host has been disposed",
        ));
    }
    if watch.signal.is_some_and(is_abort_signal_aborted) {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::Aborted,
            "the abort signal fired before the decode completed",
        ));
    }
    return Ok(());
}

pub(crate) fn validate_frame_allocation(
    options: &VideoCodecsHostOptions,
    width: usize,
    height: usize,
    next_frame_count: usize,
) -> Result<usize, DecodeFailure> {
    if width == 0 || height == 0 {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::InvalidDimensions,
            "Y4M dimensions must be positive",
        ));
    }
    if width > options.max_width || height > options.max_height {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
            "Y4M dimensions exceed the host limit",
        ));
    }
    if next_frame_count > options.max_frames {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
            "Y4M frame count exceeds the host limit",
        ));
    }
    let frame_bytes = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| {
            create_decode_failure(
                VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
                "Y4M frame dimensions overflow decoded storage",
            )
        })?;
    let total_bytes = frame_bytes.checked_mul(next_frame_count).ok_or_else(|| {
        create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
            "Y4M decoded storage size overflows",
        )
    })?;
    if total_bytes > options.max_decoded_bytes {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
            "Y4M decoded bytes exceed the host limit",
        ));
    }
    return Ok(frame_bytes);
}
