import type { EntityConstruction, EntityRaw, EntityRuntime } from './types.ts';
import { EntityRuntimeKey } from './types.ts';

const EntityWrappers = /* @__PURE__ */ new WeakMap<EntityRaw, Entity>();

type EntityWithRuntime = EntityRaw & {
  [EntityRuntimeKey]: EntityRuntime | undefined;
};

export class Entity {
  readonly raw: EntityRaw;

  constructor(raw: EntityRaw = allocateEntity<EntityRaw>()) {
    this.raw = raw;
    attachEntityWrapper(raw, this);
  }

  static create(): Entity {
    return new Entity();
  }

  static from(raw: EntityRaw): Entity {
    return getEntityWrapperAs<Entity>(raw) ?? new Entity(raw);
  }
}

export function allocateEntity<
  Type extends EntityRaw = EntityRaw & { [EntityRuntimeKey]: EntityRuntime | undefined },
>(): EntityConstruction<Type> {
  const out = {} as EntityConstruction<Type> & EntityWithRuntime;
  out[EntityRuntimeKey] = undefined;
  return out;
}

// OOP identity is deliberately separate from the legacy provider/native binding slot. Providers
// remain replaceable, while a raw entity can acquire only one wrapper for its lifetime.
export function attachEntityWrapper(entity: EntityRaw, wrapper: Entity): void {
  const existing = EntityWrappers.get(entity);
  if (existing !== undefined && existing !== wrapper) {
    throw new TypeError('An EntityRaw object cannot be attached to more than one OOP wrapper');
  }
  EntityWrappers.set(entity, wrapper);
}

export function getEntityWrapperAs<Type extends Entity>(source: Readonly<EntityRaw>): Type | null {
  return (EntityWrappers.get(source) as Type | undefined) ?? null;
}

// Package-private compiler seam. These functions are intentionally omitted from contract.ts; the
// runtime stays private through the public type/export lanes while generated code gets a direct slot.
export function readEntityRuntime(source: Readonly<EntityRaw>): EntityRuntime | undefined {
  return (source as Readonly<EntityWithRuntime>)[EntityRuntimeKey];
}

export function writeEntityRuntime(source: EntityRaw, runtime: EntityRuntime | undefined): void {
  (source as EntityWithRuntime)[EntityRuntimeKey] = runtime;
}
