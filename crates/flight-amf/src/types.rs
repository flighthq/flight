//! flight-compiler: target-native

use flight_entity::Uint8Array;

/// An associative array member, an object member, or a dynamic member: a name and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfMember {
    pub name: String,
    pub value: AmfValue,
}

/// An array with an ordered dense part and named associative members. An AMF0 strict array has
/// only the dense part and an AMF0 ECMA array only the associative part; an AMF3 array may have
/// both.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfArray {
    pub associative: Vec<AmfMember>,
    pub dense: Vec<AmfValue>,
}

/// An AMF3 byte array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmfByteArray {
    pub bytes: Box<Uint8Array>,
}

/// How a decode stopped. `None` means the bytes decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AmfDecodeFailureReason {
    None = 0,
    /// An AMF3 object is externalizable: its payload is defined by its class, not by the format.
    Externalizable = 1,
    /// A string, member name or XML text is not valid UTF-8.
    InvalidUtf8 = 2,
    /// Values nest deeper than the nesting limit.
    NestingTooDeep = 3,
    /// The start offset lies past the end of the bytes.
    OffsetOutOfRange = 4,
    /// A reference names an entry its table does not hold.
    ReferenceOutOfRange = 5,
    /// The bytes end inside a value.
    Truncated = 6,
    /// A byte that does not start a value appears where a value marker is expected.
    UnknownMarker = 7,
    /// An AMF0 marker the format reserves or declares unsupported (movie clip, unsupported,
    /// record set).
    UnsupportedMarker = 8,
}

/// Where and why a decode stopped. `offset` is the byte at which the failing item starts;
/// `type_name` is the class name of a refused externalizable object and empty otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmfDecodeExplanation {
    pub offset: usize,
    pub reason: AmfDecodeFailureReason,
    pub type_name: String,
}

/// A decoded value and the offset just past its last byte, where the next value starts.
/// References in `value` index the reference table this decode built.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfDecodeResult {
    pub end: usize,
    pub value: AmfValue,
}

/// An AMF3 dictionary: ordered key and value pairs whose keys are any values.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfDictionary {
    pub entries: Vec<AmfDictionaryEntry>,
    pub has_weak_keys: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AmfDictionaryEntry {
    pub key: AmfValue,
    pub value: AmfValue,
}

// flight-lint: allow(f64) AMF3 double vectors hold IEEE-754 binary64 values
#[derive(Clone, Debug, PartialEq)]
pub struct AmfDoubleVector {
    pub is_fixed: bool,
    pub values: Vec<f64>,
}

/// Why an encode wrote nothing. `None` means the value encodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AmfEncodeFailureReason {
    None = 0,
    /// AMF0 has no form for the value: an `Integer`, XML, a byte array, a vector, a dictionary, an
    /// array with both parts, or an object that is neither anonymous and dynamic nor typed and
    /// sealed. Wrap it in a `Switch` to write it as AMF3.
    Amf3OnlyValue = 1,
    /// A sealed object carries dynamic members, which no AMF form can hold.
    DynamicMembersOnSealedObject = 2,
    /// An associative or dynamic member has an empty name, which the format reads as the end of
    /// the members.
    EmptyMemberName = 3,
    /// A string, byte array, collection, member count or reference index is larger than the
    /// format can record.
    LengthOverflow = 4,
    /// Values nest deeper than the nesting limit.
    NestingTooDeep = 5,
    /// A reference names a value its scope has not written yet.
    ReferenceOutOfRange = 6,
    /// A `Switch` appears inside AMF3, where the switch marker does not exist.
    SwitchOutsideAmf0 = 7,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmfIntVector {
    pub is_fixed: bool,
    pub values: Vec<i32>,
}

/// An object as plain data. `type_name` is the class name the bytes carry, empty for an anonymous
/// object; no class is looked up or instantiated. Sealed members are those the class declares, in
/// declaration order; dynamic members are added per instance and exist only when `is_dynamic`.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfObject {
    pub dynamic_members: Vec<AmfMember>,
    pub is_dynamic: bool,
    pub sealed_members: Vec<AmfMember>,
    pub type_name: String,
}

/// An AMF3 object vector; `type_name` is the element class name the bytes carry, empty for `*`.
#[derive(Clone, Debug, PartialEq)]
pub struct AmfObjectVector {
    pub is_fixed: bool,
    pub type_name: String,
    pub values: Vec<AmfValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmfUintVector {
    pub is_fixed: bool,
    pub values: Vec<u32>,
}

/// A reference to a complex value written earlier in the same scope, by its index in the scope's
/// reference table. The value it names may be one of its own ancestors, so references carry shared
/// and cyclic object graphs. `get_amf0_reference_target` and `get_amf3_reference_target` resolve
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmfReference {
    pub index: usize,
}

/// An AMF3 value inside AMF0 data, behind the switch marker. The value starts its own AMF3
/// reference scope.
// flight-lint: allow(contract-vocabulary) AMF0 nests exactly one AMF3 value behind the switch marker; Box is the owned single child of the recursive plain-data value (TS `value: AmfValue`)
#[derive(Clone, Debug, PartialEq)]
pub struct AmfSwitch {
    pub value: Box<AmfValue>,
}

/// One AMF value as plain data. AMF0 and AMF3 decode into, and encode from, this one vocabulary.
/// `Integer` is an AMF3 29-bit integer, `Number` an IEEE-754 double, and `Date` milliseconds since
/// the Unix epoch in UTC. A `Reference` names a complex value written earlier in its scope; a
/// `Switch` holds an AMF3 value inside AMF0.
// flight-lint: allow(f64) AMF numbers and dates are IEEE-754 binary64 values on the wire
#[derive(Clone, Debug, PartialEq)]
pub enum AmfValue {
    Undefined,
    Null,
    Boolean(bool),
    Integer(i32),
    Number(f64),
    String(String),
    Date(f64),
    XmlDocument(String),
    Xml(String),
    Array(AmfArray),
    Object(AmfObject),
    ByteArray(AmfByteArray),
    IntVector(AmfIntVector),
    UintVector(AmfUintVector),
    DoubleVector(AmfDoubleVector),
    ObjectVector(AmfObjectVector),
    Dictionary(AmfDictionary),
    Reference(AmfReference),
    Switch(AmfSwitch),
}

/// Why an encode wrote nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmfEncodeExplanation {
    pub reason: AmfEncodeFailureReason,
}
