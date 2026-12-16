import { attachEntityBinding, cloneEntity, getEntityBinding } from '@flighthq/entity/contract';
import { describe, expect, it } from 'vitest';

import { attachEntityWrapper, Entity, getEntityWrapperAs } from './entity.ts';

describe('attachEntityWrapper', () => {
  it('accepts the same wrapper again and rejects a second one', () => {
    const raw = {};
    const wrapper = Entity.from(raw);

    expect(() => attachEntityWrapper(raw, wrapper)).not.toThrow();
    expect(() => attachEntityWrapper(raw, new Entity())).toThrow(TypeError);
    expect(getEntityWrapperAs(raw)).toBe(wrapper);
  });
});

describe('Entity', () => {
  it('returns one wrapper for one entity', () => {
    const raw = {};

    expect(Entity.from(raw)).toBe(Entity.from(raw));
  });

  it('binds a constructed wrapper to its entity', () => {
    const wrapper = new Entity();

    expect(Entity.from(wrapper.raw)).toBe(wrapper);
  });

  it('keeps wrapper identity separate from replaceable provider bindings', () => {
    const raw = {};
    const wrapper = Entity.from(raw);

    attachEntityBinding(raw, { provider: 'first' });
    attachEntityBinding(raw, { provider: 'second' });

    expect(Entity.from(raw)).toBe(wrapper);
    expect(getEntityBinding(raw)).toEqual({ provider: 'second' });
  });

  it('gives a clone a wrapper of its own', () => {
    const raw = {};
    const wrapper = Entity.from(raw);

    expect(Entity.from(cloneEntity(raw))).not.toBe(wrapper);
  });

  it('leaves the entity itself untouched', () => {
    const raw = { value: 7 };
    Entity.from(raw);

    expect(raw).toEqual({ value: 7 });
    expect(Object.getOwnPropertySymbols(raw)).toEqual([]);
  });
});

describe('getEntityWrapperAs', () => {
  it('returns the attached wrapper and otherwise null', () => {
    const raw = {};
    expect(getEntityWrapperAs(raw)).toBeNull();

    const wrapper = Entity.from(raw);
    expect(getEntityWrapperAs(raw)).toBe(wrapper);
  });
});
