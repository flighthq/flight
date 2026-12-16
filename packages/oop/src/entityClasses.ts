import type { Entity } from './entity.ts';

// The raw type differs per class and a constructor parameter is checked contravariantly, so no
// single raw type fits every class; the caller constructs only with the raw object it looked up.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type EntityClass = new (raw: any) => Entity;

export function getEntityClass(kind: string): EntityClass | null {
  return EntityClassesByKind.get(kind) ?? null;
}

// Records the class that wraps raw objects of `kind`. A class whose type carries a `kind` registers
// itself when its module is evaluated, so only the classes an application imports are ever in this
// table, and a raw object reached through a general API (`node.parent`) is wrapped as the most
// specific class the application has imported for it.
export function registerEntityClass(kind: string, Class: EntityClass): void {
  EntityClassesByKind.set(kind, Class);
}

const EntityClassesByKind = /* @__PURE__ */ new Map<string, EntityClass>();
