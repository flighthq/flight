import type {
  BitmapFontFormatDescriptor,
  BitmapFontImportOptions as BitmapFontImportOptionsRaw,
} from '@flighthq/bitmapfont-formats/contract';
import { applyBitmapFontImportOptions } from '@flighthq/bitmapfont-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class BitmapFontImportOptions extends Entity {
  declare readonly raw: BitmapFontImportOptionsRaw;

  constructor(raw: BitmapFontImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: BitmapFontImportOptionsRaw): BitmapFontImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BitmapFontImportOptions(raw);
    if (wrapper instanceof BitmapFontImportOptions) return wrapper;
    throw new TypeError('Cannot create BitmapFontImportOptions: the entity already has a different wrapper');
  }

  get formats(): readonly Readonly<BitmapFontFormatDescriptor>[] | undefined {
    return this.raw.formats;
  }

  /**
   * Installs the formats named in `options` into the registry.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. This package declares `"sideEffects": false`, so the
   * built-ins are seeded by the registry's own initializer rather than by front-end modules registering
   * themselves — and options stay inert data a caller applies when they choose.
   *
   * Re-registering a kind is last-write-wins. Detection does not depend on registration order: every built-in
   * detector asks one shared discrimination and answers only for its own kind.
   */
  apply(): void {
    applyBitmapFontImportOptions(this.raw);
  }
}
