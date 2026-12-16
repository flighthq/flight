import type {
  TextureAtlasFormatDescriptor,
  TextureAtlasImportOptions as TextureAtlasImportOptionsRaw,
} from '@flighthq/textureatlas-formats/contract';
import { applyTextureAtlasImportOptions } from '@flighthq/textureatlas-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextureAtlasImportOptions extends Entity {
  declare readonly raw: TextureAtlasImportOptionsRaw;

  constructor(raw: TextureAtlasImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: TextureAtlasImportOptionsRaw): TextureAtlasImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureAtlasImportOptions(raw);
    if (wrapper instanceof TextureAtlasImportOptions) return wrapper;
    throw new TypeError('Cannot create TextureAtlasImportOptions: the entity already has a different wrapper');
  }

  get formats(): readonly Readonly<TextureAtlasFormatDescriptor>[] | undefined {
    return this.raw.formats;
  }

  /**
   * Installs the formats named in `options` into the registry.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. This package declares `"sideEffects": false`, so the
   * built-ins are seeded by the registry's own initializer rather than by parser modules registering themselves —
   * and options stay inert data that a caller applies when they choose.
   *
   * Re-registering a kind is last-write-wins and keeps that kind's original detection position, so applying a
   * subset never reorders what was already installed. Detection does not depend on that order anyway: the built-in
   * detectors are mutually exclusive.
   */
  apply(): void {
    applyTextureAtlasImportOptions(this.raw);
  }
}
