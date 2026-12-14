use flac_codec::Error as FlacError;
use flac_codec::decode::FlacSampleReader;
use flight_audio::AudioBuffer;
use flight_entity::Ref;

use crate::decoded_audio::{
    DecodeFailure, DecodeWatch, check_decode_watch, create_decode_failure,
    create_decoded_audio_buffer, no_audio_frames, validate_decoded_layout,
    validate_decoded_sample_count,
};
use crate::types::{AudioCodecsHostDecodeExplanationReason as Reason, AudioCodecsHostOptions};

pub(crate) fn decode_flac(
    options: &AudioCodecsHostOptions,
    bytes: &[u8],
    watch: &DecodeWatch<'_>,
) -> Result<Ref<AudioBuffer>, DecodeFailure> {
    validate_flac_metadata(bytes, watch)?;
    let mut remaining = bytes;
    let mut reader = FlacSampleReader::new(&mut remaining).map_err(fail_flac_decode)?;
    let info = reader.metadata().streaminfo();
    let channels = usize::from(info.channels.get());
    let sample_rate = info.sample_rate;
    let bits_per_sample = u32::from(info.bits_per_sample);
    validate_decoded_layout(options, channels, sample_rate)?;
    if !(4..=32).contains(&bits_per_sample) {
        return Err(create_decode_failure(
            Reason::UnsupportedEncoding,
            "FLAC sample width is outside the supported range of 4 to 32 bits",
        ));
    }
    let declared = match info.total_samples {
        Some(total) => usize::try_from(total.get()).map_err(|_| decoded_limit())?,
        None => 0,
    };
    validate_decoded_sample_count(options, channels, declared)?;

    // Integer PCM maps to [-1, 1) by the full-scale value 2^(bits - 1), a power of two, so the
    // scale itself adds no rounding.
    let scale = 1.0 / (1u64 << (bits_per_sample - 1)) as f32;
    let mut output = vec![Vec::new(); channels];
    let mut frames = 0usize;
    loop {
        check_decode_watch(watch)?;
        let block = reader.fill_buf().map_err(fail_flac_decode)?;
        if block.is_empty() {
            break;
        }
        let block_len = block.len();
        let block_frames = block_len / channels;
        frames = frames.checked_add(block_frames).ok_or_else(decoded_limit)?;
        validate_decoded_sample_count(options, channels, frames)?;
        for samples in block.chunks_exact(channels) {
            for (channel, &sample) in output.iter_mut().zip(samples) {
                channel.push(sample as f32 * scale);
            }
        }
        reader.consume(block_len);
    }
    drop(reader);
    if declared != 0 && starts_with_flac_frame(remaining) {
        return Err(create_decode_failure(
            Reason::MalformedInput,
            "FLAC contains more frames than STREAMINFO declares",
        ));
    }
    if frames < declared {
        return Err(create_decode_failure(
            Reason::TruncatedInput,
            "FLAC ended before the frame count declared in STREAMINFO",
        ));
    }
    if frames == 0 {
        return Err(no_audio_frames());
    }
    return Ok(create_decoded_audio_buffer(sample_rate, output));
}

fn decoded_limit() -> DecodeFailure {
    return create_decode_failure(
        Reason::ResourceLimitExceeded,
        "the FLAC frame count exceeds the host limit",
    );
}

fn fail_flac_decode(error: FlacError) -> DecodeFailure {
    return match error {
        FlacError::Io(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
            truncated_flac()
        }
        _ => create_decode_failure(Reason::MalformedInput, "FLAC input could not be decoded"),
    };
}

// The 14-bit frame sync code (0b11111111_111110) followed by its reserved zero bit.
fn starts_with_flac_frame(bytes: &[u8]) -> bool {
    return matches!(bytes, [0xff, second, ..] if second & 0xfe == 0xf8);
}

fn truncated_flac() -> DecodeFailure {
    return create_decode_failure(
        Reason::TruncatedInput,
        "FLAC input ends in a metadata block or an audio frame",
    );
}

fn validate_flac_metadata(bytes: &[u8], watch: &DecodeWatch<'_>) -> Result<(), DecodeFailure> {
    let Some(mut bytes) = bytes.strip_prefix(b"fLaC") else {
        return Err(create_decode_failure(
            Reason::MalformedInput,
            "FLAC signature is missing",
        ));
    };
    let mut first = true;
    loop {
        check_decode_watch(watch)?;
        let Some((header, payload)) = bytes.split_first_chunk::<4>() else {
            return Err(truncated_flac());
        };
        let block_type = header[0] & 0x7f;
        let length = u32::from_be_bytes([0, header[1], header[2], header[3]]) as usize;
        if (first && (block_type != 0 || length != 34))
            || (!first && block_type == 0)
            || block_type == 127
        {
            return Err(create_decode_failure(
                Reason::MalformedInput,
                "invalid FLAC metadata block",
            ));
        }
        bytes = payload.get(length..).ok_or_else(truncated_flac)?;
        if header[0] & 0x80 != 0 {
            return Ok(());
        }
        first = false;
    }
}
