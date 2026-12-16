import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type { ParticleConfigParseResult as ParticleConfigParseResultRaw } from '@flighthq/particles-formats/contract';
import { getParticleConfigParseResultFormat } from '@flighthq/particles-formats/contract';
import type { ParticleEmitterConfig as ParticleEmitterConfigRaw } from '@flighthq/particles/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { ParticleEmitterConfig } from './particleEmitterConfig.ts';

export class ParticleConfigParseResult extends Entity {
  declare readonly raw: ParticleConfigParseResultRaw;

  constructor(raw: ParticleConfigParseResultRaw) {
    super(raw);
  }

  static override from(raw: ParticleConfigParseResultRaw): ParticleConfigParseResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ParticleConfigParseResult(raw);
    if (wrapper instanceof ParticleConfigParseResult) return wrapper;
    throw new TypeError('Cannot create ParticleConfigParseResult: the entity already has a different wrapper');
  }

  get config(): ParticleEmitterConfig {
    const raw = this.raw.config;
    return ParticleEmitterConfig.from(raw);
  }

  set config(value: ParticleEmitterConfig | ParticleEmitterConfigRaw) {
    this.raw.config = value instanceof Entity ? value.raw : value;
  }

  get diagnostics(): ImportDiagnosticRaw[] {
    return this.raw.diagnostics;
  }

  set diagnostics(value: ImportDiagnosticRaw[]) {
    this.raw.diagnostics = value;
  }

  get format(): string | null {
    return this.raw.format;
  }

  set format(value: string | null) {
    this.raw.format = value;
  }

  /** Return the format kind recorded in the parse result. */
  getFormat(): string | null {
    return getParticleConfigParseResultFormat(this.raw);
  }
}
