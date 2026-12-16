import { describe, expect, it } from 'vitest';

import { Entity } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';

class TestEntity extends Entity {}

describe('getEntityClass', () => {
  it('returns null for a kind no class has registered', () => {
    expect(getEntityClass('oop.test.unregistered')).toBeNull();
  });
});

describe('registerEntityClass', () => {
  it('makes the class the one returned for its kind', () => {
    registerEntityClass('oop.test.registered', TestEntity);

    expect(getEntityClass('oop.test.registered')).toBe(TestEntity);
  });
});
