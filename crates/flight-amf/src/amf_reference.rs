//! flight-compiler: target-native

use crate::amf_byte_stream::AMF_NESTING_LIMIT;
use crate::types::*;

fn find_amf_member_target<'a>(
    members: &'a [AmfMember],
    remaining: &mut usize,
    is_amf3: bool,
    depth: usize,
) -> Option<&'a AmfValue> {
    for member in members {
        if let Some(target) = find_amf_reference_target(&member.value, remaining, is_amf3, depth) {
            return Some(target);
        }
    }
    return None;
}

/// A pre-order walk that counts each value the scope's reference table holds, returning the one
/// that brings `remaining` to zero.
fn find_amf_reference_target<'a>(
    value: &'a AmfValue,
    remaining: &mut usize,
    is_amf3: bool,
    depth: usize,
) -> Option<&'a AmfValue> {
    if depth > AMF_NESTING_LIMIT || !is_amf_reference_table_value(value, is_amf3) {
        return None;
    }
    if *remaining == 0 {
        return Some(value);
    }
    *remaining -= 1;
    let depth = depth + 1;
    return match value {
        AmfValue::Array(array) => {
            find_amf_member_target(&array.associative, remaining, is_amf3, depth)
                .or_else(|| find_amf_value_target(&array.dense, remaining, is_amf3, depth))
        }
        AmfValue::Object(object) => {
            find_amf_member_target(&object.sealed_members, remaining, is_amf3, depth).or_else(
                || find_amf_member_target(&object.dynamic_members, remaining, is_amf3, depth),
            )
        }
        AmfValue::ObjectVector(vector) => {
            find_amf_value_target(&vector.values, remaining, is_amf3, depth)
        }
        AmfValue::Dictionary(dictionary) => {
            for entry in &dictionary.entries {
                if let Some(target) =
                    find_amf_reference_target(&entry.key, remaining, is_amf3, depth).or_else(|| {
                        find_amf_reference_target(&entry.value, remaining, is_amf3, depth)
                    })
                {
                    return Some(target);
                }
            }
            None
        }
        _ => None,
    };
}

fn find_amf_value_target<'a>(
    values: &'a [AmfValue],
    remaining: &mut usize,
    is_amf3: bool,
    depth: usize,
) -> Option<&'a AmfValue> {
    for item in values {
        if let Some(target) = find_amf_reference_target(item, remaining, is_amf3, depth) {
            return Some(target);
        }
    }
    return None;
}

/// The object or array an AMF0 `Reference` with `index` names, within the scope rooted at `root`:
/// the value `decode_amf0_value` returned, or the value an AMF0 encode starts from. Objects and
/// arrays are counted in the order they are written, each before its members; a `Switch` starts
/// its own AMF3 scope and is not entered. Returns `None` when the scope holds fewer values.
pub fn get_amf0_reference_target(root: &AmfValue, index: usize) -> Option<&AmfValue> {
    let mut remaining = index;
    return find_amf_reference_target(root, &mut remaining, false, 0);
}

/// The complex value an AMF3 `Reference` with `index` names, within the scope rooted at `root`:
/// the value `decode_amf3_value` returned, or the value a `Switch` holds. Arrays, objects, dates,
/// XML documents, XML, byte arrays, vectors and dictionaries are counted in the order they are
/// written, each before its members. Returns `None` when the scope holds fewer values.
pub fn get_amf3_reference_target(root: &AmfValue, index: usize) -> Option<&AmfValue> {
    let mut remaining = index;
    return find_amf_reference_target(root, &mut remaining, true, 0);
}

/// Whether the value takes a reference-table entry: objects and arrays in AMF0, and in AMF3 also
/// dates, XML, byte arrays, vectors and dictionaries.
fn is_amf_reference_table_value(value: &AmfValue, is_amf3: bool) -> bool {
    return match value {
        AmfValue::Array(_) | AmfValue::Object(_) => true,
        AmfValue::Date(_)
        | AmfValue::XmlDocument(_)
        | AmfValue::Xml(_)
        | AmfValue::ByteArray(_)
        | AmfValue::IntVector(_)
        | AmfValue::UintVector(_)
        | AmfValue::DoubleVector(_)
        | AmfValue::ObjectVector(_)
        | AmfValue::Dictionary(_) => is_amf3,
        _ => false,
    };
}
