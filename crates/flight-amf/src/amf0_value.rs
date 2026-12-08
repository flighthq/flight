//! flight-compiler: target-native

use crate::amf_byte_stream::*;
use crate::amf3_value::{decode_amf3_value_with_reader, write_amf3_value_with_fresh_tables};
use flight_entity::Uint8Array;

use crate::types::*;

/// Reads one AMF0 value at `offset` with an empty reference table. References decode as
/// `Reference` values indexing the table this call builds: every anonymous object, typed object,
/// ECMA array and strict array read inline, in the order their markers appear. An anonymous object
/// decodes as a dynamic object, a typed object as a sealed object with its class name, a strict
/// array as the dense part and an ECMA array as the associative part of an `AmfArray`. A value behind
/// the AMF3 switch marker decodes as a `Switch` holding the AMF3 value, with its own reference
/// tables. Returns `None` for malformed or unsupported input; `explain_amf0_value_decode` reports
/// why.
pub fn decode_amf0_value(data: &Uint8Array, offset: usize) -> Option<AmfDecodeResult> {
    let mut reader = create_amf_byte_reader(data, offset);
    return decode_amf0_value_with_reader(&mut reader);
}

fn decode_amf0_value_with_reader(reader: &mut AmfByteReader<'_>) -> Option<AmfDecodeResult> {
    if reader.position > reader.data.len() {
        let offset = reader.position;
        fail_amf_read(reader, AmfDecodeFailureReason::OffsetOutOfRange, offset);
        return None;
    }
    let mut reference_count = 0;
    let value = read_amf0_value(reader, &mut reference_count)?;
    return Some(AmfDecodeResult {
        end: reader.position,
        value,
    });
}

/// Encodes `value` as AMF0 with an empty reference table. Objects and arrays are written inline,
/// and a `Reference` is written as a reference to the object or array at its index in the order
/// they are written. A `Switch` is written behind the AMF3 switch marker with fresh AMF3 tables.
/// Returns `None` when the value cannot be encoded, including a value only AMF3 represents outside
/// a `Switch`; `explain_amf0_value_encode` reports why.
pub fn encode_amf0_value(value: &AmfValue) -> Option<Box<Uint8Array>> {
    let mut writer = create_amf_byte_writer();
    let mut reference_count = 0;
    if !write_amf0_value(&mut writer, &mut reference_count, value) {
        return None;
    }
    return Some(writer.out.into_boxed_slice());
}

/// Why `decode_amf0_value` returned `None` at `offset`, or reason `None` when it decodes.
pub fn explain_amf0_value_decode(data: &Uint8Array, offset: usize) -> AmfDecodeExplanation {
    let mut reader = create_amf_byte_reader(data, offset);
    let _ = decode_amf0_value_with_reader(&mut reader);
    return create_amf_decode_explanation(&reader);
}

/// Why `encode_amf0_value` refuses `value`, or reason `None` when it encodes.
pub fn explain_amf0_value_encode(value: &AmfValue) -> AmfEncodeExplanation {
    let mut writer = create_amf_byte_writer();
    let mut reference_count = 0;
    let _ = write_amf0_value(&mut writer, &mut reference_count, value);
    return AmfEncodeExplanation {
        reason: writer.failure,
    };
}

/// Reads name and value pairs up to the empty name and object-end marker.
fn read_amf0_members(
    reader: &mut AmfByteReader<'_>,
    reference_count: &mut usize,
) -> Option<Vec<AmfMember>> {
    let mut members = Vec::new();
    loop {
        let name = read_amf0_short_string(reader)?;
        if name.is_empty() {
            let offset = reader.position;
            if read_amf_u8(reader)? != AMF0_OBJECT_END {
                fail_amf_read(reader, AmfDecodeFailureReason::UnknownMarker, offset);
                return None;
            }
            return Some(members);
        }
        let value = read_amf0_value(reader, reference_count)?;
        members.push(AmfMember { name, value });
    }
}

fn read_amf0_short_string(reader: &mut AmfByteReader<'_>) -> Option<String> {
    let length = read_amf_u16(reader)?;
    return read_amf_utf8(reader, usize::from(length));
}

fn read_amf0_value(
    reader: &mut AmfByteReader<'_>,
    reference_count: &mut usize,
) -> Option<AmfValue> {
    let offset = reader.position;
    if !enter_amf_read(reader, offset) {
        return None;
    }
    let value = read_amf0_value_body(reader, reference_count, offset);
    reader.depth -= 1;
    return value;
}

fn read_amf0_value_body(
    reader: &mut AmfByteReader<'_>,
    reference_count: &mut usize,
    offset: usize,
) -> Option<AmfValue> {
    let marker = read_amf_u8(reader)?;
    match marker {
        0x00 => return Some(AmfValue::Number(read_amf_f64(reader)?)),
        0x01 => return Some(AmfValue::Boolean(read_amf_u8(reader)? != 0)),
        0x02 => return Some(AmfValue::String(read_amf0_short_string(reader)?)),
        0x03 => {
            *reference_count += 1;
            return Some(AmfValue::Object(AmfObject {
                dynamic_members: read_amf0_members(reader, reference_count)?,
                is_dynamic: true,
                sealed_members: Vec::new(),
                type_name: String::new(),
            }));
        }
        0x05 => return Some(AmfValue::Null),
        0x06 => return Some(AmfValue::Undefined),
        0x07 => {
            let index = usize::from(read_amf_u16(reader)?);
            if index >= *reference_count {
                fail_amf_read(reader, AmfDecodeFailureReason::ReferenceOutOfRange, offset);
                return None;
            }
            return Some(AmfValue::Reference(AmfReference { index }));
        }
        0x08 => {
            // The ECMA array count is a hint; the members end at the object-end marker.
            read_amf_u32(reader)?;
            *reference_count += 1;
            return Some(AmfValue::Array(AmfArray {
                associative: read_amf0_members(reader, reference_count)?,
                dense: Vec::new(),
            }));
        }
        0x0a => {
            let count = read_amf_u32(reader)?;
            *reference_count += 1;
            let mut dense = Vec::new();
            for _ in 0..count {
                dense.push(read_amf0_value(reader, reference_count)?);
            }
            return Some(AmfValue::Array(AmfArray {
                associative: Vec::new(),
                dense,
            }));
        }
        0x0b => {
            let milliseconds = read_amf_f64(reader)?;
            // The time-zone field is reserved and carries no meaning; dates are UTC.
            read_amf_i16(reader)?;
            return Some(AmfValue::Date(milliseconds));
        }
        0x0c => {
            let length = read_amf_u32(reader)? as usize;
            return Some(AmfValue::String(read_amf_utf8(reader, length)?));
        }
        0x0f => {
            let length = read_amf_u32(reader)? as usize;
            return Some(AmfValue::XmlDocument(read_amf_utf8(reader, length)?));
        }
        0x10 => {
            let type_name = read_amf0_short_string(reader)?;
            *reference_count += 1;
            return Some(AmfValue::Object(AmfObject {
                dynamic_members: Vec::new(),
                is_dynamic: false,
                sealed_members: read_amf0_members(reader, reference_count)?,
                type_name,
            }));
        }
        0x11 => {
            let result = decode_amf3_value_with_reader(reader)?;
            return Some(AmfValue::Switch(AmfSwitch {
                value: Box::new(result.value),
            }));
        }
        0x04 | 0x0d | 0x0e => {
            fail_amf_read(reader, AmfDecodeFailureReason::UnsupportedMarker, offset);
            return None;
        }
        _ => {
            fail_amf_read(reader, AmfDecodeFailureReason::UnknownMarker, offset);
            return None;
        }
    }
}

fn write_amf0_long_string(writer: &mut AmfByteWriter, text: &str) -> bool {
    let Ok(length) = u32::try_from(text.len()) else {
        return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
    };
    write_amf_u32(writer, length);
    writer.out.extend_from_slice(text.as_bytes());
    return true;
}

fn write_amf0_members(
    writer: &mut AmfByteWriter,
    reference_count: &mut usize,
    members: &[AmfMember],
) -> bool {
    for member in members {
        if member.name.is_empty() {
            return fail_amf_write(writer, AmfEncodeFailureReason::EmptyMemberName);
        }
        if !write_amf0_short_string(writer, &member.name)
            || !write_amf0_value(writer, reference_count, &member.value)
        {
            return false;
        }
    }
    write_amf0_short_string(writer, "");
    write_amf_u8(writer, AMF0_OBJECT_END);
    return true;
}

fn write_amf0_short_string(writer: &mut AmfByteWriter, text: &str) -> bool {
    if text.len() > AMF0_SHORT_LENGTH_MAX {
        return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
    }
    write_amf_u16(writer, text.len() as u16);
    writer.out.extend_from_slice(text.as_bytes());
    return true;
}

fn write_amf0_value(
    writer: &mut AmfByteWriter,
    reference_count: &mut usize,
    value: &AmfValue,
) -> bool {
    if !enter_amf_write(writer) {
        return false;
    }
    let written = write_amf0_value_body(writer, reference_count, value);
    writer.depth -= 1;
    return written;
}

fn write_amf0_value_body(
    writer: &mut AmfByteWriter,
    reference_count: &mut usize,
    value: &AmfValue,
) -> bool {
    if let AmfValue::Object(object) = value
        && !object.is_dynamic
        && !object.dynamic_members.is_empty()
    {
        return fail_amf_write(writer, AmfEncodeFailureReason::DynamicMembersOnSealedObject);
    }
    match value {
        AmfValue::Undefined => write_amf_u8(writer, 0x06),
        AmfValue::Null => write_amf_u8(writer, 0x05),
        AmfValue::Boolean(value) => {
            write_amf_u8(writer, 0x01);
            write_amf_u8(writer, u8::from(*value));
        }
        AmfValue::Number(value) => {
            write_amf_u8(writer, 0x00);
            write_amf_f64(writer, *value);
        }
        AmfValue::String(text) => {
            if text.len() <= AMF0_SHORT_LENGTH_MAX {
                write_amf_u8(writer, 0x02);
                return write_amf0_short_string(writer, text);
            }
            write_amf_u8(writer, 0x0c);
            return write_amf0_long_string(writer, text);
        }
        AmfValue::Date(milliseconds) => {
            write_amf_u8(writer, 0x0b);
            write_amf_f64(writer, *milliseconds);
            write_amf_u16(writer, 0);
        }
        AmfValue::XmlDocument(text) => {
            write_amf_u8(writer, 0x0f);
            return write_amf0_long_string(writer, text);
        }
        AmfValue::Array(array) if array.associative.is_empty() => {
            let Ok(count) = u32::try_from(array.dense.len()) else {
                return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
            };
            write_amf_u8(writer, 0x0a);
            write_amf_u32(writer, count);
            *reference_count += 1;
            for item in &array.dense {
                if !write_amf0_value(writer, reference_count, item) {
                    return false;
                }
            }
        }
        AmfValue::Array(array) if array.dense.is_empty() => {
            let Ok(count) = u32::try_from(array.associative.len()) else {
                return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
            };
            write_amf_u8(writer, 0x08);
            write_amf_u32(writer, count);
            *reference_count += 1;
            return write_amf0_members(writer, reference_count, &array.associative);
        }
        AmfValue::Object(object)
            if object.type_name.is_empty()
                && object.is_dynamic
                && object.sealed_members.is_empty() =>
        {
            write_amf_u8(writer, 0x03);
            *reference_count += 1;
            return write_amf0_members(writer, reference_count, &object.dynamic_members);
        }
        AmfValue::Object(object)
            if !object.type_name.is_empty()
                && !object.is_dynamic
                && object.dynamic_members.is_empty() =>
        {
            write_amf_u8(writer, 0x10);
            if !write_amf0_short_string(writer, &object.type_name) {
                return false;
            }
            *reference_count += 1;
            return write_amf0_members(writer, reference_count, &object.sealed_members);
        }
        AmfValue::Reference(reference) => {
            if reference.index >= *reference_count {
                return fail_amf_write(writer, AmfEncodeFailureReason::ReferenceOutOfRange);
            }
            let Ok(index) = u16::try_from(reference.index) else {
                return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
            };
            write_amf_u8(writer, 0x07);
            write_amf_u16(writer, index);
        }
        AmfValue::Switch(switch) => {
            write_amf_u8(writer, 0x11);
            return write_amf3_value_with_fresh_tables(writer, &switch.value);
        }
        AmfValue::Integer(_)
        | AmfValue::Xml(_)
        | AmfValue::Array(_)
        | AmfValue::Object(_)
        | AmfValue::ByteArray(_)
        | AmfValue::IntVector(_)
        | AmfValue::UintVector(_)
        | AmfValue::DoubleVector(_)
        | AmfValue::ObjectVector(_)
        | AmfValue::Dictionary(_) => {
            return fail_amf_write(writer, AmfEncodeFailureReason::Amf3OnlyValue);
        }
    }
    return true;
}

const AMF0_OBJECT_END: u8 = 0x09;
const AMF0_SHORT_LENGTH_MAX: usize = 0xffff;
