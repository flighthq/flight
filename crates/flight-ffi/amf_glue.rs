// AMF plain-data records for C. The generator lowers AmfValue variants and the records' scalar,
// text and member-list fields; this glue lends the AmfValue-typed fields it cannot lower (a decode
// result's value, a member's value, a dictionary entry's key and value, a switch's value, and the
// dense and object-vector value lists) and builds each record so C can encode values it made.
// Readers lend pointers into the record, valid while the record is alive and not modified; every
// constructor returns an owned record and every add copies the value it is given.

#[doc = "flight-ffi contract|Copies up to capacity bytes into out and writes the full length to len (each nullable), so a first call with a NULL out sizes the buffer. A NULL byte array returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_byte_array_bytes(
    array: *const flight_sdk::AmfByteArray,
    out: *mut u8,
    capacity: usize,
    len: *mut usize,
) -> bool {
    if array.is_null() {
        return false;
    }
    let bytes = unsafe { &(*array).bytes };
    if !len.is_null() {
        unsafe { *len = bytes.len() };
    }
    if !out.is_null() {
        let count = bytes.len().min(capacity);
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, count) };
    }
    return true;
}

#[doc = "flight-ffi contract|Lends the decoded value, valid while the result is alive. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the decode result remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_decode_result_value(
    result: *const flight_sdk::AmfDecodeResult,
) -> *const flight_sdk::AmfValue {
    if result.is_null() {
        return std::ptr::null();
    }
    return unsafe { &(*result).value };
}

#[doc = "flight-ffi contract|Lends the member's value, valid while the member's record is alive and unchanged. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the member's record remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_member_value(
    member: *const flight_sdk::AmfMember,
) -> *const flight_sdk::AmfValue {
    if member.is_null() {
        return std::ptr::null();
    }
    return unsafe { &(*member).value };
}

#[doc = "flight-ffi contract|Lends the entry's key, valid while the dictionary is alive and unchanged. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the dictionary remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_dictionary_entry_key(
    entry: *const flight_sdk::AmfDictionaryEntry,
) -> *const flight_sdk::AmfValue {
    if entry.is_null() {
        return std::ptr::null();
    }
    return unsafe { &(*entry).key };
}

#[doc = "flight-ffi contract|Lends the entry's value, valid while the dictionary is alive and unchanged. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the dictionary remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_dictionary_entry_value(
    entry: *const flight_sdk::AmfDictionaryEntry,
) -> *const flight_sdk::AmfValue {
    if entry.is_null() {
        return std::ptr::null();
    }
    return unsafe { &(*entry).value };
}

#[doc = "flight-ffi contract|Lends the AMF3 value the switch holds, valid while the switch is alive. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the switch remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_switch_value(
    switch: *const flight_sdk::AmfSwitch,
) -> *const flight_sdk::AmfValue {
    if switch.is_null() {
        return std::ptr::null();
    }
    return unsafe { &*(*switch).value };
}

#[doc = "flight-ffi contract|Returns the number of dense values; 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_array_dense_len(array: *const flight_sdk::AmfArray) -> usize {
    if array.is_null() {
        return 0;
    }
    return unsafe { &(*array).dense }.len();
}

#[doc = "flight-ffi contract|Lends the dense value at index, valid while the array is alive and unchanged. NULL or an index past the end returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the array remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_array_dense_at(
    array: *const flight_sdk::AmfArray,
    index: usize,
) -> *const flight_sdk::AmfValue {
    if array.is_null() {
        return std::ptr::null();
    }
    let dense = unsafe { &(*array).dense };
    return dense.get(index).map_or(std::ptr::null(), std::ptr::from_ref);
}

#[doc = "flight-ffi contract|Returns the number of values; 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_object_vector_values_len(
    vector: *const flight_sdk::AmfObjectVector,
) -> usize {
    if vector.is_null() {
        return 0;
    }
    return unsafe { &(*vector).values }.len();
}

#[doc = "flight-ffi contract|Lends the value at index, valid while the vector is alive and unchanged. NULL or an index past the end returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the vector remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_amf_object_vector_values_at(
    vector: *const flight_sdk::AmfObjectVector,
    index: usize,
) -> *const flight_sdk::AmfValue {
    if vector.is_null() {
        return std::ptr::null();
    }
    let values = unsafe { &(*vector).values };
    return values.get(index).map_or(std::ptr::null(), std::ptr::from_ref);
}

#[doc = "flight-ffi contract|Creates an empty array. Release it with flight_free_amf_array."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_array|flight_sdk::AmfArray"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_array() -> *mut flight_sdk::AmfArray {
    return Box::into_raw(Box::new(flight_sdk::AmfArray {
        associative: Vec::new(),
        dense: Vec::new(),
    }));
}

#[doc = "flight-ffi contract|Appends a copy of value to the dense part. A NULL array or value returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_array_dense_value(
    array: *mut flight_sdk::AmfArray,
    value: *const flight_sdk::AmfValue,
) -> bool {
    if array.is_null() || value.is_null() {
        return false;
    }
    unsafe { &mut (*array).dense }.push(unsafe { (*value).clone() });
    return true;
}

#[doc = "flight-ffi contract|Appends an associative member named name holding a copy of value. A NULL array, name or value, or invalid UTF-8, returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_array_associative_member(
    array: *mut flight_sdk::AmfArray,
    name: *const std::ffi::c_char,
    value: *const flight_sdk::AmfValue,
) -> bool {
    let Some(member) = (unsafe { ffi_amf_member(name, value) }) else {
        return false;
    };
    if array.is_null() {
        return false;
    }
    unsafe { &mut (*array).associative }.push(member);
    return true;
}

#[doc = "flight-ffi contract|Creates an object with no members. An empty or NULL type_name makes it anonymous; invalid UTF-8 returns NULL. Release it with flight_free_amf_object."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_object|flight_sdk::AmfObject"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_object(
    type_name: *const std::ffi::c_char,
    is_dynamic: bool,
) -> *mut flight_sdk::AmfObject {
    let type_name = if type_name.is_null() {
        String::new()
    } else {
        let Some(text) = (unsafe { ffi_c_str(type_name) }) else {
            return std::ptr::null_mut();
        };
        text.to_string()
    };
    return Box::into_raw(Box::new(flight_sdk::AmfObject {
        dynamic_members: Vec::new(),
        is_dynamic,
        sealed_members: Vec::new(),
        type_name,
    }));
}

#[doc = "flight-ffi contract|Appends a sealed member named name holding a copy of value. A NULL object, name or value, or invalid UTF-8, returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_object_sealed_member(
    object: *mut flight_sdk::AmfObject,
    name: *const std::ffi::c_char,
    value: *const flight_sdk::AmfValue,
) -> bool {
    let Some(member) = (unsafe { ffi_amf_member(name, value) }) else {
        return false;
    };
    if object.is_null() {
        return false;
    }
    unsafe { &mut (*object).sealed_members }.push(member);
    return true;
}

#[doc = "flight-ffi contract|Appends a dynamic member named name holding a copy of value. A NULL object, name or value, or invalid UTF-8, returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_object_dynamic_member(
    object: *mut flight_sdk::AmfObject,
    name: *const std::ffi::c_char,
    value: *const flight_sdk::AmfValue,
) -> bool {
    let Some(member) = (unsafe { ffi_amf_member(name, value) }) else {
        return false;
    };
    if object.is_null() {
        return false;
    }
    unsafe { &mut (*object).dynamic_members }.push(member);
    return true;
}

#[doc = "flight-ffi contract|Creates an empty dictionary. Release it with flight_free_amf_dictionary."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_dictionary|flight_sdk::AmfDictionary"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_dictionary(has_weak_keys: bool) -> *mut flight_sdk::AmfDictionary {
    return Box::into_raw(Box::new(flight_sdk::AmfDictionary {
        entries: Vec::new(),
        has_weak_keys,
    }));
}

#[doc = "flight-ffi contract|Appends an entry holding copies of key and value. A NULL dictionary, key or value returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_dictionary_entry(
    dictionary: *mut flight_sdk::AmfDictionary,
    key: *const flight_sdk::AmfValue,
    value: *const flight_sdk::AmfValue,
) -> bool {
    if dictionary.is_null() || key.is_null() || value.is_null() {
        return false;
    }
    let entry = flight_sdk::AmfDictionaryEntry {
        key: unsafe { (*key).clone() },
        value: unsafe { (*value).clone() },
    };
    unsafe { &mut (*dictionary).entries }.push(entry);
    return true;
}

#[doc = "flight-ffi contract|Creates an empty object vector whose element class is type_name, empty or NULL for any. Invalid UTF-8 returns NULL. Release it with flight_free_amf_object_vector."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_object_vector|flight_sdk::AmfObjectVector"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_object_vector(
    type_name: *const std::ffi::c_char,
    is_fixed: bool,
) -> *mut flight_sdk::AmfObjectVector {
    let type_name = if type_name.is_null() {
        String::new()
    } else {
        let Some(text) = (unsafe { ffi_c_str(type_name) }) else {
            return std::ptr::null_mut();
        };
        text.to_string()
    };
    return Box::into_raw(Box::new(flight_sdk::AmfObjectVector {
        is_fixed,
        type_name,
        values: Vec::new(),
    }));
}

#[doc = "flight-ffi contract|Appends a copy of value. A NULL vector or value returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_amf_object_vector_value(
    vector: *mut flight_sdk::AmfObjectVector,
    value: *const flight_sdk::AmfValue,
) -> bool {
    if vector.is_null() || value.is_null() {
        return false;
    }
    unsafe { &mut (*vector).values }.push(unsafe { (*value).clone() });
    return true;
}

#[doc = "flight-ffi contract|Creates a byte array holding a copy of len bytes. NULL bytes with a nonzero len returns NULL. Release it with flight_free_amf_byte_array."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_byte_array|flight_sdk::AmfByteArray"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_byte_array(bytes: *const u8, len: usize) -> *mut flight_sdk::AmfByteArray {
    if bytes.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let bytes: Box<[u8]> = unsafe { ffi_slice_from_raw_parts(bytes, len) }.into();
    return Box::into_raw(Box::new(flight_sdk::AmfByteArray { bytes }));
}

#[doc = "flight-ffi contract|Creates a signed 32-bit vector holding a copy of len values. NULL values with a nonzero len returns NULL. Release it with flight_free_amf_int_vector."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_int_vector|flight_sdk::AmfIntVector"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_int_vector(
    values: *const i32,
    len: usize,
    is_fixed: bool,
) -> *mut flight_sdk::AmfIntVector {
    if values.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let values = unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec();
    return Box::into_raw(Box::new(flight_sdk::AmfIntVector { is_fixed, values }));
}

#[doc = "flight-ffi contract|Creates an unsigned 32-bit vector holding a copy of len values. NULL values with a nonzero len returns NULL. Release it with flight_free_amf_uint_vector."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_uint_vector|flight_sdk::AmfUintVector"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_uint_vector(
    values: *const u32,
    len: usize,
    is_fixed: bool,
) -> *mut flight_sdk::AmfUintVector {
    if values.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let values = unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec();
    return Box::into_raw(Box::new(flight_sdk::AmfUintVector { is_fixed, values }));
}

#[doc = "flight-ffi contract|Creates a double vector holding a copy of len values. NULL values with a nonzero len returns NULL. Release it with flight_free_amf_double_vector."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_double_vector|flight_sdk::AmfDoubleVector"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_double_vector(
    values: *const f64,
    len: usize,
    is_fixed: bool,
) -> *mut flight_sdk::AmfDoubleVector {
    if values.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let values = unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec();
    return Box::into_raw(Box::new(flight_sdk::AmfDoubleVector { is_fixed, values }));
}

#[doc = "flight-ffi contract|Creates a reference to the complex value at index in its scope's reference table. Release it with flight_free_amf_reference."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_reference|flight_sdk::AmfReference"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_reference(index: usize) -> *mut flight_sdk::AmfReference {
    return Box::into_raw(Box::new(flight_sdk::AmfReference { index }));
}

#[doc = "flight-ffi contract|Creates a switch holding a copy of the AMF3 value, for writing it inside AMF0. NULL returns NULL. Release it with flight_free_amf_switch."]
#[doc = "flight-ffi ownership|owned-return|flight_free_amf_switch|flight_sdk::AmfSwitch"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_amf_switch(value: *const flight_sdk::AmfValue) -> *mut flight_sdk::AmfSwitch {
    if value.is_null() {
        return std::ptr::null_mut();
    }
    return Box::into_raw(Box::new(flight_sdk::AmfSwitch {
        value: Box::new(unsafe { (*value).clone() }),
    }));
}

// A member from a borrowed name and value; None for a NULL name or value or invalid UTF-8.
unsafe fn ffi_amf_member(
    name: *const std::ffi::c_char,
    value: *const flight_sdk::AmfValue,
) -> Option<flight_sdk::AmfMember> {
    if value.is_null() {
        return None;
    }
    let name = unsafe { ffi_c_str(name) }?;
    return Some(flight_sdk::AmfMember {
        name: name.to_string(),
        value: unsafe { (*value).clone() },
    });
}
