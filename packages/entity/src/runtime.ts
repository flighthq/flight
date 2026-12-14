import { readEntityRuntime } from './entity.ts';
import type { EntityRaw, EntityRuntime } from './types.ts';

export function createEntityRuntime(): EntityRuntime {
  return {
    binding: null,
  };
}

export function getEntityRuntime(source: Readonly<EntityRaw>): Readonly<EntityRuntime> {
  return readEntityRuntime(source)!;
}

// A fresh or cloned entity has an undefined slot and returns false.
export function hasEntityRuntime(source: Readonly<EntityRaw>): boolean {
  return readEntityRuntime(source) !== undefined;
}
