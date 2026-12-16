import type {
  ParticleFormatDescriptor,
  ParticleImportOptions as ParticleImportOptionsRaw,
} from '@flighthq/particles-formats/contract';
import { applyParticleImportOptions } from '@flighthq/particles-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ParticleImportOptions extends Entity {
  declare readonly raw: ParticleImportOptionsRaw;

  constructor(raw: ParticleImportOptionsRaw) {
    super(raw);
  }

  static override from(raw: ParticleImportOptionsRaw): ParticleImportOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ParticleImportOptions(raw);
    if (wrapper instanceof ParticleImportOptions) return wrapper;
    throw new TypeError('Cannot create ParticleImportOptions: the entity already has a different wrapper');
  }

  get formats(): readonly Readonly<ParticleFormatDescriptor>[] | undefined {
    return this.raw.formats;
  }

  /**
   * Installs the formats named in `options` into the registry, in list order.
   *
   * ★ THE SEAM IS EXPLICIT AND NOTHING REGISTERS ON IMPORT. Particle formats are installed by mutating the
   * registry, so SOMETHING has to do it; doing it at module scope would make importing this module change what
   * every later detection returns, which this repository bans. Options stay inert data and this is the one place
   * they are applied.
   *
   * List order becomes registration order, which IS detection order — the registry returns the first codec whose
   * `detect` matches. Re-registering a kind is last-write-wins and leaves that kind's original position, so
   * applying a subset never reorders what was already installed.
   */
  apply(): void {
    applyParticleImportOptions(this.raw);
  }
}
