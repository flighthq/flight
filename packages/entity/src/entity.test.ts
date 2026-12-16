import { allocateEntity, readEntityRuntime, writeEntityRuntime } from './entity.ts';
import { createEntityRuntime, hasEntityRuntime } from './runtime.ts';
import type { Entity, EntityRuntime } from './types.ts';
import { EntityRuntimeKey } from './types.ts';

describe('allocateEntity', () => {
  it('compares cyclic entity graphs structurally without exhausting the stack', () => {
    const createLinkedPair = (value: number) => {
      const parent = Object.assign(allocateEntity(), { child: null as unknown, value });
      const child = Object.assign(allocateEntity(), { parent, value });
      parent.child = child;
      writeEntityRuntime(parent, createEntityRuntime());
      return parent;
    };

    expect(createLinkedPair(1)).toEqual(createLinkedPair(1));
    expect(createLinkedPair(1)).not.toEqual(createLinkedPair(2));
  });

  it('keeps private runtime metadata out of structural value comparisons', () => {
    const out = Object.assign(allocateEntity(), { value: 7 });
    writeEntityRuntime(out, createEntityRuntime());

    expect(out).toEqual({ value: 7 });
  });

  it('returns an object with an undefined runtime', () => {
    const out = allocateEntity();
    expectTypeOf(out).toMatchTypeOf<{ [EntityRuntimeKey]: EntityRuntime | undefined }>();
    expect(out).not.toBeNull();
    expect(Object.prototype.hasOwnProperty.call(out, EntityRuntimeKey)).toBe(true);
    expect(Object.getOwnPropertyDescriptor(out, EntityRuntimeKey)).toMatchObject({
      enumerable: true,
      value: undefined,
    });
    expect(Object.getOwnPropertySymbols(out)).toEqual([EntityRuntimeKey]);
  });
});

describe('Entity', () => {
  it('keeps primitive values outside the entity contract', () => {
    expectTypeOf<string>().not.toMatchTypeOf<Entity>();
    expectTypeOf<keyof Entity>().toEqualTypeOf<never>();
  });

  it('stores runtime metadata directly on the entity', () => {
    const raw: Entity = {};
    const runtime = createEntityRuntime();
    writeEntityRuntime(raw, runtime);

    expect(hasEntityRuntime(raw)).toBe(true);
    expect(readEntityRuntime(raw)).toBe(runtime);
    expect((raw as Record<PropertyKey, unknown>)[EntityRuntimeKey]).toBe(runtime);
    expect(Object.propertyIsEnumerable.call(raw, EntityRuntimeKey)).toBe(true);
    expect(readEntityRuntime({ ...raw })).toBe(runtime);
  });
});

describe('readEntityRuntime', () => {
  it('reads compatibility runtime metadata from an external raw', () => {
    const runtime = createEntityRuntime();
    const raw = { [EntityRuntimeKey]: runtime };

    expect(readEntityRuntime(raw)).toBe(runtime);
  });

  it('observes a direct runtime replacement', () => {
    const raw = allocateEntity();
    const forged = createEntityRuntime();

    raw[EntityRuntimeKey] = forged;

    expect(readEntityRuntime(raw)).toBe(forged);
  });
});

describe('writeEntityRuntime', () => {
  it('writes runtime metadata to the direct slot', () => {
    const runtime = createEntityRuntime();
    const raw: Entity = {};

    writeEntityRuntime(raw, runtime);

    expect(readEntityRuntime(raw)).toBe(runtime);
    expect(Object.getOwnPropertyDescriptor(raw, EntityRuntimeKey)).toMatchObject({
      enumerable: true,
      value: runtime,
    });
  });
});
