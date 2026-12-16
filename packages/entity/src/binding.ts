import { readEntityRuntime, writeEntityRuntime } from './entity.ts';
import { createEntityRuntime } from './runtime.ts';
import type { Entity } from './types.ts';

export function attachEntityBinding(entity: Entity, binding: object): void {
  const runtime = readEntityRuntime(entity) ?? createEntityRuntime();
  runtime.binding = binding;
  writeEntityRuntime(entity, runtime);
}

export function detachEntityBinding(entity: Entity): void {
  const runtime = readEntityRuntime(entity);
  if (runtime === undefined) return;
  runtime.binding = null;
}

export function getEntityBinding(source: Readonly<Entity>): object | null {
  return readEntityRuntime(source)?.binding ?? null;
}

export function getEntityBindingAs<Type>(source: Readonly<Entity>): Type | null {
  return getEntityBinding(source) as Type | null;
}

export function hasEntityBinding(source: Readonly<Entity>): boolean {
  return getEntityBinding(source) !== null;
}
