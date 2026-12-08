//! flight-compiler: target-native

use std::collections::HashMap;

use crate::amf_byte_stream::*;
use flight_entity::Uint8Array;

use crate::types::*;

struct Amf3ReadTables {
    object_count: usize,
    strings: Vec<String>,
    traits: Vec<Amf3Traits>,
}

#[derive(Clone)]
struct Amf3Traits {
    is_dynamic: bool,
    is_externalizable: bool,
    sealed_names: Vec<String>,
    type_name: String,
}

struct Amf3WriteTables {
    /// The marker of each complex value written inline, in reference-table order; a reference
    /// repeats its target's marker.
    objects: Vec<u8>,
    strings: HashMap<String, usize>,
    traits: Vec<(String, bool, Vec<String>)>,
}

/// Starts a complex value in the object table and returns its index.
fn begin_amf3_object(tables: &mut Amf3ReadTables) -> usize {
    tables.object_count += 1;
    return tables.object_count - 1;
}

/// Reads one AMF3 value at `offset` with empty string, object and traits reference tables.
/// References to complex values decode as `Reference` values indexing the object table this call
/// builds: every array, object, date, XML document, XML, byte array, vector and dictionary read
/// inline, in the order their markers appear. Returns `None` for malformed or externalizable input;
/// `explain_amf3_value_decode` reports why.
pub fn decode_amf3_value(data: &Uint8Array, offset: usize) -> Option<AmfDecodeResult> {
    let mut reader = create_amf_byte_reader(data, offset);
    return decode_amf3_value_with_reader(&mut reader);
}

pub(crate) fn decode_amf3_value_with_reader(
    reader: &mut AmfByteReader<'_>,
) -> Option<AmfDecodeResult> {
    if reader.position > reader.data.len() {
        let offset = reader.position;
        fail_amf_read(reader, AmfDecodeFailureReason::OffsetOutOfRange, offset);
        return None;
    }
    let mut tables = Amf3ReadTables {
        object_count: 0,
        strings: Vec::new(),
        traits: Vec::new(),
    };
    let value = read_amf3_value(reader, &mut tables)?;
    return Some(AmfDecodeResult {
        end: reader.position,
        value,
    });
}

/// Encodes `value` as AMF3 with empty reference tables. Repeated strings and object traits are
/// written as references; every other complex value is written inline, and a `Reference` is written
/// as a reference to the complex value at its index in the order they are written. An `Integer`
/// outside the 29-bit AMF3 range is written as a double. Returns `None` when the value cannot be
/// encoded; `explain_amf3_value_encode` reports why.
pub fn encode_amf3_value(value: &AmfValue) -> Option<Box<Uint8Array>> {
    let mut writer = create_amf_byte_writer();
    if !write_amf3_value_with_fresh_tables(&mut writer, value) {
        return None;
    }
    return Some(writer.out.into_boxed_slice());
}

/// Why `decode_amf3_value` returned `None` at `offset`, or reason `None` when it decodes.
pub fn explain_amf3_value_decode(data: &Uint8Array, offset: usize) -> AmfDecodeExplanation {
    let mut reader = create_amf_byte_reader(data, offset);
    let _ = decode_amf3_value_with_reader(&mut reader);
    return create_amf_decode_explanation(&reader);
}

/// Why `encode_amf3_value` refuses `value`, or reason `None` when it encodes.
pub fn explain_amf3_value_encode(value: &AmfValue) -> AmfEncodeExplanation {
    let mut writer = create_amf_byte_writer();
    let _ = write_amf3_value_with_fresh_tables(&mut writer, value);
    return AmfEncodeExplanation {
        reason: writer.failure,
    };
}

fn read_amf3_object(
    reader: &mut AmfByteReader<'_>,
    tables: &mut Amf3ReadTables,
    offset: usize,
) -> Option<AmfValue> {
    let header = match read_amf3_object_header(reader, tables, offset)? {
        Ok(value) => return Some(value),
        Err(header) => header,
    };
    let traits = if header & 1 == 0 {
        let Some(traits) = tables.traits.get((header >> 1) as usize) else {
            fail_amf_read(reader, AmfDecodeFailureReason::ReferenceOutOfRange, offset);
            return None;
        };
        traits.clone()
    } else {
        let is_externalizable = header & 2 != 0;
        let is_dynamic = header & 4 != 0;
        let sealed_count = (header >> 3) as usize;
        let type_name = read_amf3_string(reader, tables)?;
        let mut sealed_names = Vec::new();
        for _ in 0..sealed_count {
            sealed_names.push(read_amf3_string(reader, tables)?);
        }
        let traits = Amf3Traits {
            is_dynamic,
            is_externalizable,
            sealed_names,
            type_name,
        };
        tables.traits.push(traits.clone());
        traits
    };
    if traits.is_externalizable {
        fail_amf_read(reader, AmfDecodeFailureReason::Externalizable, offset);
        reader.failure_type_name = traits.type_name;
        return None;
    }
    begin_amf3_object(tables);
    let mut sealed_members = Vec::new();
    for name in traits.sealed_names {
        let value = read_amf3_value(reader, tables)?;
        sealed_members.push(AmfMember { name, value });
    }
    let mut dynamic_members = Vec::new();
    if traits.is_dynamic {
        loop {
            let name = read_amf3_string(reader, tables)?;
            if name.is_empty() {
                break;
            }
            let value = read_amf3_value(reader, tables)?;
            dynamic_members.push(AmfMember { name, value });
        }
    }
    return Some(AmfValue::Object(AmfObject {
        dynamic_members,
        is_dynamic: traits.is_dynamic,
        sealed_members,
        type_name: traits.type_name,
    }));
}

/// Reads a U29 header that is either a reference (low bit clear) to an object-table entry, returned
/// as a `Reference`, or an inline value whose remaining bits are returned as `Err`.
fn read_amf3_object_header(
    reader: &mut AmfByteReader<'_>,
    tables: &Amf3ReadTables,
    offset: usize,
) -> Option<Result<AmfValue, u32>> {
    let header = read_amf3_u29(reader)?;
    if header & 1 == 1 {
        return Some(Err(header >> 1));
    }
    let index = (header >> 1) as usize;
    if index >= tables.object_count {
        fail_amf_read(reader, AmfDecodeFailureReason::ReferenceOutOfRange, offset);
        return None;
    }
    return Some(Ok(AmfValue::Reference(AmfReference { index })));
}

fn read_amf3_string(reader: &mut AmfByteReader<'_>, tables: &mut Amf3ReadTables) -> Option<String> {
    let offset = reader.position;
    let header = read_amf3_u29(reader)?;
    if header & 1 == 0 {
        let Some(text) = tables.strings.get((header >> 1) as usize) else {
            fail_amf_read(reader, AmfDecodeFailureReason::ReferenceOutOfRange, offset);
            return None;
        };
        return Some(text.clone());
    }
    let text = read_amf_utf8(reader, (header >> 1) as usize)?;
    if !text.is_empty() {
        tables.strings.push(text.clone());
    }
    return Some(text);
}

fn read_amf3_u29(reader: &mut AmfByteReader<'_>) -> Option<u32> {
    let mut value = 0u32;
    for _ in 0..3 {
        let byte = read_amf_u8(reader)?;
        if byte & 0x80 == 0 {
            return Some((value << 7) | u32::from(byte));
        }
        value = (value << 7) | u32::from(byte & 0x7f);
    }
    let byte = read_amf_u8(reader)?;
    return Some((value << 8) | u32::from(byte));
}

fn read_amf3_value(
    reader: &mut AmfByteReader<'_>,
    tables: &mut Amf3ReadTables,
) -> Option<AmfValue> {
    let offset = reader.position;
    if !enter_amf_read(reader, offset) {
        return None;
    }
    let value = read_amf3_value_body(reader, tables, offset);
    reader.depth -= 1;
    return value;
}

fn read_amf3_value_body(
    reader: &mut AmfByteReader<'_>,
    tables: &mut Amf3ReadTables,
    offset: usize,
) -> Option<AmfValue> {
    let marker = read_amf_u8(reader)?;
    if marker == 0x0a {
        return read_amf3_object(reader, tables, offset);
    }
    if marker <= 0x06 {
        return match marker {
            0x00 => Some(AmfValue::Undefined),
            0x01 => Some(AmfValue::Null),
            0x02 => Some(AmfValue::Boolean(false)),
            0x03 => Some(AmfValue::Boolean(true)),
            0x04 => {
                let raw = read_amf3_u29(reader)?;
                let value = if raw & 0x1000_0000 != 0 {
                    (raw as i32) - 0x2000_0000
                } else {
                    raw as i32
                };
                Some(AmfValue::Integer(value))
            }
            0x05 => Some(AmfValue::Number(read_amf_f64(reader)?)),
            _ => Some(AmfValue::String(read_amf3_string(reader, tables)?)),
        };
    }
    if marker > 0x11 {
        fail_amf_read(reader, AmfDecodeFailureReason::UnknownMarker, offset);
        return None;
    }
    let inline = match read_amf3_object_header(reader, tables, offset)? {
        Ok(reference) => return Some(reference),
        Err(inline) => inline as usize,
    };
    begin_amf3_object(tables);
    match marker {
        0x07 => return Some(AmfValue::XmlDocument(read_amf_utf8(reader, inline)?)),
        0x0b => return Some(AmfValue::Xml(read_amf_utf8(reader, inline)?)),
        0x08 => return Some(AmfValue::Date(read_amf_f64(reader)?)),
        0x09 => {
            let mut associative = Vec::new();
            loop {
                let name = read_amf3_string(reader, tables)?;
                if name.is_empty() {
                    break;
                }
                let value = read_amf3_value(reader, tables)?;
                associative.push(AmfMember { name, value });
            }
            let mut dense = Vec::new();
            for _ in 0..inline {
                dense.push(read_amf3_value(reader, tables)?);
            }
            return Some(AmfValue::Array(AmfArray { associative, dense }));
        }
        0x0c => {
            let bytes = read_amf_bytes(reader, inline)?.into();
            return Some(AmfValue::ByteArray(AmfByteArray { bytes }));
        }
        0x0d..=0x0f => {
            let is_fixed = read_amf_u8(reader)? != 0;
            let element = if marker == 0x0f { 8 } else { 4 };
            if !has_amf_bytes(reader, inline.saturating_mul(element), reader.position) {
                return None;
            }
            return Some(match marker {
                0x0d => AmfValue::IntVector(AmfIntVector {
                    is_fixed,
                    values: (0..inline).map(|_| read_amf_i32(reader).unwrap()).collect(),
                }),
                0x0e => AmfValue::UintVector(AmfUintVector {
                    is_fixed,
                    values: (0..inline).map(|_| read_amf_u32(reader).unwrap()).collect(),
                }),
                _ => AmfValue::DoubleVector(AmfDoubleVector {
                    is_fixed,
                    values: (0..inline).map(|_| read_amf_f64(reader).unwrap()).collect(),
                }),
            });
        }
        0x10 => {
            let is_fixed = read_amf_u8(reader)? != 0;
            let type_name = read_amf3_string(reader, tables)?;
            let mut values = Vec::new();
            for _ in 0..inline {
                values.push(read_amf3_value(reader, tables)?);
            }
            return Some(AmfValue::ObjectVector(AmfObjectVector {
                is_fixed,
                type_name,
                values,
            }));
        }
        _ => {
            let has_weak_keys = read_amf_u8(reader)? != 0;
            let mut entries = Vec::new();
            for _ in 0..inline {
                let key = read_amf3_value(reader, tables)?;
                let value = read_amf3_value(reader, tables)?;
                entries.push(AmfDictionaryEntry { key, value });
            }
            return Some(AmfValue::Dictionary(AmfDictionary {
                entries,
                has_weak_keys,
            }));
        }
    }
}

/// Writes a complex value's marker, records it in the object table, and writes its inline length
/// or count; false when the length exceeds the U29 range.
fn write_amf3_complex_header(
    writer: &mut AmfByteWriter,
    tables: &mut Amf3WriteTables,
    marker: u8,
    length: usize,
) -> bool {
    write_amf_u8(writer, marker);
    tables.objects.push(marker);
    return write_amf3_inline_length(writer, length);
}

/// Writes a length or count with its inline flag; false when it exceeds the U29 range.
fn write_amf3_inline_length(writer: &mut AmfByteWriter, length: usize) -> bool {
    if length > AMF3_LENGTH_MAX {
        return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
    }
    write_amf3_u29(writer, ((length as u32) << 1) | 1);
    return true;
}

fn write_amf3_member_name(
    writer: &mut AmfByteWriter,
    tables: &mut Amf3WriteTables,
    name: &str,
) -> bool {
    if name.is_empty() {
        return fail_amf_write(writer, AmfEncodeFailureReason::EmptyMemberName);
    }
    return write_amf3_string(writer, tables, name);
}

fn write_amf3_object(
    writer: &mut AmfByteWriter,
    tables: &mut Amf3WriteTables,
    object: &AmfObject,
) -> bool {
    if !object.is_dynamic && !object.dynamic_members.is_empty() {
        return fail_amf_write(writer, AmfEncodeFailureReason::DynamicMembersOnSealedObject);
    }
    write_amf_u8(writer, 0x0a);
    let sealed_names: Vec<String> = object
        .sealed_members
        .iter()
        .map(|member| member.name.clone())
        .collect();
    let existing = tables
        .traits
        .iter()
        .position(|(type_name, is_dynamic, names)| {
            type_name == &object.type_name
                && *is_dynamic == object.is_dynamic
                && names == &sealed_names
        });
    if let Some(index) = existing {
        write_amf3_u29(writer, ((index as u32) << 2) | 1);
    } else {
        if sealed_names.len() > AMF3_LENGTH_MAX >> 3 {
            return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
        }
        let dynamic_flag = if object.is_dynamic { 8 } else { 0 };
        write_amf3_u29(
            writer,
            ((sealed_names.len() as u32) << 4) | dynamic_flag | 3,
        );
        if !write_amf3_string(writer, tables, &object.type_name) {
            return false;
        }
        for name in &sealed_names {
            if !write_amf3_string(writer, tables, name) {
                return false;
            }
        }
        if tables.traits.len() <= AMF3_LENGTH_MAX >> 1 {
            tables
                .traits
                .push((object.type_name.clone(), object.is_dynamic, sealed_names));
        }
    }
    tables.objects.push(0x0a);
    for member in &object.sealed_members {
        if !write_amf3_value(writer, tables, &member.value) {
            return false;
        }
    }
    if object.is_dynamic {
        for member in &object.dynamic_members {
            if !write_amf3_member_name(writer, tables, &member.name)
                || !write_amf3_value(writer, tables, &member.value)
            {
                return false;
            }
        }
        write_amf3_u29(writer, 1);
    }
    return true;
}

/// Writes a string through the string table: the empty string inline, a repeat as a reference.
fn write_amf3_string(writer: &mut AmfByteWriter, tables: &mut Amf3WriteTables, text: &str) -> bool {
    if text.is_empty() {
        write_amf3_u29(writer, 1);
        return true;
    }
    if let Some(&index) = tables.strings.get(text) {
        write_amf3_u29(writer, (index as u32) << 1);
        return true;
    }
    if !write_amf3_inline_length(writer, text.len()) {
        return false;
    }
    writer.out.extend_from_slice(text.as_bytes());
    if tables.strings.len() <= AMF3_LENGTH_MAX {
        let index = tables.strings.len();
        tables.strings.insert(text.to_string(), index);
    }
    return true;
}

fn write_amf3_u29(writer: &mut AmfByteWriter, value: u32) {
    let value = value & 0x1fff_ffff;
    if value < 0x80 {
        write_amf_u8(writer, value as u8);
    } else if value < 0x4000 {
        write_amf_u8(writer, ((value >> 7) as u8) | 0x80);
        write_amf_u8(writer, (value & 0x7f) as u8);
    } else if value < 0x20_0000 {
        write_amf_u8(writer, ((value >> 14) as u8) | 0x80);
        write_amf_u8(writer, (((value >> 7) & 0x7f) as u8) | 0x80);
        write_amf_u8(writer, (value & 0x7f) as u8);
    } else {
        write_amf_u8(writer, ((value >> 22) as u8) | 0x80);
        write_amf_u8(writer, (((value >> 15) & 0x7f) as u8) | 0x80);
        write_amf_u8(writer, (((value >> 8) & 0x7f) as u8) | 0x80);
        write_amf_u8(writer, (value & 0xff) as u8);
    }
}

fn write_amf3_value(
    writer: &mut AmfByteWriter,
    tables: &mut Amf3WriteTables,
    value: &AmfValue,
) -> bool {
    if !enter_amf_write(writer) {
        return false;
    }
    let written = write_amf3_value_body(writer, tables, value);
    writer.depth -= 1;
    return written;
}

// flight-lint: allow(f64) an Integer outside 29 bits is written as an IEEE-754 binary64 double
fn write_amf3_value_body(
    writer: &mut AmfByteWriter,
    tables: &mut Amf3WriteTables,
    value: &AmfValue,
) -> bool {
    match value {
        AmfValue::Undefined => write_amf_u8(writer, 0x00),
        AmfValue::Null => write_amf_u8(writer, 0x01),
        AmfValue::Boolean(value) => write_amf_u8(writer, if *value { 0x03 } else { 0x02 }),
        AmfValue::Integer(value) => {
            if (AMF3_INTEGER_MIN..=AMF3_INTEGER_MAX).contains(value) {
                write_amf_u8(writer, 0x04);
                write_amf3_u29(writer, (*value as u32) & 0x1fff_ffff);
            } else {
                write_amf_u8(writer, 0x05);
                write_amf_f64(writer, f64::from(*value));
            }
        }
        AmfValue::Number(value) => {
            write_amf_u8(writer, 0x05);
            write_amf_f64(writer, *value);
        }
        AmfValue::String(text) => {
            write_amf_u8(writer, 0x06);
            return write_amf3_string(writer, tables, text);
        }
        AmfValue::XmlDocument(text) | AmfValue::Xml(text) => {
            let marker = if matches!(value, AmfValue::XmlDocument(_)) {
                0x07
            } else {
                0x0b
            };
            if !write_amf3_complex_header(writer, tables, marker, text.len()) {
                return false;
            }
            writer.out.extend_from_slice(text.as_bytes());
        }
        AmfValue::Date(milliseconds) => {
            write_amf3_complex_header(writer, tables, 0x08, 0);
            write_amf_f64(writer, *milliseconds);
        }
        AmfValue::Array(array) => {
            if !write_amf3_complex_header(writer, tables, 0x09, array.dense.len()) {
                return false;
            }
            for member in &array.associative {
                if !write_amf3_member_name(writer, tables, &member.name)
                    || !write_amf3_value(writer, tables, &member.value)
                {
                    return false;
                }
            }
            write_amf3_u29(writer, 1);
            for item in &array.dense {
                if !write_amf3_value(writer, tables, item) {
                    return false;
                }
            }
        }
        AmfValue::Object(object) => return write_amf3_object(writer, tables, object),
        AmfValue::ByteArray(array) => {
            if !write_amf3_complex_header(writer, tables, 0x0c, array.bytes.len()) {
                return false;
            }
            writer.out.extend_from_slice(&array.bytes);
        }
        AmfValue::IntVector(vector) => {
            if !write_amf3_complex_header(writer, tables, 0x0d, vector.values.len()) {
                return false;
            }
            write_amf_u8(writer, u8::from(vector.is_fixed));
            for item in &vector.values {
                write_amf_u32(writer, *item as u32);
            }
        }
        AmfValue::UintVector(vector) => {
            if !write_amf3_complex_header(writer, tables, 0x0e, vector.values.len()) {
                return false;
            }
            write_amf_u8(writer, u8::from(vector.is_fixed));
            for item in &vector.values {
                write_amf_u32(writer, *item);
            }
        }
        AmfValue::DoubleVector(vector) => {
            if !write_amf3_complex_header(writer, tables, 0x0f, vector.values.len()) {
                return false;
            }
            write_amf_u8(writer, u8::from(vector.is_fixed));
            for item in &vector.values {
                write_amf_f64(writer, *item);
            }
        }
        AmfValue::ObjectVector(vector) => {
            if !write_amf3_complex_header(writer, tables, 0x10, vector.values.len()) {
                return false;
            }
            write_amf_u8(writer, u8::from(vector.is_fixed));
            if !write_amf3_string(writer, tables, &vector.type_name) {
                return false;
            }
            for item in &vector.values {
                if !write_amf3_value(writer, tables, item) {
                    return false;
                }
            }
        }
        AmfValue::Dictionary(dictionary) => {
            if !write_amf3_complex_header(writer, tables, 0x11, dictionary.entries.len()) {
                return false;
            }
            write_amf_u8(writer, u8::from(dictionary.has_weak_keys));
            for entry in &dictionary.entries {
                if !write_amf3_value(writer, tables, &entry.key)
                    || !write_amf3_value(writer, tables, &entry.value)
                {
                    return false;
                }
            }
        }
        AmfValue::Reference(reference) => {
            let Some(&marker) = tables.objects.get(reference.index) else {
                return fail_amf_write(writer, AmfEncodeFailureReason::ReferenceOutOfRange);
            };
            if reference.index > AMF3_LENGTH_MAX {
                return fail_amf_write(writer, AmfEncodeFailureReason::LengthOverflow);
            }
            write_amf_u8(writer, marker);
            write_amf3_u29(writer, (reference.index as u32) << 1);
        }
        AmfValue::Switch(_) => {
            return fail_amf_write(writer, AmfEncodeFailureReason::SwitchOutsideAmf0);
        }
    }
    return true;
}

/// Writes one value as AMF3 with fresh reference tables, as a top-level value or after the AMF0
/// switch marker.
pub(crate) fn write_amf3_value_with_fresh_tables(
    writer: &mut AmfByteWriter,
    value: &AmfValue,
) -> bool {
    let mut tables = Amf3WriteTables {
        objects: Vec::new(),
        strings: HashMap::new(),
        traits: Vec::new(),
    };
    return write_amf3_value(writer, &mut tables, value);
}

/// The AMF3 integer range: a signed 29-bit value.
const AMF3_INTEGER_MAX: i32 = 0x0fff_ffff;
const AMF3_INTEGER_MIN: i32 = -0x1000_0000;
/// Lengths, counts and reference indices are U29 values shifted left by one flag bit.
const AMF3_LENGTH_MAX: usize = 0x0fff_ffff;
