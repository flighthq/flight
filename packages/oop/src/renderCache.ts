import type { Matrix as MatrixRaw } from '@flighthq/geometry/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type {
  RenderCache as RenderCacheRaw,
  RenderCacheAdapter,
  RenderState as RenderStateRaw,
} from '@flighthq/render/contract';
import { RenderCacheKind, createRenderCache, useRenderCache } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Matrix } from './matrix.ts';
import type { Node } from './node.ts';
import type { RenderState } from './renderState.ts';

export class RenderCache extends Entity {
  static {
    registerEntityClass(RenderCacheKind, RenderCache);
  }

  declare readonly raw: RenderCacheRaw;

  constructor(raw: RenderCacheRaw = createRenderCache()) {
    super(raw);
  }

  static create(): RenderCache {
    return new RenderCache(createRenderCache());
  }

  static override from(raw: RenderCacheRaw): RenderCache {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RenderCache
        ? (new Class(raw) as RenderCache)
        : new RenderCache(raw);
    }
    if (wrapper instanceof RenderCache) return wrapper;
    throw new TypeError('Cannot create RenderCache: the entity already has a different wrapper');
  }

  get kind(): RenderCacheKind {
    return this.raw.kind;
  }

  set kind(value: RenderCacheKind) {
    this.raw.kind = value;
  }

  get transform(): Matrix {
    const raw = this.raw.transform;
    return Matrix.from(raw);
  }

  set transform(value: Matrix | MatrixRaw) {
    this.raw.transform = value instanceof Entity ? value.raw : value;
  }

  use(state: RenderState | RenderStateRaw, source: Node | NodeAny): RenderCacheAdapter {
    return useRenderCache(
      state instanceof Entity ? state.raw : state,
      source instanceof Entity ? source.raw : source,
      this.raw,
    );
  }
}
