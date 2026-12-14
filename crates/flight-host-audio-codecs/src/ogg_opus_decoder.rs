use std::io::ErrorKind;

use flight_audio::AudioBuffer;
use flight_entity::Ref;
use opus_pure::{
    ChannelLayout, Error, MAX_PACKET_SAMPLES, OggOpusReader, OggPacket, OpusMSDecoder, Trim,
};

use crate::decoded_audio::{
    DecodeFailure, DecodeWatch, check_decode_watch, create_decode_failure,
    create_decoded_audio_buffer, no_audio_frames, validate_decoded_layout,
    validate_decoded_sample_count,
};
use crate::types::{AudioCodecsHostDecodeExplanationReason as Reason, AudioCodecsHostOptions};

const SAMPLE_RATE: u32 = 48_000;

pub(crate) fn decode_ogg_opus(
    options: &AudioCodecsHostOptions,
    bytes: &[u8],
    watch: &DecodeWatch<'_>,
) -> Result<Ref<AudioBuffer>, DecodeFailure> {
    let mut reader = OggOpusReader::new(bytes).map_err(fail_opus_decode)?;
    let head = reader.head();
    let channels = usize::from(head.channel_count);
    validate_decoded_layout(options, channels, SAMPLE_RATE)?;
    let layout = ChannelLayout::surround(channels, head.mapping_family)
        .map_err(|_| unsupported_opus_layout())?;
    if layout.nb_streams != usize::from(head.stream_count)
        || layout.nb_coupled_streams != usize::from(head.coupled_count)
        || (head.mapping_family != 0 && layout.mapping != head.channel_mapping)
    {
        return Err(unsupported_opus_layout());
    }

    let mut decoder = OpusMSDecoder::new(SAMPLE_RATE as i32, channels, head.mapping_family)
        .map_err(fail_opus_decode)?;
    for stream in decoder.streams_mut() {
        stream.gain_q8 = i32::from(head.output_gain_q8);
    }
    let mut trim = Trim::new(head, SAMPLE_RATE as i32, channels).map_err(fail_opus_decode)?;
    let mut output = vec![Vec::new(); channels];
    let mut block = vec![0.0; MAX_PACKET_SAMPLES * channels];
    let mut packet = OggPacket::default();
    loop {
        check_decode_watch(watch)?;
        if !reader
            .read_packet_into(&mut packet)
            .map_err(fail_opus_decode)?
        {
            break;
        }
        let samples = decoder
            .decode(&packet.data, MAX_PACKET_SAMPLES, &mut block)
            .map_err(fail_opus_decode)?;
        let audible = trim.keep(&packet, &block[..samples * channels]);
        let frames = usize::try_from(trim.samples_emitted()).map_err(|_| {
            create_decode_failure(
                Reason::ResourceLimitExceeded,
                "Opus frame count exceeds the host limit",
            )
        })?;
        validate_decoded_sample_count(options, channels, frames)?;
        for frame in audible.chunks_exact(channels) {
            for (channel, &sample) in output.iter_mut().zip(frame) {
                channel.push(sample);
            }
        }
    }
    if !reader.into_inner().is_empty() {
        return Err(create_decode_failure(
            Reason::UnsupportedEncoding,
            "Ogg Opus input continues after the first logical stream",
        ));
    }
    if trim.samples_emitted() == 0 {
        return Err(no_audio_frames());
    }
    return Ok(create_decoded_audio_buffer(SAMPLE_RATE, output));
}

fn fail_opus_decode(error: Error) -> DecodeFailure {
    return match error {
        Error::Io(error) if error.kind() == ErrorKind::UnexpectedEof => {
            create_decode_failure(Reason::TruncatedInput, "Ogg Opus input ends inside a page")
        }
        _ => create_decode_failure(
            Reason::MalformedInput,
            "Ogg Opus input could not be decoded",
        ),
    };
}

pub(crate) fn is_ogg_opus(bytes: &[u8]) -> bool {
    // The identification packet starts at the first page's payload, after its lacing table.
    return bytes.starts_with(b"OggS")
        && bytes.get(26).is_some_and(|&segments| {
            bytes
                .get(27 + usize::from(segments)..)
                .is_some_and(|payload| payload.starts_with(b"OpusHead"))
        });
}

fn unsupported_opus_layout() -> DecodeFailure {
    return create_decode_failure(
        Reason::UnsupportedEncoding,
        "unsupported Opus channel mapping",
    );
}
