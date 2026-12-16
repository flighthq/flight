import type { PixelFormat, VoxelGrid as VoxelGridRaw } from '@flighthq/texture/contract';
import { invalidateVoxelGrid } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { TextureSource } from './textureSource.ts';

export class VoxelGrid extends TextureSource {
  declare readonly raw: VoxelGridRaw;

  constructor(raw: VoxelGridRaw) {
    super(raw);
  }

  static override from(raw: VoxelGridRaw): VoxelGrid {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof VoxelGrid
        ? (new Class(raw) as VoxelGrid)
        : new VoxelGrid(raw);
    }
    if (wrapper instanceof VoxelGrid) return wrapper;
    throw new TypeError('Cannot create VoxelGrid: the entity already has a different wrapper');
  }

  get buffer(): VoxelGridRaw['data']['buffer'] {
    return this.raw.data.buffer;
  }

  get byteLength(): number {
    return this.raw.data.byteLength;
  }

  get byteOffset(): number {
    return this.raw.data.byteOffset;
  }

  get BYTES_PER_ELEMENT(): number {
    return this.raw.data.BYTES_PER_ELEMENT;
  }

  get data(): Uint8Array<ArrayBuffer> {
    return this.raw.data;
  }

  set data(value: Uint8Array<ArrayBuffer>) {
    this.raw.data = value;
  }

  get depth(): number {
    return this.raw.depth;
  }

  set depth(value: number) {
    this.raw.depth = value;
  }

  get format(): PixelFormat {
    return this.raw.format;
  }

  set format(value: PixelFormat) {
    this.raw.format = value;
  }

  override get kind(): VoxelGridRaw['kind'] {
    return this.raw.kind;
  }

  get length(): number {
    return this.raw.data.length;
  }

  invalidate(): void {
    invalidateVoxelGrid(this.raw);
  }
}
