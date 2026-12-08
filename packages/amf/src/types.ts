// An associative array member, an object member, or a dynamic member: a name and its value.
export interface AmfMember {
  name: string;
  value: AmfValue;
}

// An array with an ordered dense part and named associative members. An AMF0 strict array has only the
// dense part and an AMF0 ECMA array only the associative part; an AMF3 array may have both.
export interface AmfArray {
  associative: AmfMember[];
  dense: AmfValue[];
}

// An AMF3 byte array.
export interface AmfByteArray {
  bytes: Uint8Array;
}

// How a decode stopped. `None` means the bytes decoded.
export const AmfDecodeFailureReason = {
  None: 0,
  // An AMF3 object is externalizable: its payload is defined by its class, not by the format.
  Externalizable: 1,
  // A string, member name or XML text is not valid UTF-8.
  InvalidUtf8: 2,
  // Values nest deeper than the nesting limit.
  NestingTooDeep: 3,
  // The start offset lies past the end of the bytes.
  OffsetOutOfRange: 4,
  // A reference names an entry its table does not hold.
  ReferenceOutOfRange: 5,
  // The bytes end inside a value.
  Truncated: 6,
  // A byte that does not start a value appears where a value marker is expected.
  UnknownMarker: 7,
  // An AMF0 marker the format reserves or declares unsupported (movie clip, unsupported, record set).
  UnsupportedMarker: 8,
} as const;

export type AmfDecodeFailureReason = (typeof AmfDecodeFailureReason)[keyof typeof AmfDecodeFailureReason];

// Where and why a decode stopped. `offset` is the byte at which the failing item starts; `typeName` is
// the class name of a refused externalizable object and empty otherwise.
export interface AmfDecodeExplanation {
  offset: number;
  reason: AmfDecodeFailureReason;
  typeName: string;
}

// A decoded value and the offset just past its last byte, where the next value starts. References in
// `value` index the reference table this decode built.
export interface AmfDecodeResult {
  end: number;
  value: AmfValue;
}

// An AMF3 dictionary: ordered key and value pairs whose keys are any values.
export interface AmfDictionary {
  entries: AmfDictionaryEntry[];
  hasWeakKeys: boolean;
}

export interface AmfDictionaryEntry {
  key: AmfValue;
  value: AmfValue;
}

export interface AmfDoubleVector {
  isFixed: boolean;
  values: number[];
}

// Why an encode wrote nothing. `None` means the value encodes.
export const AmfEncodeFailureReason = {
  None: 0,
  // AMF0 has no form for the value: an `Integer`, XML, a byte array, a vector, a dictionary, an array
  // with both parts, or an object that is neither anonymous and dynamic nor typed and sealed. Wrap it in
  // a `Switch` to write it as AMF3.
  Amf3OnlyValue: 1,
  // A sealed object carries dynamic members, which no AMF form can hold.
  DynamicMembersOnSealedObject: 2,
  // An associative or dynamic member has an empty name, which the format reads as the end of the
  // members.
  EmptyMemberName: 3,
  // A string, byte array, collection, member count or reference index is larger than the format can
  // record.
  LengthOverflow: 4,
  // Values nest deeper than the nesting limit.
  NestingTooDeep: 5,
  // A reference names a value its scope has not written yet.
  ReferenceOutOfRange: 6,
  // A `Switch` appears inside AMF3, where the switch marker does not exist.
  SwitchOutsideAmf0: 7,
} as const;

export type AmfEncodeFailureReason = (typeof AmfEncodeFailureReason)[keyof typeof AmfEncodeFailureReason];

// Why an encode wrote nothing.
export interface AmfEncodeExplanation {
  reason: AmfEncodeFailureReason;
}

// Signed 32-bit values.
export interface AmfIntVector {
  isFixed: boolean;
  values: number[];
}

// An object as plain data. `typeName` is the class name the bytes carry, empty for an anonymous object;
// no class is looked up or instantiated. Sealed members are those the class declares, in declaration
// order; dynamic members are added per instance and exist only when `isDynamic`.
export interface AmfObject {
  dynamicMembers: AmfMember[];
  isDynamic: boolean;
  sealedMembers: AmfMember[];
  typeName: string;
}

// An AMF3 object vector; `typeName` is the element class name the bytes carry, empty for `*`.
export interface AmfObjectVector {
  isFixed: boolean;
  typeName: string;
  values: AmfValue[];
}

// Unsigned 32-bit values.
export interface AmfUintVector {
  isFixed: boolean;
  values: number[];
}

// A reference to a complex value written earlier in the same scope, by its index in the scope's reference
// table. The value it names may be one of its own ancestors, so references carry shared and cyclic object
// graphs. getAmf0ReferenceTarget and getAmf3ReferenceTarget resolve it.
export interface AmfReference {
  index: number;
}

// An AMF3 value inside AMF0 data, behind the switch marker. The value starts its own AMF3 reference scope.
export interface AmfSwitch {
  value: AmfValue;
}

// One AMF value as plain data. AMF0 and AMF3 decode into, and encode from, this one vocabulary.
// `Integer` is an AMF3 29-bit integer, `Number` an IEEE-754 double, and `Date` milliseconds since the
// Unix epoch in UTC. A `Reference` names a complex value written earlier in its scope; a `Switch` holds an
// AMF3 value inside AMF0.
export type AmfValue =
  | { kind: 'Undefined' }
  | { kind: 'Null' }
  | { kind: 'Boolean'; value: boolean }
  | { kind: 'Integer'; value: number }
  | { kind: 'Number'; value: number }
  | { kind: 'String'; value: string }
  | { kind: 'Date'; value: number }
  | { kind: 'XmlDocument'; value: string }
  | { kind: 'Xml'; value: string }
  | { kind: 'Array'; value: AmfArray }
  | { kind: 'Object'; value: AmfObject }
  | { kind: 'ByteArray'; value: AmfByteArray }
  | { kind: 'IntVector'; value: AmfIntVector }
  | { kind: 'UintVector'; value: AmfUintVector }
  | { kind: 'DoubleVector'; value: AmfDoubleVector }
  | { kind: 'ObjectVector'; value: AmfObjectVector }
  | { kind: 'Dictionary'; value: AmfDictionary }
  | { kind: 'Reference'; value: AmfReference }
  | { kind: 'Switch'; value: AmfSwitch };
