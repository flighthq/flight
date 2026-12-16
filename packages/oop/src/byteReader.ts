import type { ByteReader as ByteReaderRaw } from '@flighthq/buffer/contract';
import {
  createByteReader,
  hasByteReaderBytes,
  readByteReaderU16,
  readByteReaderU24,
  readByteReaderU24BigEndian,
  readByteReaderU32,
  readByteReaderU32BigEndian,
  readByteReaderU64,
  readByteReaderU8,
  skipByteReader,
} from '@flighthq/buffer/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ByteReader extends Entity {
  declare readonly raw: ByteReaderRaw;

  constructor(raw: ByteReaderRaw) {
    super(raw);
  }

  static create(bytes: Readonly<Uint8Array>, offset?: number): ByteReader {
    return new ByteReader(createByteReader(bytes, offset));
  }

  static override from(raw: ByteReaderRaw): ByteReader {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ByteReader(raw);
    if (wrapper instanceof ByteReader) return wrapper;
    throw new TypeError('Cannot create ByteReader: the entity already has a different wrapper');
  }

  get offset(): number {
    return this.raw.offset;
  }

  set offset(value: number) {
    this.raw.offset = value;
  }

  get view(): Readonly<Uint8Array> {
    return this.raw.view;
  }

  set view(value: Readonly<Uint8Array>) {
    this.raw.view = value;
  }

  hasBytes(count: number): boolean {
    return hasByteReaderBytes(this.raw, count);
  }

  readU16(): number {
    return readByteReaderU16(this.raw);
  }

  readU24(): number {
    return readByteReaderU24(this.raw);
  }

  readU24BigEndian(): number {
    return readByteReaderU24BigEndian(this.raw);
  }

  readU32(): number {
    return readByteReaderU32(this.raw);
  }

  readU32BigEndian(): number {
    return readByteReaderU32BigEndian(this.raw);
  }

  readU64(): number {
    return readByteReaderU64(this.raw);
  }

  readU8(): number {
    return readByteReaderU8(this.raw);
  }

  skip(count: number): void {
    skipByteReader(this.raw, count);
  }
}
