use flight_audio::AudioBuffer;
use flight_entity::Ref;
use rusty_flac::{DecodeError, Decoder};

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
    let mut decoder = Decoder::new(bytes).map_err(fail_flac_decode)?;
    let info = decoder.streaminfo();
    let channels = info.channels as usize;
    let sample_rate = info.sample_rate;
    validate_decoded_layout(options, channels, sample_rate)?;
    if !(4..=32).contains(&info.bits_per_sample) {
        return Err(create_decode_failure(
            Reason::UnsupportedEncoding,
            "FLAC sample width is outside the supported range of 4 to 32 bits",
        ));
    }
    let declared = usize::try_from(info.total_samples).map_err(|_| decoded_limit())?;
    validate_decoded_sample_count(options, channels, declared)?;

    let mut output = vec![Vec::new(); channels];
    let mut block = Vec::<f32>::new();
    let mut frames = 0usize;
    loop {
        check_decode_watch(watch)?;
        let Some(block_frames) = decoder
            .next_frame_interleaved(&mut block)
            .map_err(fail_flac_decode)?
        else {
            break;
        };
        frames = frames.checked_add(block_frames).ok_or_else(decoded_limit)?;
        validate_decoded_sample_count(options, channels, frames)?;
        if declared != 0 && frames > declared {
            return Err(create_decode_failure(
                Reason::MalformedInput,
                "FLAC contains more frames than STREAMINFO declares",
            ));
        }
        for samples in block.chunks_exact(channels) {
            for (channel, &sample) in output.iter_mut().zip(samples) {
                channel.push(sample);
            }
        }
        block.clear();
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

fn fail_flac_decode(error: DecodeError) -> DecodeFailure {
    return match error {
        DecodeError::Truncated => create_decode_failure(
            Reason::TruncatedInput,
            "FLAC input ends in a metadata block or an audio frame",
        ),
        _ => create_decode_failure(Reason::MalformedInput, "FLAC input could not be decoded"),
    };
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
            return Err(fail_flac_decode(DecodeError::Truncated));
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
        bytes = payload
            .get(length..)
            .ok_or_else(|| fail_flac_decode(DecodeError::Truncated))?;
        if header[0] & 0x80 != 0 {
            return Ok(());
        }
        first = false;
    }
}
