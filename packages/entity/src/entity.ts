import type { Entity, EntityConstruction, EntityRuntime } from './types.ts';
import { EntityRuntimeKey } from './types.ts';

type EntityWithRuntime = Entity & {
  [EntityRuntimeKey]: EntityRuntime | undefined;
};

export function allocateEntity<
  Type extends Entity = Entity & { [EntityRuntimeKey]: EntityRuntime | undefined },
>(): EntityConstruction<Type> {
  const out = {} as EntityConstruction<Type> & EntityWithRuntime;
  out[EntityRuntimeKey] = undefined;
  return out;
}

// Package-private compiler seam. These functions are intentionally omitted from contract.ts; the
// runtime stays private through the public type/export lanes while generated code gets a direct slot.
export function readEntityRuntime(source: Readonly<Entity>): EntityRuntime | undefined {
  return (source as Readonly<EntityWithRuntime>)[EntityRuntimeKey];
}

export function writeEntityRuntime(source: Entity, runtime: EntityRuntime | undefined): void {
  (source as EntityWithRuntime)[EntityRuntimeKey] = runtime;
}
