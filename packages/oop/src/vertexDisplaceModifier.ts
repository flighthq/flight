import type { Vector3Like } from '@flighthq/geometry/contract';
import type {
  VertexDisplaceModifier as VertexDisplaceModifierRaw,
  VertexDisplaceModifierOptions,
  VertexDisplaceModifierSource,
} from '@flighthq/shading/contract';
import { VertexDisplaceModifierKind, createVertexDisplaceModifier } from '@flighthq/shading/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class VertexDisplaceModifier extends Modifier {
  static {
    registerEntityClass(VertexDisplaceModifierKind, VertexDisplaceModifier);
  }

  declare readonly raw: VertexDisplaceModifierRaw;

  constructor(raw: VertexDisplaceModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<VertexDisplaceModifierOptions>): VertexDisplaceModifier {
    return new VertexDisplaceModifier(createVertexDisplaceModifier(options));
  }

  static override from(raw: VertexDisplaceModifierRaw): VertexDisplaceModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof VertexDisplaceModifier
        ? (new Class(raw) as VertexDisplaceModifier)
        : new VertexDisplaceModifier(raw);
    }
    if (wrapper instanceof VertexDisplaceModifier) return wrapper;
    throw new TypeError('Cannot create VertexDisplaceModifier: the entity already has a different wrapper');
  }

  get amplitude(): number {
    return this.raw.amplitude;
  }

  set amplitude(value: number) {
    this.raw.amplitude = value;
  }

  get axis(): Vector3Like | undefined {
    return this.raw.axis;
  }

  set axis(value: Vector3Like | undefined) {
    this.raw.axis = value;
  }

  get direction(): Vector3Like | undefined {
    return this.raw.direction;
  }

  set direction(value: Vector3Like | undefined) {
    this.raw.direction = value;
  }

  get frequency(): number | undefined {
    return this.raw.frequency;
  }

  set frequency(value: number | undefined) {
    this.raw.frequency = value;
  }

  override get kind(): 'VertexDisplaceModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'VertexDisplaceModifier') {
    this.raw.kind = value;
  }

  get map(): Texture | undefined {
    return this.raw.map;
  }

  set map(value: Texture | undefined) {
    this.raw.map = value;
  }

  override get slot(): 'Vertex' {
    return this.raw.slot;
  }

  override set slot(value: 'Vertex') {
    this.raw.slot = value;
  }

  get source(): VertexDisplaceModifierSource {
    return this.raw.source;
  }

  set source(value: VertexDisplaceModifierSource) {
    this.raw.source = value;
  }

  get speed(): number | undefined {
    return this.raw.speed;
  }

  set speed(value: number | undefined) {
    this.raw.speed = value;
  }
}
