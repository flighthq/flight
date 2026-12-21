import type { PathMorph } from '@flighthq/path/contract';
import type {
  MorphShapeData as MorphShapeDataRaw,
  MorphShapePaintBinding,
  MorphShapePathBinding,
} from '@flighthq/shape/contract';
import { createMorphShapeData, sampleMorphShapePaintBindings } from '@flighthq/shape/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { Path } from './path.ts';
import { ShapeData } from './shapeData.ts';

export class MorphShapeData extends ShapeData {
  declare readonly raw: MorphShapeDataRaw;

  constructor(raw: MorphShapeDataRaw) {
    super(raw);
  }

  static createMorphShapeData(morph: Readonly<PathMorph>): MorphShapeData {
    return new MorphShapeData(createMorphShapeData(morph));
  }

  static override from(raw: MorphShapeDataRaw): MorphShapeData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MorphShapeData(raw);
    if (wrapper instanceof MorphShapeData) return wrapper;
    throw new TypeError('Cannot create MorphShapeData: the entity already has a different wrapper');
  }

  get morph(): Readonly<PathMorph> {
    return this.raw.morph;
  }

  set morph(value: Readonly<PathMorph>) {
    this.raw.morph = value;
  }

  get paintBindings(): MorphShapePaintBinding[] {
    return this.raw.paintBindings;
  }

  get path(): Path {
    const raw = this.raw.path;
    return Path.from(raw);
  }

  get pathBindings(): MorphShapePathBinding[] {
    return this.raw.pathBindings;
  }

  get progress(): number {
    return this.raw.progress;
  }

  set progress(value: number) {
    this.raw.progress = value;
  }

  samplePaintBindings(progress: number): void {
    sampleMorphShapePaintBindings(this.raw, progress);
  }
}
