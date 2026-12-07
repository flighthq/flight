use flight_audio::AudioBuffer;
use flight_entity::Ref;
use nanomp3::{Error, Options, SliceReader};

use crate::decoded_audio::{
    DecodeFailure, DecodeWatch, check_decode_watch, create_decode_failure,
    create_decoded_audio_buffer, no_audio_frames, validate_decoded_layout,
    validate_decoded_sample_count,
};
use crate::types::{AudioCodecsHostDecodeExplanationReason, AudioCodecsHostOptions};

/// Decodes an MPEG Layer III stream, skipping ID3 and APE tags and trimming the encoder delay and
/// padding a LAME tag records. Storage grows by one decoded frame at a time, each checked against the
/// host limits first, so a declared stream length is never trusted.
pub(crate) fn decode_mp3(
    options: &AudioCodecsHostOptions,
    bytes: &[u8],
    watch: &DecodeWatch<'_>,
) -> Result<Ref<AudioBuffer>, DecodeFailure> {
    // Scanning ahead would only find the length, without a chance to stop for dispose or abort.
    let mut reader = SliceReader::<f32>::with_options(bytes, Options::default().skip_scan(true));
    let Some(channels) = reader.channels() else {
        return Err(create_decode_failure(
            AudioCodecsHostDecodeExplanationReason::MalformedInput,
            "input holds no MPEG Layer III frames",
        ));
    };
    let channels = channels as usize;
    let sample_rate = reader.sample_rate();
    validate_decoded_layout(options, channels, sample_rate)?;
    let mut planar: Vec<Vec<f32>> = vec![Vec::new(); channels];
    loop {
        check_decode_watch(watch)?;
        let Some(samples) = reader.read_frame().map_err(map_mp3_error)? else {
            break;
        };
        validate_decoded_sample_count(
            options,
            channels,
            planar[0].len() + samples.len() / channels,
        )?;
        for frame in samples.chunks_exact(channels) {
            for (channel, sample) in planar.iter_mut().zip(frame) {
                channel.push(*sample);
            }
        }
    }
    if planar[0].is_empty() {
        return Err(no_audio_frames());
    }
    return Ok(create_decoded_audio_buffer(sample_rate, planar));
}

fn map_mp3_error(error: Error) -> DecodeFailure {
    return match error {
        Error::FormatChanged => create_decode_failure(
            AudioCodecsHostDecodeExplanationReason::UnsupportedEncoding,
            "the MP3 stream changes its sample rate or channel count",
        ),
        _ => create_decode_failure(
            AudioCodecsHostDecodeExplanationReason::MalformedInput,
            "input is not a well-formed MP3 stream",
        ),
    };
}
