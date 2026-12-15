//! flight-compiler: rust-only

use crate::types::{VideoStreamFailure, VideoStreamFailureReason};
use crate::video_stream::create_video_stream_failure;

/// How a track's packets reach a byte-stream decoder: already Annex B (raw elementary streams), or
/// length-prefixed NAL units (MP4 and Matroska) whose parameter sets come from the track's
/// `avcC` or `hvcC` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnnexBConfig {
    AnnexB,
    LengthPrefixed(AnnexBLengthPrefixedConfig),
}

/// A length-prefixed track's NAL length size in bytes (1 to 4) and its parameter sets, already in
/// Annex B form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnnexBLengthPrefixedConfig {
    pub length_size: usize,
    pub parameter_sets: Vec<u8>,
}

const ANNEX_B_START_CODE: [u8; 4] = [0, 0, 0, 1];

// flight-lint: allow(contract-vocabulary) rust-only stream decoder support: the plain-data failure names which configuration check refused
/// Appends `packet` to `out` as Annex B. Length-prefixed packets have each NAL unit's length
/// replaced by a start code; a length that runs past the packet is malformed.
pub fn append_annexb_packet(
    config: &AnnexBConfig,
    packet: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), VideoStreamFailure> {
    let AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig { length_size, .. }) = config
    else {
        out.extend_from_slice(packet);
        return Ok(());
    };
    let mut cursor = 0;
    while cursor < packet.len() {
        let header_end = cursor
            .checked_add(*length_size)
            .filter(|end| *end <= packet.len())
            .ok_or_else(|| malformed("a NAL unit length prefix is truncated"))?;
        let length = packet[cursor..header_end]
            .iter()
            .fold(0usize, |value, byte| value << 8 | usize::from(*byte));
        let end = header_end
            .checked_add(length)
            .filter(|end| *end <= packet.len())
            .ok_or_else(|| malformed("a NAL unit runs past its packet"))?;
        out.extend_from_slice(&ANNEX_B_START_CODE);
        out.extend_from_slice(&packet[header_end..end]);
        cursor = end;
    }
    return Ok(());
}

fn append_parameter_set(
    record: &[u8],
    cursor: &mut usize,
    out: &mut Vec<u8>,
) -> Result<(), VideoStreamFailure> {
    let length = read_u16(record, *cursor)?;
    let start = *cursor + 2;
    let end = start + usize::from(length);
    let unit = record
        .get(start..end)
        .ok_or_else(|| malformed("a parameter set runs past its configuration"))?;
    out.extend_from_slice(&ANNEX_B_START_CODE);
    out.extend_from_slice(unit);
    *cursor = end;
    return Ok(());
}

fn malformed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::MalformedInput, message);
}

// flight-lint: allow(contract-vocabulary) rust-only stream decoder support: the plain-data failure names which configuration check refused
/// Reads the track's decoder configuration: empty `codec_private` means Annex B packets; otherwise
/// an `avcC` (`avc1`) or `hvcC` (`hvc1`) record giving the NAL length size and parameter sets.
pub fn parse_annexb_config(
    codec: &str,
    codec_private: &[u8],
) -> Result<AnnexBConfig, VideoStreamFailure> {
    if codec_private.is_empty() {
        return Ok(AnnexBConfig::AnnexB);
    }
    return match codec {
        "avc1" => parse_avcc(codec_private),
        "hvc1" => parse_hvcc(codec_private),
        _ => Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "the codec has no Annex B configuration",
        )),
    };
}

// avcC: version, profile, compatibility, level, 0b111111xx length size - 1, 0b111xxxxx SPS count,
// the SPS units, a PPS count and the PPS units, each unit behind a 16-bit length.
fn parse_avcc(record: &[u8]) -> Result<AnnexBConfig, VideoStreamFailure> {
    if record.len() < 7 || record[0] != 1 {
        return Err(malformed("the avcC record is malformed"));
    }
    let length_size = usize::from(record[4] & 0x03) + 1;
    let mut parameter_sets = Vec::new();
    let mut cursor = 6;
    for _ in 0..(record[5] & 0x1f) {
        append_parameter_set(record, &mut cursor, &mut parameter_sets)?;
    }
    let pps_count = *record
        .get(cursor)
        .ok_or_else(|| malformed("the avcC record is malformed"))?;
    cursor += 1;
    for _ in 0..pps_count {
        append_parameter_set(record, &mut cursor, &mut parameter_sets)?;
    }
    return Ok(AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
        length_size,
        parameter_sets,
    }));
}

// hvcC: 21 bytes of profile and format fields, then length size - 1 in the low bits of byte 21,
// an array count, and per array a NAL type byte, a 16-bit unit count and length-prefixed units.
fn parse_hvcc(record: &[u8]) -> Result<AnnexBConfig, VideoStreamFailure> {
    if record.len() < 23 || record[0] != 1 {
        return Err(malformed("the hvcC record is malformed"));
    }
    let length_size = usize::from(record[21] & 0x03) + 1;
    let mut parameter_sets = Vec::new();
    let mut cursor = 23;
    for _ in 0..record[22] {
        let count = read_u16(record, cursor + 1)?;
        cursor += 3;
        for _ in 0..count {
            append_parameter_set(record, &mut cursor, &mut parameter_sets)?;
        }
    }
    return Ok(AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
        length_size,
        parameter_sets,
    }));
}

fn read_u16(record: &[u8], at: usize) -> Result<u16, VideoStreamFailure> {
    let bytes = record
        .get(at..at + 2)
        .ok_or_else(|| malformed("a decoder configuration is truncated"))?;
    return Ok(u16::from_be_bytes([bytes[0], bytes[1]]));
}
