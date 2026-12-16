import type {
  TilemapFormatDescriptor,
  TilemapImportOptions as TilemapImportOptionsRaw,
  TilesetFormatDescriptor,
} from '@flighthq/tilemap-formats/contract';
import { applyTilemapImportOptions } from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TilemapImportOptions extends Entity {
  declare readonly raw: TilemapImportOptionsRaw;

  constructor(raw: TilemapImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: TilemapImportOptionsRaw): TilemapImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TilemapImportOptions(raw);
    if (wrapper instanceof TilemapImportOptions) return wrapper;
    throw new TypeError('Cannot create TilemapImportOptions: the entity already has a different wrapper');
  }

  get mapFormats(): readonly Readonly<TilemapFormatDescriptor>[] | undefined {
    return this.raw.mapFormats;
  }

  get tilesetFormats(): readonly Readonly<TilesetFormatDescriptor>[] | undefined {
    return this.raw.tilesetFormats;
  }

  /**
   * Installs the formats named in `options` into the two registries.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. This package declares `"sideEffects": false`, so the
   * built-ins are seeded by each registry's own initializer rather than by parser modules registering themselves —
   * and options stay inert data a caller applies when they choose.
   *
   * Re-registering a kind is last-write-wins. Detection does not depend on registration order: every built-in
   * detector asks one shared discrimination and answers only for its own kind.
   */
  apply(): void {
    applyTilemapImportOptions(this.raw);
  }
}
