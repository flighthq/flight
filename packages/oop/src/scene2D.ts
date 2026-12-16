import type { ViewportAlign } from '@flighthq/layout/contract';
import type { ViewportScaleMode } from '@flighthq/node/contract';
import type {
  Node2D as Node2DRaw,
  Scene2D as Scene2DRaw,
  Scene2DKindUsage,
  Scene2DSignals,
} from '@flighthq/scene2d/contract';
import {
  createScene2D,
  enableScene2DSignals,
  getScene2DKindUsage,
  getScene2DRoot,
  getScene2DSignals,
  setScene2DSize,
} from '@flighthq/scene2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Node2D } from './node2D.ts';

export class Scene2D extends Entity {
  declare readonly raw: Scene2DRaw;

  constructor(raw: Scene2DRaw = createScene2D()) {
    super(raw);
  }

  static create(): Scene2D {
    return new Scene2D(createScene2D());
  }

  static override from(raw: Scene2DRaw): Scene2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene2D(raw);
    if (wrapper instanceof Scene2D) return wrapper;
    throw new TypeError('Cannot create Scene2D: the entity already has a different wrapper');
  }

  static getRoot(source: Node2D | Readonly<Node2DRaw>): Scene2D | null {
    const raw = getScene2DRoot(source instanceof Entity ? source.raw : source);
    return raw === null || raw === undefined ? raw : Scene2D.from(raw);
  }

  get align(): ViewportAlign {
    return this.raw.align;
  }

  set align(value: ViewportAlign) {
    this.raw.align = value;
  }

  get color(): number | null {
    return this.raw.color;
  }

  set color(value: number | null) {
    this.raw.color = value;
  }

  get root(): Node2D {
    const raw = this.raw.root;
    return Node2D.from(raw);
  }

  set root(value: Node2D | Node2DRaw) {
    this.raw.root = value instanceof Entity ? value.raw : value;
  }

  get scaleMode(): ViewportScaleMode {
    return this.raw.scaleMode;
  }

  set scaleMode(value: ViewportScaleMode) {
    this.raw.scaleMode = value;
  }

  get scene2dHeight(): number {
    return this.raw.scene2dHeight;
  }

  set scene2dHeight(value: number) {
    this.raw.scene2dHeight = value;
  }

  get scene2dWidth(): number {
    return this.raw.scene2dWidth;
  }

  set scene2dWidth(value: number) {
    this.raw.scene2dWidth = value;
  }

  get signals(): Scene2DSignals | null {
    return getScene2DSignals(this.raw);
  }

  enableSignals(): Scene2DSignals {
    return enableScene2DSignals(this.raw);
  }

  getKindUsage(out: Scene2DKindUsage): void {
    getScene2DKindUsage(out, this.raw);
  }

  setSize(width: number, height: number): void {
    setScene2DSize(this.raw, width, height);
  }
}
