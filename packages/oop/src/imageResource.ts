import type { Bitmap as BitmapRaw } from '@flighthq/bitmap/contract';
import type { HostImageCapability, ImageResource as ImageResourceRaw } from '@flighthq/image/contract';
import {
  cloneImageResource,
  createImageResource,
  createImageResourceFromBitmap,
  invalidateImageResource,
  isImageResourceEmpty,
} from '@flighthq/image/contract';

import type { Bitmap } from './bitmap.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { TextureSource } from './textureSource.ts';

export class ImageResource extends TextureSource {
  declare readonly raw: ImageResourceRaw;

  constructor(raw: ImageResourceRaw) {
    super(raw);
  }

  static create(image: CanvasImageSource): ImageResource {
    return new ImageResource(createImageResource(image));
  }

  static createFromBitmap(
    hostImage: Readonly<HostImageCapability>,
    bitmap: Bitmap | Readonly<BitmapRaw>,
  ): ImageResource | null {
    const raw = createImageResourceFromBitmap(hostImage, bitmap instanceof Entity ? bitmap.raw : bitmap);
    return raw === null || raw === undefined ? raw : ImageResource.from(raw);
  }

  static override from(raw: ImageResourceRaw): ImageResource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ImageResource
        ? (new Class(raw) as ImageResource)
        : new ImageResource(raw);
    }
    if (wrapper instanceof ImageResource) return wrapper;
    throw new TypeError('Cannot create ImageResource: the entity already has a different wrapper');
  }

  override get kind(): ImageResourceRaw['kind'] {
    return this.raw.kind;
  }

  get source(): CanvasImageSource {
    return this.raw.source;
  }

  clone(): ImageResource {
    return ImageResource.from(cloneImageResource(this.raw));
  }

  invalidate(): void {
    invalidateImageResource(this.raw);
  }

  isEmpty(): boolean {
    return isImageResourceEmpty(this.raw);
  }
}
