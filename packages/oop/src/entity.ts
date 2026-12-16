import type { Entity as EntityRaw } from '@flighthq/entity/contract';

// The base of every class in this package: a wrapper that holds one plain Flight entity as `raw`.
// A raw entity acquires at most one wrapper for its lifetime, so `from` always returns the same
// object for the same entity. Wrapper identity is kept here, beside the classes, rather than on the
// entity: the core packages carry no class support, and an entity no class ever wrapped costs
// nothing.
export class Entity {
  readonly raw: EntityRaw;

  constructor(raw: EntityRaw = {}) {
    this.raw = raw;
    attachEntityWrapper(raw, this);
  }

  static from(raw: EntityRaw): Entity {
    return getEntityWrapperAs<Entity>(raw) ?? new Entity(raw);
  }
}

// Records `wrapper` as the one wrapper of `entity`. Attaching the same wrapper again is a no-op;
// attaching a second wrapper is a programmer error, because two wrappers of one entity would make
// identity comparisons between wrappers meaningless.
export function attachEntityWrapper(entity: EntityRaw, wrapper: Entity): void {
  const existing = EntityWrappers.get(entity);
  if (existing !== undefined && existing !== wrapper) {
    throw new TypeError('An entity cannot be attached to more than one wrapper');
  }
  EntityWrappers.set(entity, wrapper);
}

export function getEntityWrapperAs<Type extends Entity>(source: Readonly<EntityRaw>): Type | null {
  return (EntityWrappers.get(source) as Type | undefined) ?? null;
}

const EntityWrappers = /* @__PURE__ */ new WeakMap<EntityRaw, Entity>();
