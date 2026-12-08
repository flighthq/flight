// The big-endian byte reader and writer both AMF versions share. The reader records the first failure
// with its offset, so a decode returns null and its explainer reports why.
import { decodeUTF8, encodeUTF8 } from '@flighthq/encoding/contract';

import { AmfDecodeFailureReason, AmfEncodeFailureReason } from './types.ts';
import type { AmfDecodeExplanation } from './types.ts';

export interface AmfByteReader {
  data: Readonly<Uint8Array>;
  depth: number;
  failure: AmfDecodeFailureReason;
  failureOffset: number;
  failureTypeName: string;
  position: number;
  view: DataView;
}

export interface AmfByteWriter {
  bytes: number[];
  depth: number;
  failure: AmfEncodeFailureReason;
}

export function createAmfByteReader(data: Readonly<Uint8Array>, offset: number): AmfByteReader {
  return {
    data,
    depth: 0,
    failure: AmfDecodeFailureReason.None,
    failureOffset: 0,
    failureTypeName: '',
    position: offset,
    view: new DataView(data.buffer, data.byteOffset, data.byteLength),
  };
}

export function createAmfByteWriter(): AmfByteWriter {
  return { bytes: [], depth: 0, failure: AmfEncodeFailureReason.None };
}

export function createAmfDecodeExplanation(reader: Readonly<AmfByteReader>): AmfDecodeExplanation {
  return { offset: reader.failureOffset, reason: reader.failure, typeName: reader.failureTypeName };
}

// Enters one nesting level; false once the nesting limit is passed.
export function enterAmfRead(reader: AmfByteReader, offset: number): boolean {
  reader.depth += 1;
  if (reader.depth > AMF_NESTING_LIMIT) return failAmfRead(reader, AmfDecodeFailureReason.NestingTooDeep, offset);
  return true;
}

export function enterAmfWrite(writer: AmfByteWriter): boolean {
  writer.depth += 1;
  if (writer.depth > AMF_NESTING_LIMIT) return failAmfWrite(writer, AmfEncodeFailureReason.NestingTooDeep);
  return true;
}

// Records the first failure and its offset; later failures while unwinding keep the first.
export function failAmfRead(reader: AmfByteReader, reason: AmfDecodeFailureReason, offset: number): boolean {
  if (reader.failure === AmfDecodeFailureReason.None) {
    reader.failure = reason;
    reader.failureOffset = offset;
  }
  return false;
}

export function failAmfWrite(writer: AmfByteWriter, reason: AmfEncodeFailureReason): boolean {
  if (writer.failure === AmfEncodeFailureReason.None) writer.failure = reason;
  return false;
}

export function getAmfWriterBytes(writer: Readonly<AmfByteWriter>): Uint8Array {
  return Uint8Array.from(writer.bytes);
}

// Whether `count` more bytes remain; records `Truncated` at `offset` when they do not.
export function hasAmfBytes(reader: AmfByteReader, count: number, offset: number): boolean {
  if (reader.data.length - reader.position < count) {
    return failAmfRead(reader, AmfDecodeFailureReason.Truncated, offset);
  }
  return true;
}

export function readAmfBytes(reader: AmfByteReader, count: number): Uint8Array | null {
  if (!hasAmfBytes(reader, count, reader.position)) return null;
  const bytes = reader.data.slice(reader.position, reader.position + count);
  reader.position += count;
  return bytes;
}

export function readAmfF64(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 8, reader.position)) return null;
  const value = reader.view.getFloat64(reader.position);
  reader.position += 8;
  return value;
}

export function readAmfI16(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 2, reader.position)) return null;
  const value = reader.view.getInt16(reader.position);
  reader.position += 2;
  return value;
}

export function readAmfI32(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 4, reader.position)) return null;
  const value = reader.view.getInt32(reader.position);
  reader.position += 4;
  return value;
}

export function readAmfU16(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 2, reader.position)) return null;
  const value = reader.view.getUint16(reader.position);
  reader.position += 2;
  return value;
}

export function readAmfU32(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 4, reader.position)) return null;
  const value = reader.view.getUint32(reader.position);
  reader.position += 4;
  return value;
}

export function readAmfU8(reader: AmfByteReader): number | null {
  if (!hasAmfBytes(reader, 1, reader.position)) return null;
  const value = reader.data[reader.position];
  reader.position += 1;
  return value;
}

// Reads `count` bytes of strict UTF-8. Bytes that are not valid UTF-8 decode with replacement
// characters, which re-encode differently, so the round trip is the validity check.
export function readAmfUtf8(reader: AmfByteReader, count: number): string | null {
  const offset = reader.position;
  if (!hasAmfBytes(reader, count, offset)) return null;
  const text = decodeUTF8(reader.data, offset, count);
  const encoded = encodeUTF8(text);
  let valid = encoded.length === count;
  for (let i = 0; valid && i < count; i++) valid = encoded[i] === reader.data[offset + i];
  if (!valid) {
    failAmfRead(reader, AmfDecodeFailureReason.InvalidUtf8, offset);
    return null;
  }
  reader.position += count;
  return text;
}

export function writeAmfBytes(writer: AmfByteWriter, bytes: Readonly<Uint8Array>): void {
  for (let i = 0; i < bytes.length; i++) writer.bytes.push(bytes[i]);
}

export function writeAmfF64(writer: AmfByteWriter, value: number): void {
  scratchView.setFloat64(0, value);
  for (let i = 0; i < 8; i++) writer.bytes.push(scratchView.getUint8(i));
}

export function writeAmfU16(writer: AmfByteWriter, value: number): void {
  writer.bytes.push((value >>> 8) & 0xff, value & 0xff);
}

export function writeAmfU32(writer: AmfByteWriter, value: number): void {
  writer.bytes.push((value >>> 24) & 0xff, (value >>> 16) & 0xff, (value >>> 8) & 0xff, value & 0xff);
}

export function writeAmfU8(writer: AmfByteWriter, value: number): void {
  writer.bytes.push(value & 0xff);
}

// Values nest at most this deep; deeper input is refused rather than exhausting the stack.
export const AMF_NESTING_LIMIT = 128;
const scratchView = new DataView(new ArrayBuffer(8));
