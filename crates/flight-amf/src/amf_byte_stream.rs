//! flight-compiler: target-native

//! The big-endian byte reader and writer both AMF versions share. The reader records the first
//! failure with its offset, so a decode returns `None` and its explainer reports why.

use flight_entity::Uint8Array;

use crate::types::*;

pub(crate) struct AmfByteReader<'a> {
    pub data: &'a [u8],
    pub depth: usize,
    pub failure: AmfDecodeFailureReason,
    pub failure_offset: usize,
    pub failure_type_name: String,
    pub position: usize,
}

pub(crate) struct AmfByteWriter {
    pub depth: usize,
    pub failure: AmfEncodeFailureReason,
    pub out: Vec<u8>,
}

pub(crate) fn create_amf_byte_reader(data: &Uint8Array, offset: usize) -> AmfByteReader<'_> {
    return AmfByteReader {
        data,
        depth: 0,
        failure: AmfDecodeFailureReason::None,
        failure_offset: 0,
        failure_type_name: String::new(),
        position: offset,
    };
}

pub(crate) fn create_amf_byte_writer() -> AmfByteWriter {
    return AmfByteWriter {
        depth: 0,
        failure: AmfEncodeFailureReason::None,
        out: Vec::new(),
    };
}

pub(crate) fn create_amf_decode_explanation(reader: &AmfByteReader<'_>) -> AmfDecodeExplanation {
    return AmfDecodeExplanation {
        offset: reader.failure_offset,
        reason: reader.failure,
        type_name: reader.failure_type_name.clone(),
    };
}

/// Enters one nesting level; false once the nesting limit is passed.
pub(crate) fn enter_amf_read(reader: &mut AmfByteReader<'_>, offset: usize) -> bool {
    reader.depth += 1;
    if reader.depth > AMF_NESTING_LIMIT {
        return fail_amf_read(reader, AmfDecodeFailureReason::NestingTooDeep, offset);
    }
    return true;
}

pub(crate) fn enter_amf_write(writer: &mut AmfByteWriter) -> bool {
    writer.depth += 1;
    if writer.depth > AMF_NESTING_LIMIT {
        return fail_amf_write(writer, AmfEncodeFailureReason::NestingTooDeep);
    }
    return true;
}

/// Records the first failure and its offset; later failures while unwinding keep the first.
pub(crate) fn fail_amf_read(
    reader: &mut AmfByteReader<'_>,
    reason: AmfDecodeFailureReason,
    offset: usize,
) -> bool {
    if reader.failure == AmfDecodeFailureReason::None {
        reader.failure = reason;
        reader.failure_offset = offset;
    }
    return false;
}

pub(crate) fn fail_amf_write(writer: &mut AmfByteWriter, reason: AmfEncodeFailureReason) -> bool {
    if writer.failure == AmfEncodeFailureReason::None {
        writer.failure = reason;
    }
    return false;
}

/// Whether `count` more bytes remain; records `Truncated` at `offset` when they do not.
pub(crate) fn has_amf_bytes(reader: &mut AmfByteReader<'_>, count: usize, offset: usize) -> bool {
    if reader.data.len() - reader.position < count {
        return fail_amf_read(reader, AmfDecodeFailureReason::Truncated, offset);
    }
    return true;
}

pub(crate) fn read_amf_bytes<'a>(reader: &mut AmfByteReader<'a>, count: usize) -> Option<&'a [u8]> {
    if !has_amf_bytes(reader, count, reader.position) {
        return None;
    }
    let bytes = &reader.data[reader.position..reader.position + count];
    reader.position += count;
    return Some(bytes);
}

// flight-lint: allow(f64) AMF doubles are IEEE-754 binary64 values on the wire
pub(crate) fn read_amf_f64(reader: &mut AmfByteReader<'_>) -> Option<f64> {
    let bytes = read_amf_bytes(reader, 8)?;
    return Some(f64::from_be_bytes(bytes.try_into().unwrap()));
}

pub(crate) fn read_amf_i16(reader: &mut AmfByteReader<'_>) -> Option<i16> {
    let bytes = read_amf_bytes(reader, 2)?;
    return Some(i16::from_be_bytes([bytes[0], bytes[1]]));
}

pub(crate) fn read_amf_i32(reader: &mut AmfByteReader<'_>) -> Option<i32> {
    let bytes = read_amf_bytes(reader, 4)?;
    return Some(i32::from_be_bytes(bytes.try_into().unwrap()));
}

pub(crate) fn read_amf_u16(reader: &mut AmfByteReader<'_>) -> Option<u16> {
    let bytes = read_amf_bytes(reader, 2)?;
    return Some(u16::from_be_bytes([bytes[0], bytes[1]]));
}

pub(crate) fn read_amf_u32(reader: &mut AmfByteReader<'_>) -> Option<u32> {
    let bytes = read_amf_bytes(reader, 4)?;
    return Some(u32::from_be_bytes(bytes.try_into().unwrap()));
}

pub(crate) fn read_amf_u8(reader: &mut AmfByteReader<'_>) -> Option<u8> {
    let bytes = read_amf_bytes(reader, 1)?;
    return Some(bytes[0]);
}

/// Reads `count` bytes of strict UTF-8.
pub(crate) fn read_amf_utf8(reader: &mut AmfByteReader<'_>, count: usize) -> Option<String> {
    let offset = reader.position;
    let bytes = read_amf_bytes(reader, count)?;
    let Ok(text) = std::str::from_utf8(bytes) else {
        fail_amf_read(reader, AmfDecodeFailureReason::InvalidUtf8, offset);
        return None;
    };
    return Some(text.to_string());
}

// flight-lint: allow(f64) AMF doubles are IEEE-754 binary64 values on the wire
pub(crate) fn write_amf_f64(writer: &mut AmfByteWriter, value: f64) {
    writer.out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn write_amf_u16(writer: &mut AmfByteWriter, value: u16) {
    writer.out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn write_amf_u32(writer: &mut AmfByteWriter, value: u32) {
    writer.out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn write_amf_u8(writer: &mut AmfByteWriter, value: u8) {
    writer.out.push(value);
}

/// Values nest at most this deep; deeper input is refused rather than exhausting the stack.
pub(crate) const AMF_NESTING_LIMIT: usize = 128;
