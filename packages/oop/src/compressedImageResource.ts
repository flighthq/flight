import type {
  CompressedImageData,
  CompressedImageResource as CompressedImageResourceRaw,
} from '@flighthq/image/contract';
import { createCompressedImageResource } from '@flighthq/image/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { TextureSource } from './textureSource.ts';

export class CompressedImageResource extends TextureSource {
  declare readonly raw: CompressedImageResourceRaw;

  constructor(raw: CompressedImageResourceRaw) {
    super(raw);
  }

  static create(compressed: Readonly<CompressedImageData>): CompressedImageResource {
    return new CompressedImageResource(createCompressedImageResource(compressed));
  }

  static override from(raw: CompressedImageResourceRaw): CompressedImageResource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CompressedImageResource
        ? (new Class(raw) as CompressedImageResource)
        : new CompressedImageResource(raw);
    }
    if (wrapper instanceof CompressedImageResource) return wrapper;
    throw new TypeError('Cannot create CompressedImageResource: the entity already has a different wrapper');
  }

  get compressed(): CompressedImageData {
    return this.raw.compressed;
  }

  override get kind(): CompressedImageResourceRaw['kind'] {
    return this.raw.kind;
  }
}
