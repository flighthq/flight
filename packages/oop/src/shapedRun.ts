import type { FontResource as FontResourceRaw } from '@flighthq/font/contract';
import type { ShapedGlyph, ShapedRun as ShapedRunRaw, TextDirection } from '@flighthq/textshaper/contract';
import { acquireShapedRun, clearShapedRun, releaseShapedRun } from '@flighthq/textshaper/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { FontResource } from './fontResource.ts';

export class ShapedRun extends Entity {
  declare readonly raw: ShapedRunRaw;

  constructor(raw: ShapedRunRaw) {
    super(raw);
  }

  static acquire(): ShapedRun {
    return ShapedRun.from(acquireShapedRun());
  }

  static override from(raw: ShapedRunRaw): ShapedRun {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ShapedRun(raw);
    if (wrapper instanceof ShapedRun) return wrapper;
    throw new TypeError('Cannot create ShapedRun: the entity already has a different wrapper');
  }

  get advanceWidth(): number {
    return this.raw.advanceWidth;
  }

  set advanceWidth(value: number) {
    this.raw.advanceWidth = value;
  }

  get direction(): TextDirection {
    return this.raw.direction;
  }

  set direction(value: TextDirection) {
    this.raw.direction = value;
  }

  get font(): FontResource | null {
    const raw = this.raw.font;
    return raw === null || raw === undefined ? raw : FontResource.from(raw);
  }

  set font(value: FontResource | FontResourceRaw | null) {
    this.raw.font = value instanceof Entity ? value.raw : value;
  }

  get glyphCount(): number {
    return this.raw.glyphCount;
  }

  set glyphCount(value: number) {
    this.raw.glyphCount = value;
  }

  get glyphs(): ShapedGlyph[] {
    return this.raw.glyphs;
  }

  set glyphs(value: ShapedGlyph[]) {
    this.raw.glyphs = value;
  }

  get script(): string {
    return this.raw.script;
  }

  set script(value: string) {
    this.raw.script = value;
  }

  clear(): void {
    clearShapedRun(this.raw);
  }

  release(): void {
    releaseShapedRun(this.raw);
  }
}
