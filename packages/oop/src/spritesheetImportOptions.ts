import type {
  SpritesheetFormatDescriptor,
  SpritesheetImportOptions as SpritesheetImportOptionsRaw,
} from '@flighthq/spritesheet-formats/contract';
import { applySpritesheetImportOptions } from '@flighthq/spritesheet-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpritesheetImportOptions extends Entity {
  declare readonly raw: SpritesheetImportOptionsRaw;

  constructor(raw: SpritesheetImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: SpritesheetImportOptionsRaw): SpritesheetImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetImportOptions(raw);
    if (wrapper instanceof SpritesheetImportOptions) return wrapper;
    throw new TypeError('Cannot create SpritesheetImportOptions: the entity already has a different wrapper');
  }

  get formats(): readonly Readonly<SpritesheetFormatDescriptor>[] | undefined {
    return this.raw.formats;
  }

  /**
   * Installs the formats named in `options` into the registry, in list order.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. This package declares `"sideEffects": false`, so the
   * built-ins are seeded by the registry's own initializer rather than by parser modules registering themselves —
   * and options stay inert data that a caller applies when they choose. List order becomes registration order,
   * which is detection order.
   */
  apply(): void {
    applySpritesheetImportOptions(this.raw);
  }
}
