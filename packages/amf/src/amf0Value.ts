import { encodeUTF8 } from '@flighthq/encoding/contract';

import { decodeAmf3ValueWithReader, writeAmf3ValueWithFreshTables } from './amf3Value.ts';
import {
  createAmfByteReader,
  createAmfByteWriter,
  createAmfDecodeExplanation,
  enterAmfRead,
  enterAmfWrite,
  failAmfRead,
  failAmfWrite,
  getAmfWriterBytes,
  readAmfF64,
  readAmfI16,
  readAmfU16,
  readAmfU32,
  readAmfU8,
  readAmfUtf8,
  writeAmfBytes,
  writeAmfF64,
  writeAmfU16,
  writeAmfU32,
  writeAmfU8,
} from './internal.ts';
import type { AmfByteReader, AmfByteWriter } from './internal.ts';
import { AmfDecodeFailureReason, AmfEncodeFailureReason } from './types.ts';
import type { AmfDecodeExplanation, AmfDecodeResult, AmfEncodeExplanation, AmfMember, AmfValue } from './types.ts';

// Reads one AMF0 value at `offset` with an empty reference table. References decode as `Reference` values
// indexing the table this call builds: every anonymous object, typed object, ECMA array and strict array
// read inline, in the order their markers appear. An anonymous object decodes as a dynamic object, a typed
// object as a sealed object with its class name, a strict array as the dense part and an ECMA array as the
// associative part of an AmfArray. A value behind the AMF3 switch marker decodes as a `Switch` holding the
// AMF3 value, with its own reference tables. Returns null for malformed or unsupported input;
// explainAmf0ValueDecode reports why.
export function decodeAmf0Value(data: Readonly<Uint8Array>, offset: number): AmfDecodeResult | null {
  return decodeAmf0ValueWithReader(createAmfByteReader(data, offset));
}

// Encodes `value` as AMF0 with an empty reference table. Objects and arrays are written inline, and a
// `Reference` is written as a reference to the object or array at its index in the order they are
// written. A `Switch` is written behind the AMF3 switch marker with fresh AMF3 tables. Returns null when
// the value cannot be encoded, including a value only AMF3 represents outside a `Switch`;
// explainAmf0ValueEncode reports why.
export function encodeAmf0Value(value: Readonly<AmfValue>): Uint8Array | null {
  const writer = createAmfByteWriter();
  if (!writeAmf0Value(writer, { count: 0 }, value)) return null;
  return getAmfWriterBytes(writer);
}

// Why decodeAmf0Value returned null at `offset`, or reason `None` when it decodes.
export function explainAmf0ValueDecode(data: Readonly<Uint8Array>, offset: number): AmfDecodeExplanation {
  const reader = createAmfByteReader(data, offset);
  decodeAmf0ValueWithReader(reader);
  return createAmfDecodeExplanation(reader);
}

// Why encodeAmf0Value refuses `value`, or reason `None` when it encodes.
export function explainAmf0ValueEncode(value: Readonly<AmfValue>): AmfEncodeExplanation {
  const writer = createAmfByteWriter();
  writeAmf0Value(writer, { count: 0 }, value);
  return { reason: writer.failure };
}

interface Amf0References {
  count: number;
}

function decodeAmf0ValueWithReader(reader: AmfByteReader): AmfDecodeResult | null {
  if (reader.position > reader.data.length) {
    failAmfRead(reader, AmfDecodeFailureReason.OffsetOutOfRange, reader.position);
    return null;
  }
  const value = readAmf0Value(reader, { count: 0 });
  if (value === null) return null;
  return { end: reader.position, value };
}

// Reads name and value pairs up to the empty name and object-end marker.
function readAmf0Members(reader: AmfByteReader, references: Amf0References): AmfMember[] | null {
  const members: AmfMember[] = [];
  for (;;) {
    const name = readAmf0ShortString(reader);
    if (name === null) return null;
    if (name === '') {
      const offset = reader.position;
      const end = readAmfU8(reader);
      if (end === null) return null;
      if (end !== AMF0_OBJECT_END) {
        failAmfRead(reader, AmfDecodeFailureReason.UnknownMarker, offset);
        return null;
      }
      return members;
    }
    const value = readAmf0Value(reader, references);
    if (value === null) return null;
    members.push({ name, value });
  }
}

function readAmf0ShortString(reader: AmfByteReader): string | null {
  const length = readAmfU16(reader);
  return length === null ? null : readAmfUtf8(reader, length);
}

function readAmf0Value(reader: AmfByteReader, references: Amf0References): AmfValue | null {
  const offset = reader.position;
  if (!enterAmfRead(reader, offset)) return null;
  const value = readAmf0ValueBody(reader, references, offset);
  reader.depth -= 1;
  return value;
}

function readAmf0ValueBody(reader: AmfByteReader, references: Amf0References, offset: number): AmfValue | null {
  const marker = readAmfU8(reader);
  if (marker === null) return null;
  switch (marker) {
    case 0x00: {
      const value = readAmfF64(reader);
      return value === null ? null : { kind: 'Number', value };
    }
    case 0x01: {
      const value = readAmfU8(reader);
      return value === null ? null : { kind: 'Boolean', value: value !== 0 };
    }
    case 0x02: {
      const value = readAmf0ShortString(reader);
      return value === null ? null : { kind: 'String', value };
    }
    case 0x03: {
      references.count += 1;
      const dynamicMembers = readAmf0Members(reader, references);
      if (dynamicMembers === null) return null;
      return { kind: 'Object', value: { dynamicMembers, isDynamic: true, sealedMembers: [], typeName: '' } };
    }
    case 0x05:
      return { kind: 'Null' };
    case 0x06:
      return { kind: 'Undefined' };
    case 0x07: {
      const index = readAmfU16(reader);
      if (index === null) return null;
      if (index >= references.count) {
        failAmfRead(reader, AmfDecodeFailureReason.ReferenceOutOfRange, offset);
        return null;
      }
      return { kind: 'Reference', value: { index } };
    }
    case 0x08: {
      // The ECMA array count is a hint; the members end at the object-end marker.
      if (readAmfU32(reader) === null) return null;
      references.count += 1;
      const associative = readAmf0Members(reader, references);
      if (associative === null) return null;
      return { kind: 'Array', value: { associative, dense: [] } };
    }
    case 0x0a: {
      const count = readAmfU32(reader);
      if (count === null) return null;
      references.count += 1;
      const dense: AmfValue[] = [];
      for (let i = 0; i < count; i++) {
        const item = readAmf0Value(reader, references);
        if (item === null) return null;
        dense.push(item);
      }
      return { kind: 'Array', value: { associative: [], dense } };
    }
    case 0x0b: {
      const milliseconds = readAmfF64(reader);
      // The time-zone field is reserved and carries no meaning; dates are UTC.
      if (milliseconds === null || readAmfI16(reader) === null) return null;
      return { kind: 'Date', value: milliseconds };
    }
    case 0x0c:
    case 0x0f: {
      const length = readAmfU32(reader);
      if (length === null) return null;
      const text = readAmfUtf8(reader, length);
      if (text === null) return null;
      return marker === 0x0c ? { kind: 'String', value: text } : { kind: 'XmlDocument', value: text };
    }
    case 0x10: {
      const typeName = readAmf0ShortString(reader);
      if (typeName === null) return null;
      references.count += 1;
      const sealedMembers = readAmf0Members(reader, references);
      if (sealedMembers === null) return null;
      return { kind: 'Object', value: { dynamicMembers: [], isDynamic: false, sealedMembers, typeName } };
    }
    case 0x11: {
      const result = decodeAmf3ValueWithReader(reader);
      return result === null ? null : { kind: 'Switch', value: { value: result.value } };
    }
    case 0x04:
    case 0x0d:
    case 0x0e:
      failAmfRead(reader, AmfDecodeFailureReason.UnsupportedMarker, offset);
      return null;
    default:
      failAmfRead(reader, AmfDecodeFailureReason.UnknownMarker, offset);
      return null;
  }
}

function writeAmf0LongString(writer: AmfByteWriter, text: string): boolean {
  const bytes = encodeUTF8(text);
  if (bytes.length > 0xffff_ffff) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
  writeAmfU32(writer, bytes.length);
  writeAmfBytes(writer, bytes);
  return true;
}

function writeAmf0Members(
  writer: AmfByteWriter,
  references: Amf0References,
  members: readonly Readonly<AmfMember>[],
): boolean {
  for (const member of members) {
    if (member.name === '') return failAmfWrite(writer, AmfEncodeFailureReason.EmptyMemberName);
    if (!writeAmf0ShortString(writer, member.name) || !writeAmf0Value(writer, references, member.value)) return false;
  }
  writeAmf0ShortString(writer, '');
  writeAmfU8(writer, AMF0_OBJECT_END);
  return true;
}

function writeAmf0ShortString(writer: AmfByteWriter, text: string): boolean {
  const bytes = encodeUTF8(text);
  if (bytes.length > AMF0_SHORT_LENGTH_MAX) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
  writeAmfU16(writer, bytes.length);
  writeAmfBytes(writer, bytes);
  return true;
}

function writeAmf0Value(writer: AmfByteWriter, references: Amf0References, value: Readonly<AmfValue>): boolean {
  if (!enterAmfWrite(writer)) return false;
  const written = writeAmf0ValueBody(writer, references, value);
  writer.depth -= 1;
  return written;
}

function writeAmf0ValueBody(writer: AmfByteWriter, references: Amf0References, value: Readonly<AmfValue>): boolean {
  switch (value.kind) {
    case 'Undefined':
      writeAmfU8(writer, 0x06);
      return true;
    case 'Null':
      writeAmfU8(writer, 0x05);
      return true;
    case 'Boolean':
      writeAmfU8(writer, 0x01);
      writeAmfU8(writer, value.value ? 1 : 0);
      return true;
    case 'Number':
      writeAmfU8(writer, 0x00);
      writeAmfF64(writer, value.value);
      return true;
    case 'String': {
      const bytes = encodeUTF8(value.value);
      if (bytes.length <= AMF0_SHORT_LENGTH_MAX) {
        writeAmfU8(writer, 0x02);
        writeAmfU16(writer, bytes.length);
      } else {
        writeAmfU8(writer, 0x0c);
        writeAmfU32(writer, bytes.length);
      }
      writeAmfBytes(writer, bytes);
      return true;
    }
    case 'Date':
      writeAmfU8(writer, 0x0b);
      writeAmfF64(writer, value.value);
      writeAmfU16(writer, 0);
      return true;
    case 'XmlDocument':
      writeAmfU8(writer, 0x0f);
      return writeAmf0LongString(writer, value.value);
    case 'Array': {
      const array = value.value;
      if (array.associative.length === 0) {
        writeAmfU8(writer, 0x0a);
        writeAmfU32(writer, array.dense.length);
        references.count += 1;
        for (const item of array.dense) {
          if (!writeAmf0Value(writer, references, item)) return false;
        }
        return true;
      }
      if (array.dense.length === 0) {
        writeAmfU8(writer, 0x08);
        writeAmfU32(writer, array.associative.length);
        references.count += 1;
        return writeAmf0Members(writer, references, array.associative);
      }
      return failAmfWrite(writer, AmfEncodeFailureReason.Amf3OnlyValue);
    }
    case 'Object': {
      const object = value.value;
      if (!object.isDynamic && object.dynamicMembers.length > 0) {
        return failAmfWrite(writer, AmfEncodeFailureReason.DynamicMembersOnSealedObject);
      }
      if (object.typeName === '' && object.isDynamic && object.sealedMembers.length === 0) {
        writeAmfU8(writer, 0x03);
        references.count += 1;
        return writeAmf0Members(writer, references, object.dynamicMembers);
      }
      if (object.typeName !== '' && !object.isDynamic) {
        writeAmfU8(writer, 0x10);
        if (!writeAmf0ShortString(writer, object.typeName)) return false;
        references.count += 1;
        return writeAmf0Members(writer, references, object.sealedMembers);
      }
      return failAmfWrite(writer, AmfEncodeFailureReason.Amf3OnlyValue);
    }
    case 'Reference': {
      const index = value.value.index;
      if (!Number.isInteger(index) || index < 0 || index >= references.count) {
        return failAmfWrite(writer, AmfEncodeFailureReason.ReferenceOutOfRange);
      }
      if (index > 0xffff) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
      writeAmfU8(writer, 0x07);
      writeAmfU16(writer, index);
      return true;
    }
    case 'Switch':
      writeAmfU8(writer, 0x11);
      return writeAmf3ValueWithFreshTables(writer, value.value.value);
    default:
      return failAmfWrite(writer, AmfEncodeFailureReason.Amf3OnlyValue);
  }
}

const AMF0_OBJECT_END = 0x09;
const AMF0_SHORT_LENGTH_MAX = 0xffff;
