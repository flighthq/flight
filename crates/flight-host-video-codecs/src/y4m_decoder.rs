use flight_video_codec::{DecodedVideo, DecodedVideoFrame};

use crate::decoded_video::{
    DecodeFailure, DecodeWatch, check_decode_watch, create_decode_failure,
    validate_frame_allocation,
};
use crate::types::{VideoCodecsHostDecodeExplanationReason, VideoCodecsHostOptions};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Y4mChroma {
    C420Jpeg,
    C444,
}

fn clamp_u8(value: i32) -> u8 {
    return value.clamp(0, 255) as u8;
}

fn convert_yuv_to_rgb(y: u8, u: u8, v: u8) -> [u8; 3] {
    let c = i32::from(y) - 16;
    let d = i32::from(u) - 128;
    let e = i32::from(v) - 128;
    let red = (298 * c + 409 * e + 128) >> 8;
    let green = (298 * c - 100 * d - 208 * e + 128) >> 8;
    let blue = (298 * c + 516 * d + 128) >> 8;
    return [clamp_u8(red), clamp_u8(green), clamp_u8(blue)];
}

pub(crate) fn decode_y4m(
    options: &VideoCodecsHostOptions,
    bytes: &[u8],
    watch: &DecodeWatch<'_>,
) -> Result<DecodedVideo, DecodeFailure> {
    check_decode_watch(watch)?;
    let (header, mut cursor) = read_line(bytes, 0, options.max_header_bytes)?;
    let header = std::str::from_utf8(strip_carriage_return(header)).map_err(|_| {
        create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::MalformedInput,
            "Y4M header is not ASCII",
        )
    })?;
    let mut tokens = header.split_ascii_whitespace();
    if tokens.next() != Some("YUV4MPEG2") {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::MalformedInput,
            "Y4M signature is missing",
        ));
    }
    let mut width = None;
    let mut height = None;
    let mut frame_rate = None;
    let mut chroma = Y4mChroma::C420Jpeg;
    for token in tokens {
        match token.as_bytes().first().copied() {
            Some(b'W') => width = parse_usize(&token[1..]),
            Some(b'H') => height = parse_usize(&token[1..]),
            Some(b'F') => frame_rate = parse_ratio(&token[1..]),
            Some(b'I') if token != "Ip" => {
                return Err(create_decode_failure(
                    VideoCodecsHostDecodeExplanationReason::UnsupportedInterlace,
                    "Y4M interlaced frames are not supported",
                ));
            }
            Some(b'C') => {
                chroma = match token {
                    "C444" => Y4mChroma::C444,
                    "C420jpeg" => Y4mChroma::C420Jpeg,
                    _ => {
                        return Err(create_decode_failure(
                            VideoCodecsHostDecodeExplanationReason::UnsupportedChroma,
                            "Y4M chroma mode is not supported",
                        ));
                    }
                };
            }
            _ => {}
        }
    }
    let Some(width) = width else {
        return invalid_dimensions();
    };
    let Some(height) = height else {
        return invalid_dimensions();
    };
    let Some((frame_rate_num, frame_rate_den)) = frame_rate else {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::InvalidFrameRate,
            "Y4M frame rate must be a positive integer ratio",
        ));
    };
    validate_frame_allocation(options, width, height, 1)?;
    if chroma == Y4mChroma::C420Jpeg && (!width.is_multiple_of(2) || !height.is_multiple_of(2)) {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::UnsupportedChroma,
            "Y4M C420jpeg requires even dimensions in this provider",
        ));
    }

    let y_length = width.checked_mul(height).ok_or_else(resource_limit)?;
    let chroma_length = match chroma {
        Y4mChroma::C444 => y_length,
        Y4mChroma::C420Jpeg => width
            .checked_div(2)
            .and_then(|value| value.checked_mul(height / 2))
            .ok_or_else(resource_limit)?,
    };
    let encoded_frame_length = y_length
        .checked_add(chroma_length.checked_mul(2).ok_or_else(resource_limit)?)
        .ok_or_else(resource_limit)?;
    let mut frames = Vec::new();
    while cursor < bytes.len() {
        check_decode_watch(watch)?;
        let (frame_header, next) = read_line(bytes, cursor, options.max_header_bytes)?;
        let frame_header = strip_carriage_return(frame_header);
        if frame_header != b"FRAME" && !frame_header.starts_with(b"FRAME ") {
            return Err(create_decode_failure(
                VideoCodecsHostDecodeExplanationReason::MalformedInput,
                "Y4M frame header is malformed",
            ));
        }
        cursor = next;
        let end = cursor
            .checked_add(encoded_frame_length)
            .ok_or_else(resource_limit)?;
        if end > bytes.len() {
            return Err(create_decode_failure(
                VideoCodecsHostDecodeExplanationReason::TruncatedInput,
                "Y4M frame data is truncated",
            ));
        }
        let frame_count = frames.len() + 1;
        let rgba_length = validate_frame_allocation(options, width, height, frame_count)?;
        let y = &bytes[cursor..cursor + y_length];
        let u = &bytes[cursor + y_length..cursor + y_length + chroma_length];
        let v = &bytes[cursor + y_length + chroma_length..end];
        let mut rgba = Vec::with_capacity(rgba_length);
        for row in 0..height {
            for column in 0..width {
                let y_index = row * width + column;
                let chroma_index = match chroma {
                    Y4mChroma::C444 => y_index,
                    Y4mChroma::C420Jpeg => row / 2 * (width / 2) + column / 2,
                };
                let [red, green, blue] =
                    convert_yuv_to_rgb(y[y_index], u[chroma_index], v[chroma_index]);
                rgba.extend_from_slice(&[red, green, blue, 255]);
            }
        }
        frames.push(DecodedVideoFrame {
            data: rgba.into_boxed_slice(),
        });
        cursor = end;
    }
    if frames.is_empty() {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::NoVideoFrames,
            "Y4M input contains no video frames",
        ));
    }
    return Ok(DecodedVideo {
        frame_rate_den,
        frame_rate_num,
        frames: frames.into_boxed_slice(),
        height,
        width,
    });
}

fn invalid_dimensions<T>() -> Result<T, DecodeFailure> {
    return Err(create_decode_failure(
        VideoCodecsHostDecodeExplanationReason::InvalidDimensions,
        "Y4M dimensions must be positive integers",
    ));
}

fn parse_ratio(value: &str) -> Option<(u32, u32)> {
    let (numerator, denominator) = value.split_once(':')?;
    let numerator = numerator.parse::<u32>().ok()?;
    let denominator = denominator.parse::<u32>().ok()?;
    return (numerator > 0 && denominator > 0).then_some((numerator, denominator));
}

fn parse_usize(value: &str) -> Option<usize> {
    return value.parse::<usize>().ok().filter(|value| *value > 0);
}

fn read_line(
    bytes: &[u8],
    start: usize,
    max_length: usize,
) -> Result<(&[u8], usize), DecodeFailure> {
    let remainder = bytes.get(start..).ok_or_else(resource_limit)?;
    let Some(relative_end) = remainder.iter().position(|byte| *byte == b'\n') else {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::TruncatedInput,
            "Y4M header is not newline terminated",
        ));
    };
    if relative_end > max_length {
        return Err(resource_limit());
    }
    let end = start + relative_end;
    return Ok((&bytes[start..end], end + 1));
}

fn resource_limit() -> DecodeFailure {
    return create_decode_failure(
        VideoCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
        "Y4M metadata or storage exceeds the host limit",
    );
}

fn strip_carriage_return(value: &[u8]) -> &[u8] {
    return value.strip_suffix(b"\r").unwrap_or(value);
}
