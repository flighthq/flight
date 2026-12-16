import type {
  TextureContainer as TextureContainerRaw,
  TextureContainerFormat,
  TextureContainerLevel,
  TextureContainerSupercompression,
} from '@flighthq/texture-formats/contract';
import {
  getTextureContainerDepth,
  getTextureContainerFaces,
  getTextureContainerHeight,
  getTextureContainerLayers,
  getTextureContainerLevelCount,
  getTextureContainerMipLevels,
  getTextureContainerSupercompression,
  getTextureContainerWidth,
  selectTextureContainer,
} from '@flighthq/texture-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextureContainer extends Entity {
  declare readonly raw: TextureContainerRaw;

  constructor(raw: TextureContainerRaw) {
    super(raw);
  }

  static override from(raw: TextureContainerRaw): TextureContainer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureContainer(raw);
    if (wrapper instanceof TextureContainer) return wrapper;
    throw new TypeError('Cannot create TextureContainer: the entity already has a different wrapper');
  }

  static select(
    containers: readonly TextureContainerRaw[],
    supportedFormats: readonly TextureContainerFormat[],
  ): TextureContainer | null {
    const raw = selectTextureContainer(containers, supportedFormats);
    return raw === null || raw === undefined ? raw : TextureContainer.from(raw);
  }

  get depth(): number {
    return this.raw.depth;
  }

  get faces(): number {
    return this.raw.faces;
  }

  get format(): TextureContainerFormat {
    return this.raw.format;
  }

  get height(): number {
    return this.raw.height;
  }

  get layers(): number {
    return this.raw.layers;
  }

  /** Return the number of stored level entries in the texture container. */
  get levelCount(): number {
    return getTextureContainerLevelCount(this.raw);
  }

  get levels(): readonly TextureContainerLevel[] {
    return this.raw.levels;
  }

  get mipLevels(): number {
    return this.raw.mipLevels;
  }

  get supercompression(): TextureContainerSupercompression {
    return this.raw.supercompression;
  }

  get width(): number {
    return this.raw.width;
  }

  /** Return the depth of the texture container's base level in pixels. */
  getDepth(): number {
    return getTextureContainerDepth(this.raw);
  }

  /** Return the number of faces in the texture container. */
  getFaces(): number {
    return getTextureContainerFaces(this.raw);
  }

  /** Return the height of the texture container's base level in pixels. */
  getHeight(): number {
    return getTextureContainerHeight(this.raw);
  }

  /** Return the number of array layers in the texture container. */
  getLayers(): number {
    return getTextureContainerLayers(this.raw);
  }

  /** Return the number of mip levels in the texture container. */
  getMipLevels(): number {
    return getTextureContainerMipLevels(this.raw);
  }

  /** Return the supercompression scheme recorded in the texture container. */
  getSupercompression(): TextureContainerSupercompression {
    return getTextureContainerSupercompression(this.raw);
  }

  /** Return the width of the texture container's base level in pixels. */
  getWidth(): number {
    return getTextureContainerWidth(this.raw);
  }
}
