import { encodeUTF8 } from '@flighthq/encoding/contract';

import {
  createAmfByteReader,
  createAmfByteWriter,
  createAmfDecodeExplanation,
  enterAmfRead,
  enterAmfWrite,
  failAmfRead,
  failAmfWrite,
  getAmfWriterBytes,
  hasAmfBytes,
  readAmfBytes,
  readAmfF64,
  readAmfI32,
  readAmfU32,
  readAmfU8,
  readAmfUtf8,
  writeAmfBytes,
  writeAmfF64,
  writeAmfU32,
  writeAmfU8,
} from './internal.ts';
import type { AmfByteReader, AmfByteWriter } from './internal.ts';
import { AmfDecodeFailureReason, AmfEncodeFailureReason } from './types.ts';
import type {
  AmfDecodeExplanation,
  AmfDecodeResult,
  AmfDictionaryEntry,
  AmfEncodeExplanation,
  AmfMember,
  AmfObject,
  AmfValue,
} from './types.ts';

// Reads one AMF3 value at `offset` with empty string, object and traits reference tables. References to
// complex values decode as `Reference` values indexing the object table this call builds: every array,
// object, date, XML document, XML, byte array, vector and dictionary read inline, in the order their
// markers appear. Returns null for malformed or externalizable input; explainAmf3ValueDecode reports why.
export function decodeAmf3Value(data: Readonly<Uint8Array>, offset: number): AmfDecodeResult | null {
  return decodeAmf3ValueWithReader(createAmfByteReader(data, offset));
}

// Reads one AMF3 value at the reader's position with fresh reference tables, as a top-level value or
// after the AMF0 switch marker.
export function decodeAmf3ValueWithReader(reader: AmfByteReader): AmfDecodeResult | null {
  if (reader.position > reader.data.length) {
    failAmfRead(reader, AmfDecodeFailureReason.OffsetOutOfRange, reader.position);
    return null;
  }
  const tables: Amf3ReadTables = { objectCount: 0, strings: [], traits: [] };
  const value = readAmf3Value(reader, tables);
  if (value === null) return null;
  return { end: reader.position, value };
}

// Encodes `value` as AMF3 with empty reference tables. Repeated strings and object traits are written as
// references; every other complex value is written inline, and a `Reference` is written as a reference to
// the complex value at its index in the order they are written. An `Integer` outside the 29-bit AMF3
// range is written as a double. Returns null when the value cannot be encoded; explainAmf3ValueEncode
// reports why.
export function encodeAmf3Value(value: Readonly<AmfValue>): Uint8Array | null {
  const writer = createAmfByteWriter();
  if (!writeAmf3ValueWithFreshTables(writer, value)) return null;
  return getAmfWriterBytes(writer);
}

// Why decodeAmf3Value returned null at `offset`, or reason `None` when it decodes.
export function explainAmf3ValueDecode(data: Readonly<Uint8Array>, offset: number): AmfDecodeExplanation {
  const reader = createAmfByteReader(data, offset);
  decodeAmf3ValueWithReader(reader);
  return createAmfDecodeExplanation(reader);
}

// Why encodeAmf3Value refuses `value`, or reason `None` when it encodes.
export function explainAmf3ValueEncode(value: Readonly<AmfValue>): AmfEncodeExplanation {
  const writer = createAmfByteWriter();
  writeAmf3ValueWithFreshTables(writer, value);
  return { reason: writer.failure };
}

// Writes one value as AMF3 with fresh reference tables, as a top-level value or after the AMF0 switch
// marker.
export function writeAmf3ValueWithFreshTables(writer: AmfByteWriter, value: Readonly<AmfValue>): boolean {
  const tables: Amf3WriteTables = { objects: [], strings: new Map(), traits: [] };
  return writeAmf3Value(writer, tables, value);
}

interface Amf3ReadTables {
  objectCount: number;
  strings: string[];
  traits: Amf3Traits[];
}

interface Amf3Traits {
  isDynamic: boolean;
  isExternalizable: boolean;
  sealedNames: string[];
  typeName: string;
}

interface Amf3WriteTables {
  // The marker of each complex value written inline, in reference-table order; a reference repeats its
  // target's marker.
  objects: number[];
  strings: Map<string, number>;
  traits: Amf3Traits[];
}

// Reads a U29 header that is either a reference (low bit clear) to an object-table entry, returned as a
// `Reference` in `value`, or an inline value whose remaining bits are returned in `inline`.
function readAmf3ObjectHeader(
  reader: AmfByteReader,
  tables: Readonly<Amf3ReadTables>,
  offset: number,
): { inline: number; value: AmfValue | null } | null {
  const header = readAmf3U29(reader);
  if (header === null) return null;
  if ((header & 1) === 1) return { inline: header >>> 1, value: null };
  const index = header >>> 1;
  if (index >= tables.objectCount) {
    failAmfRead(reader, AmfDecodeFailureReason.ReferenceOutOfRange, offset);
    return null;
  }
  return { inline: 0, value: { kind: 'Reference', value: { index } } };
}

function readAmf3Object(reader: AmfByteReader, tables: Amf3ReadTables, offset: number): AmfValue | null {
  const head = readAmf3ObjectHeader(reader, tables, offset);
  if (head === null) return null;
  if (head.value !== null) return head.value;
  const header = head.inline;
  let traits: Amf3Traits;
  if ((header & 1) === 0) {
    const found = tables.traits[header >>> 1];
    if (found === undefined) {
      failAmfRead(reader, AmfDecodeFailureReason.ReferenceOutOfRange, offset);
      return null;
    }
    traits = found;
  } else {
    const isExternalizable = (header & 2) !== 0;
    const isDynamic = (header & 4) !== 0;
    const sealedCount = header >>> 3;
    const typeName = readAmf3String(reader, tables);
    if (typeName === null) return null;
    const sealedNames: string[] = [];
    for (let i = 0; i < sealedCount; i++) {
      const name = readAmf3String(reader, tables);
      if (name === null) return null;
      sealedNames.push(name);
    }
    traits = { isDynamic, isExternalizable, sealedNames, typeName };
    tables.traits.push(traits);
  }
  if (traits.isExternalizable) {
    failAmfRead(reader, AmfDecodeFailureReason.Externalizable, offset);
    reader.failureTypeName = traits.typeName;
    return null;
  }
  tables.objectCount += 1;
  const sealedMembers: AmfMember[] = [];
  for (const name of traits.sealedNames) {
    const value = readAmf3Value(reader, tables);
    if (value === null) return null;
    sealedMembers.push({ name, value });
  }
  const dynamicMembers: AmfMember[] = [];
  if (traits.isDynamic) {
    for (;;) {
      const name = readAmf3String(reader, tables);
      if (name === null) return null;
      if (name === '') break;
      const value = readAmf3Value(reader, tables);
      if (value === null) return null;
      dynamicMembers.push({ name, value });
    }
  }
  const object: AmfObject = { dynamicMembers, isDynamic: traits.isDynamic, sealedMembers, typeName: traits.typeName };
  return { kind: 'Object', value: object };
}

function readAmf3String(reader: AmfByteReader, tables: Amf3ReadTables): string | null {
  const offset = reader.position;
  const header = readAmf3U29(reader);
  if (header === null) return null;
  if ((header & 1) === 0) {
    const text = tables.strings[header >>> 1];
    if (text === undefined) {
      failAmfRead(reader, AmfDecodeFailureReason.ReferenceOutOfRange, offset);
      return null;
    }
    return text;
  }
  const text = readAmfUtf8(reader, header >>> 1);
  if (text === null) return null;
  if (text !== '') tables.strings.push(text);
  return text;
}

function readAmf3U29(reader: AmfByteReader): number | null {
  let value = 0;
  for (let i = 0; i < 3; i++) {
    const byte = readAmfU8(reader);
    if (byte === null) return null;
    if ((byte & 0x80) === 0) return ((value << 7) | byte) >>> 0;
    value = (value << 7) | (byte & 0x7f);
  }
  const byte = readAmfU8(reader);
  if (byte === null) return null;
  return ((value << 8) | byte) >>> 0;
}

function readAmf3Value(reader: AmfByteReader, tables: Amf3ReadTables): AmfValue | null {
  const offset = reader.position;
  if (!enterAmfRead(reader, offset)) return null;
  const value = readAmf3ValueBody(reader, tables, offset);
  reader.depth -= 1;
  return value;
}

function readAmf3ValueBody(reader: AmfByteReader, tables: Amf3ReadTables, offset: number): AmfValue | null {
  const marker = readAmfU8(reader);
  if (marker === null) return null;
  if (marker === 0x0a) return readAmf3Object(reader, tables, offset);
  switch (marker) {
    case 0x00:
      return { kind: 'Undefined' };
    case 0x01:
      return { kind: 'Null' };
    case 0x02:
      return { kind: 'Boolean', value: false };
    case 0x03:
      return { kind: 'Boolean', value: true };
    case 0x04: {
      const raw = readAmf3U29(reader);
      if (raw === null) return null;
      return { kind: 'Integer', value: (raw & 0x1000_0000) !== 0 ? raw - 0x2000_0000 : raw };
    }
    case 0x05: {
      const value = readAmfF64(reader);
      return value === null ? null : { kind: 'Number', value };
    }
    case 0x06: {
      const value = readAmf3String(reader, tables);
      return value === null ? null : { kind: 'String', value };
    }
    default:
      break;
  }
  if (marker > 0x11) {
    failAmfRead(reader, AmfDecodeFailureReason.UnknownMarker, offset);
    return null;
  }
  const head = readAmf3ObjectHeader(reader, tables, offset);
  if (head === null) return null;
  if (head.value !== null) return head.value;
  const inline = head.inline;
  tables.objectCount += 1;
  switch (marker) {
    case 0x07:
    case 0x0b: {
      const text = readAmfUtf8(reader, inline);
      if (text === null) return null;
      return marker === 0x07 ? { kind: 'XmlDocument', value: text } : { kind: 'Xml', value: text };
    }
    case 0x08: {
      const milliseconds = readAmfF64(reader);
      return milliseconds === null ? null : { kind: 'Date', value: milliseconds };
    }
    case 0x09: {
      const associative: AmfMember[] = [];
      for (;;) {
        const name = readAmf3String(reader, tables);
        if (name === null) return null;
        if (name === '') break;
        const value = readAmf3Value(reader, tables);
        if (value === null) return null;
        associative.push({ name, value });
      }
      const dense: AmfValue[] = [];
      for (let i = 0; i < inline; i++) {
        const item = readAmf3Value(reader, tables);
        if (item === null) return null;
        dense.push(item);
      }
      return { kind: 'Array', value: { associative, dense } };
    }
    case 0x0c: {
      const bytes = readAmfBytes(reader, inline);
      return bytes === null ? null : { kind: 'ByteArray', value: { bytes } };
    }
    case 0x0d:
    case 0x0e:
    case 0x0f: {
      const fixed = readAmfU8(reader);
      if (fixed === null) return null;
      const element = marker === 0x0f ? 8 : 4;
      if (!hasAmfBytes(reader, inline * element, reader.position)) return null;
      const values: number[] = [];
      for (let i = 0; i < inline; i++) {
        values.push(
          marker === 0x0d ? readAmfI32(reader)! : marker === 0x0e ? readAmfU32(reader)! : readAmfF64(reader)!,
        );
      }
      const vector = { isFixed: fixed !== 0, values };
      if (marker === 0x0d) return { kind: 'IntVector', value: vector };
      if (marker === 0x0e) return { kind: 'UintVector', value: vector };
      return { kind: 'DoubleVector', value: vector };
    }
    case 0x10: {
      const fixed = readAmfU8(reader);
      if (fixed === null) return null;
      const typeName = readAmf3String(reader, tables);
      if (typeName === null) return null;
      const values: AmfValue[] = [];
      for (let i = 0; i < inline; i++) {
        const item = readAmf3Value(reader, tables);
        if (item === null) return null;
        values.push(item);
      }
      return { kind: 'ObjectVector', value: { isFixed: fixed !== 0, typeName, values } };
    }
    default: {
      const weak = readAmfU8(reader);
      if (weak === null) return null;
      const entries: AmfDictionaryEntry[] = [];
      for (let i = 0; i < inline; i++) {
        const key = readAmf3Value(reader, tables);
        if (key === null) return null;
        const item = readAmf3Value(reader, tables);
        if (item === null) return null;
        entries.push({ key, value: item });
      }
      return { kind: 'Dictionary', value: { entries, hasWeakKeys: weak !== 0 } };
    }
  }
}

// Writes a complex value's marker, records it in the object table, and writes its inline length or
// count; false when the length exceeds the U29 range.
function writeAmf3ComplexHeader(
  writer: AmfByteWriter,
  tables: Amf3WriteTables,
  marker: number,
  length: number,
): boolean {
  writeAmfU8(writer, marker);
  tables.objects.push(marker);
  return writeAmf3InlineLength(writer, length);
}

// Writes a length or count with its inline flag; false when it exceeds the U29 range.
function writeAmf3InlineLength(writer: AmfByteWriter, length: number): boolean {
  if (length > AMF3_LENGTH_MAX) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
  writeAmf3U29(writer, length * 2 + 1);
  return true;
}

function writeAmf3MemberName(writer: AmfByteWriter, tables: Amf3WriteTables, name: string): boolean {
  if (name === '') return failAmfWrite(writer, AmfEncodeFailureReason.EmptyMemberName);
  return writeAmf3String(writer, tables, name);
}

function writeAmf3Object(writer: AmfByteWriter, tables: Amf3WriteTables, object: Readonly<AmfObject>): boolean {
  if (!object.isDynamic && object.dynamicMembers.length > 0) {
    return failAmfWrite(writer, AmfEncodeFailureReason.DynamicMembersOnSealedObject);
  }
  writeAmfU8(writer, 0x0a);
  const sealedNames = object.sealedMembers.map((member) => member.name);
  const index = tables.traits.findIndex(
    (traits) =>
      traits.typeName === object.typeName &&
      traits.isDynamic === object.isDynamic &&
      traits.sealedNames.length === sealedNames.length &&
      traits.sealedNames.every((name, i) => name === sealedNames[i]),
  );
  if (index >= 0) {
    writeAmf3U29(writer, index * 4 + 1);
  } else {
    if (sealedNames.length > AMF3_LENGTH_MAX >>> 3) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
    writeAmf3U29(writer, sealedNames.length * 16 + (object.isDynamic ? 8 : 0) + 3);
    if (!writeAmf3String(writer, tables, object.typeName)) return false;
    for (const name of sealedNames) {
      if (!writeAmf3String(writer, tables, name)) return false;
    }
    if (tables.traits.length <= AMF3_LENGTH_MAX >>> 1) {
      tables.traits.push({
        isDynamic: object.isDynamic,
        isExternalizable: false,
        sealedNames,
        typeName: object.typeName,
      });
    }
  }
  tables.objects.push(0x0a);
  for (const member of object.sealedMembers) {
    if (!writeAmf3Value(writer, tables, member.value)) return false;
  }
  if (object.isDynamic) {
    for (const member of object.dynamicMembers) {
      if (!writeAmf3MemberName(writer, tables, member.name) || !writeAmf3Value(writer, tables, member.value)) {
        return false;
      }
    }
    writeAmf3U29(writer, 1);
  }
  return true;
}

// Writes a string through the string table: the empty string inline, a repeat as a reference.
function writeAmf3String(writer: AmfByteWriter, tables: Amf3WriteTables, text: string): boolean {
  if (text === '') {
    writeAmf3U29(writer, 1);
    return true;
  }
  const index = tables.strings.get(text);
  if (index !== undefined) {
    writeAmf3U29(writer, index * 2);
    return true;
  }
  const bytes = encodeUTF8(text);
  if (!writeAmf3InlineLength(writer, bytes.length)) return false;
  writeAmfBytes(writer, bytes);
  if (tables.strings.size <= AMF3_LENGTH_MAX) tables.strings.set(text, tables.strings.size);
  return true;
}

function writeAmf3U29(writer: AmfByteWriter, value: number): void {
  const u29 = value & 0x1fff_ffff;
  if (u29 < 0x80) {
    writeAmfU8(writer, u29);
  } else if (u29 < 0x4000) {
    writeAmfU8(writer, (u29 >>> 7) | 0x80);
    writeAmfU8(writer, u29 & 0x7f);
  } else if (u29 < 0x20_0000) {
    writeAmfU8(writer, (u29 >>> 14) | 0x80);
    writeAmfU8(writer, ((u29 >>> 7) & 0x7f) | 0x80);
    writeAmfU8(writer, u29 & 0x7f);
  } else {
    writeAmfU8(writer, (u29 >>> 22) | 0x80);
    writeAmfU8(writer, ((u29 >>> 15) & 0x7f) | 0x80);
    writeAmfU8(writer, ((u29 >>> 8) & 0x7f) | 0x80);
    writeAmfU8(writer, u29 & 0xff);
  }
}

function writeAmf3Value(writer: AmfByteWriter, tables: Amf3WriteTables, value: Readonly<AmfValue>): boolean {
  if (!enterAmfWrite(writer)) return false;
  const written = writeAmf3ValueBody(writer, tables, value);
  writer.depth -= 1;
  return written;
}

function writeAmf3ValueBody(writer: AmfByteWriter, tables: Amf3WriteTables, value: Readonly<AmfValue>): boolean {
  switch (value.kind) {
    case 'Undefined':
      writeAmfU8(writer, 0x00);
      return true;
    case 'Null':
      writeAmfU8(writer, 0x01);
      return true;
    case 'Boolean':
      writeAmfU8(writer, value.value ? 0x03 : 0x02);
      return true;
    case 'Integer':
      if (Number.isInteger(value.value) && value.value >= AMF3_INTEGER_MIN && value.value <= AMF3_INTEGER_MAX) {
        writeAmfU8(writer, 0x04);
        writeAmf3U29(writer, value.value);
      } else {
        writeAmfU8(writer, 0x05);
        writeAmfF64(writer, value.value);
      }
      return true;
    case 'Number':
      writeAmfU8(writer, 0x05);
      writeAmfF64(writer, value.value);
      return true;
    case 'String':
      writeAmfU8(writer, 0x06);
      return writeAmf3String(writer, tables, value.value);
    case 'XmlDocument':
    case 'Xml': {
      const bytes = encodeUTF8(value.value);
      if (!writeAmf3ComplexHeader(writer, tables, value.kind === 'XmlDocument' ? 0x07 : 0x0b, bytes.length))
        return false;
      writeAmfBytes(writer, bytes);
      return true;
    }
    case 'Date':
      writeAmf3ComplexHeader(writer, tables, 0x08, 0);
      writeAmfF64(writer, value.value);
      return true;
    case 'Array': {
      if (!writeAmf3ComplexHeader(writer, tables, 0x09, value.value.dense.length)) return false;
      for (const member of value.value.associative) {
        if (!writeAmf3MemberName(writer, tables, member.name) || !writeAmf3Value(writer, tables, member.value)) {
          return false;
        }
      }
      writeAmf3U29(writer, 1);
      for (const item of value.value.dense) {
        if (!writeAmf3Value(writer, tables, item)) return false;
      }
      return true;
    }
    case 'Object':
      return writeAmf3Object(writer, tables, value.value);
    case 'ByteArray':
      if (!writeAmf3ComplexHeader(writer, tables, 0x0c, value.value.bytes.length)) return false;
      writeAmfBytes(writer, value.value.bytes);
      return true;
    case 'IntVector':
    case 'UintVector':
    case 'DoubleVector': {
      const marker = value.kind === 'IntVector' ? 0x0d : value.kind === 'UintVector' ? 0x0e : 0x0f;
      if (!writeAmf3ComplexHeader(writer, tables, marker, value.value.values.length)) return false;
      writeAmfU8(writer, value.value.isFixed ? 1 : 0);
      for (const item of value.value.values) {
        if (value.kind === 'DoubleVector') writeAmfF64(writer, item);
        else writeAmfU32(writer, item >>> 0);
      }
      return true;
    }
    case 'ObjectVector': {
      if (!writeAmf3ComplexHeader(writer, tables, 0x10, value.value.values.length)) return false;
      writeAmfU8(writer, value.value.isFixed ? 1 : 0);
      if (!writeAmf3String(writer, tables, value.value.typeName)) return false;
      for (const item of value.value.values) {
        if (!writeAmf3Value(writer, tables, item)) return false;
      }
      return true;
    }
    case 'Dictionary': {
      if (!writeAmf3ComplexHeader(writer, tables, 0x11, value.value.entries.length)) return false;
      writeAmfU8(writer, value.value.hasWeakKeys ? 1 : 0);
      for (const entry of value.value.entries) {
        if (!writeAmf3Value(writer, tables, entry.key) || !writeAmf3Value(writer, tables, entry.value)) return false;
      }
      return true;
    }
    case 'Reference': {
      const index = value.value.index;
      const marker = tables.objects[index];
      if (!Number.isInteger(index) || marker === undefined) {
        return failAmfWrite(writer, AmfEncodeFailureReason.ReferenceOutOfRange);
      }
      if (index > AMF3_LENGTH_MAX) return failAmfWrite(writer, AmfEncodeFailureReason.LengthOverflow);
      writeAmfU8(writer, marker);
      writeAmf3U29(writer, index * 2);
      return true;
    }
    case 'Switch':
      return failAmfWrite(writer, AmfEncodeFailureReason.SwitchOutsideAmf0);
  }
}

// The AMF3 integer range: a signed 29-bit value.
const AMF3_INTEGER_MAX = 0x0fff_ffff;
const AMF3_INTEGER_MIN = -0x1000_0000;
// Lengths, counts and reference indices are U29 values shifted left by one flag bit.
const AMF3_LENGTH_MAX = 0x0fff_ffff;
