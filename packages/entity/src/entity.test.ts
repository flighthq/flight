import { attachEntityBinding, getEntityBinding } from './binding.ts';
import { cloneEntity } from './clone.ts';
import {
  allocateEntity,
  attachEntityWrapper,
  Entity,
  getEntityWrapperAs,
  readEntityRuntime,
  writeEntityRuntime,
} from './entity.ts';
import { createEntityRuntime, hasEntityRuntime } from './runtime.ts';
import type { EntityRaw, EntityRuntime } from './types.ts';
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

describe('attachEntityWrapper', () => {
  it('accepts an idempotent attachment and rejects a second wrapper', () => {
    const raw = allocateEntity<EntityRaw>();
    const wrapper = Entity.from(raw);

    expect(() => attachEntityWrapper(raw, wrapper)).not.toThrow();
    expect(() => attachEntityWrapper(raw, new Entity())).toThrow(TypeError);
  });
});

describe('Entity', () => {
  it('keeps primitive values outside the raw entity contract', () => {
    expectTypeOf<string>().not.toMatchTypeOf<Parameters<typeof Entity.from>[0]>();
    expectTypeOf<keyof EntityRaw>().toEqualTypeOf<never>();
  });

  it('returns one stable wrapper when the same raw object is wrapped twice', () => {
    const raw = allocateEntity<EntityRaw>();
    expect(Entity.from(raw)).toBe(Entity.from(raw));
  });

  it('binds sugar construction back to the raw object', () => {
    const wrapper = new Entity();
    const created = Entity.create();
    expect(Entity.from(wrapper.raw)).toBe(wrapper);
    expect(Entity.from(created.raw)).toBe(created);
  });

  it('keeps wrapper identity separate from replaceable provider bindings', () => {
    const raw = allocateEntity<EntityRaw>();
    const wrapper = Entity.from(raw);
    const firstProvider = { provider: 'first' };
    const secondProvider = { provider: 'second' };

    attachEntityBinding(raw, firstProvider);
    attachEntityBinding(raw, secondProvider);

    expect(Entity.from(raw)).toBe(wrapper);
    expect(getEntityBinding(raw)).toBe(secondProvider);
  });

  it('gives a clone a fresh wrapper identity', () => {
    const raw = allocateEntity<EntityRaw>();
    const wrapper = Entity.from(raw);
    const clone = cloneEntity(raw);

    expect(Entity.from(clone)).not.toBe(wrapper);
  });

  it('stores runtime metadata directly without attaching a wrapper', () => {
    const raw: EntityRaw = {};
    const runtime = createEntityRuntime();
    writeEntityRuntime(raw, runtime);

    expect(hasEntityRuntime(raw)).toBe(true);
    expect(readEntityRuntime(raw)).toBe(runtime);
    expect((raw as Record<PropertyKey, unknown>)[EntityRuntimeKey]).toBe(runtime);
    expect(Object.propertyIsEnumerable.call(raw, EntityRuntimeKey)).toBe(true);
    expect(readEntityRuntime({ ...raw })).toBe(runtime);
    expect(getEntityWrapperAs(raw)).toBeNull();
  });
});

describe('getEntityWrapperAs', () => {
  it('returns the attached wrapper and otherwise returns null', () => {
    const raw = allocateEntity<EntityRaw>();
    expect(getEntityWrapperAs(raw)).toBeNull();

    const wrapper = Entity.from(raw);
    expect(getEntityWrapperAs(raw)).toBe(wrapper);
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
    const raw: EntityRaw = {};

    writeEntityRuntime(raw, runtime);

    expect(readEntityRuntime(raw)).toBe(runtime);
    expect(Object.getOwnPropertyDescriptor(raw, EntityRuntimeKey)).toMatchObject({
      enumerable: true,
      value: runtime,
    });
  });
});
